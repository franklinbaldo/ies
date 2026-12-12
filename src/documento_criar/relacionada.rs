//! Criação pelo cadastro publicado no nó de um documento já publicado.
use super::confirmacao::{FotoDaCriacao, postar_e_verificar};
use super::{cadastro_oferece_salvar, conferir_cadastro, fluxo::CADASTRAR};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::dominio::NivelDeAcesso;
use crate::formulario_web::{
    ErroSubmissaoFormulario, OperacaoDeFormulario, SubmissaoDerivada, TelaServida,
    derivar_submissao, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, leitura, obter_tela, siglas_abertas};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{
    abrir_para_escrever, reler_arvore_apos_escrita, reler_arvore_publicada,
    reler_arvore_publicada_com_unidade,
};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context as _, ensure};

pub(super) const ACAO: AcaoDoSei = AcaoDoSei::PublicacaoGerarRelacionada;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    campos_ocultos_exigidos: &[
        "hdnFlagDocumentoCadastro",
        "hdnIdSerie",
        "hdnIdDocumento",
        "hdnIdProcedimento",
    ],
    campos_usuario: &["txtDescricao", "rdoNivelAcesso", "rdoTextoInicial"],
    ..CADASTRAR
};

pub(super) fn oferta(html: &str, documento: &str) -> anyhow::Result<Option<String>> {
    let Some(barra) = barra_do_no(html, documento)? else {
        return Ok(None);
    };
    let dom = arvore(&barra);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let url = links.next().map(str::to_owned);
    ensure!(
        links.next().is_none(),
        "Oferta de documento relacionado ambígua."
    );
    Ok(url)
}

fn valor_oculto(form: Elemento<'_>, nome: &str) -> Option<String> {
    let mut campos = form
        .descendentes()
        .filter(|no| no.atributo("name") == Some(nome));
    let campo = campos.next()?;
    if campos.next().is_some()
        || campo.nome() != "input"
        || campo.atributo("type") != Some("hidden")
        || campo.presente("disabled")
    {
        return None;
    }
    campo.atributo("value").map(str::to_owned)
}

pub(super) fn cadastro(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    documento: &str,
) -> anyhow::Result<(String, String)> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, OPERACAO.formulario)?;
    let tipo = dom
        .com_id("lblSerieTitulo")
        .next()
        .context("Tipo ausente do cadastro.")?;
    let tipo = super::nome_visivel(&tipo.texto());
    ensure!(!tipo.is_empty(), "Tipo vazio no cadastro.");
    let mut descricoes = form.com_id("txtDescricao");
    let descricao = descricoes
        .next()
        .context("Descrição ausente do cadastro.")?;
    ensure!(
        descricoes.next().is_none()
            && descricao.nome() == "input"
            && descricao.atributo("name") == Some("txtDescricao")
            && !descricao.presente("disabled"),
        "Descrição inválida no cadastro."
    );
    let descricao = descricao.atributo("value").unwrap_or_default().to_owned();
    conferir_cadastro(html, &tipo, Some(&descricao), Some(NivelDeAcesso::Publico))?;
    ensure!(
        valor_oculto(form, "hdnIdDocumento").as_deref() == Some(documento)
            && valor_oculto(form, "hdnIdProcedimento").as_deref() == Some(processo),
        "O cadastro pertence a outro documento ou processo."
    );
    ensure!(
        valor_oculto(form, "hdnIdSerie")
            .is_some_and(|id| { !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()) })
            && valor_oculto(form, "hdnFlagDocumentoCadastro").as_deref() == Some("1"),
        "Identidade do cadastro inválida."
    );
    ensure!(
        form.com_id("optPublico").any(|no| no.presente("checked")) && cadastro_oferece_salvar(html),
        "O cadastro público não oferece gravação."
    );
    let mut texto_inicial = form.descendentes().filter(|no| {
        no.atributo("name") == Some("rdoTextoInicial")
            && no.presente("checked")
            && !no.presente("disabled")
    });
    ensure!(
        texto_inicial.next().is_some_and(|no| {
            no.nome() == "input"
                && no.atributo("type") == Some("radio")
                && no.atributo("value") == Some("N")
        }) && texto_inicial.next().is_none(),
        "O cadastro não oferece criação com texto inicial vazio."
    );
    let action = form
        .atributo("action")
        .context("Ação de cadastro ausente.")?;
    conferir_endereco_relativo_por(instalacao, action, ACAO, "id_procedimento", processo)?;
    let (_, consulta) = action
        .split_once('?')
        .context("Consulta de cadastro ausente.")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        consulta.acao_de_origem() == Ok(ACAO.como_na_url())
            && consulta.unico("arvore") == Ok("1")
            && consulta.valores("id_documento").next().is_none(),
        "A ação do cadastro diverge da criação relacionada."
    );
    Ok((tipo, descricao))
}

pub(super) fn submissao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: Option<&str>,
    descricao: &str,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    derivar_submissao(
        &OPERACAO,
        instalacao,
        tela,
        unidade,
        &[
            ("hdnFlagDocumentoCadastro", "2"),
            ("rdoNivelAcesso", "0"),
            ("rdoTextoInicial", "N"),
            ("txtDescricao", descricao),
        ],
    )
}

pub(crate) fn tentar_criar_relacionada(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::CriarRelacionada {
                numero,
                processo,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir(
                crate::origem_de_treinamento::Escrita::DocumentoCriarRelacionada,
                sessao.origem,
            )?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("Origem inválida.")?;
        let unidade = cli.unidade.as_deref();
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let (aberto, acoes) =
            abrir_para_escrever(sessao, &leitura(processo, unidade, true), indice, &mut rede)?;
        let unidade_ativa = aberto.unidade.context("Unidade ausente da árvore.")?;
        ensure!(
            siglas_abertas(&aberto.arvore.aberto_em)
                .ok()
                .is_some_and(|siglas| siglas.contains(&unidade_ativa)),
            "O processo precisa estar aberto na unidade."
        );
        let id_processo = &aberto.arvore.processo.id;
        let mut candidatos = aberto
            .arvore
            .documentos
            .iter()
            .filter(|no| no.numero_sei.as_deref() == Some(numero.as_str()));
        let origem = candidatos
            .next()
            .context("Documento de origem ausente da árvore.")?;
        ensure!(candidatos.next().is_none(), "Documento de origem ambíguo.");
        let href = oferta(&acoes.html_da_arvore, &origem.id)?
            .context("O documento não oferece criação relacionada.")?;
        conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_procedimento", id_processo)?;
        let url =
            conferir_endereco_relativo_por(&instalacao, &href, ACAO, "id_documento", &origem.id)?;
        let (html, mime) = obter_tela(&mut rede, &acoes.cookie, &url)?;
        let (tipo, descricao) = cadastro(&instalacao, &html, id_processo, &origem.id)?;
        let numero_novo = if *confirmar {
            let codificacao =
                codificacao_da_tela(&mime).context("Codificação do cadastro ausente.")?;
            let tela = TelaServida {
                url: &url,
                html: &html,
                codificacao,
            };
            let submissao = submissao(&instalacao, &tela, Some(&unidade_ativa), &descricao)?;
            let antes = FotoDaCriacao::da_arvore(&aberto.arvore);
            Some(postar_e_verificar(
                &mut rede,
                submissao,
                sessao.cookie,
                &antes,
                &tipo,
                EnvioDoControle::post,
                |rede| {
                    let pedido = leitura(processo, unidade, false);
                    let reler = if pedido.unidade.is_some() {
                        reler_arvore_publicada_com_unidade
                    } else {
                        reler_arvore_publicada
                    };
                    if let Some(endereco) = &acoes.endereco_da_arvore
                        && let Some(depois) =
                            reler(sessao, &pedido, indice, rede, endereco, id_processo)?
                    {
                        return Ok(FotoDaCriacao::da_arvore(&depois));
                    }
                    reler_arvore_apos_escrita(sessao, &pedido, indice, rede)
                        .map(|depois| FotoDaCriacao::da_arvore(&depois))
                },
            )?)
        } else {
            None
        };
        if cli.json {
            let mut valor = serde_json::json!({
                "nup": processo.as_str(),
                "numero_documento_origem": numero.as_str(),
                "tipo": tipo,
                "descricao": descricao,
                "nivel": "publico",
                "unidade": unidade_ativa,
                "numero_sei": numero_novo,
                "confirmado": numero_novo.is_some(),
                "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if let Some(novo) = numero_novo {
            println!(
                "Documento {tipo} {novo} criado a partir da publicação de {numero}.",
                numero = numero.as_str()
            );
        } else {
            println!(
                "Prévia de criação de {tipo} a partir da publicação de {}.",
                numero.as_str()
            );
        }
        Ok(())
    }))
}
