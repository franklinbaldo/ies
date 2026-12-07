//! Prévia e confirmação sintética da anotação de um documento no bloco.
use super::{EnvioDoControle, EnvioHttps, FalhaLeitura, ReferenciasDaSessao};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::bloco::{self, TipoBloco};
use crate::bloco_detalhe::{BlocoDetalhado, ler_detalhe_anotacoes_literais};
use crate::bloco_estado::EstadoDoBloco;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, TelaServida, derivar_submissao,
    enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::{Cli, configuracao, controle_contexto, controle_reconhecido, transporte};
use anyhow::{Context, ensure};
use serde_json::json;

const ORIGEM: &str = "https://sei.test/sei";
const LISTA: &str = "rel_bloco_protocolo_listar";
const ACAO: AcaoDoSei = AcaoDoSei::RelBlocoProtocoloAlterar;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmRelBlocoProtocoloCadastro",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmAlterarRelBlocoProtocolo"),
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "hdnIdProtocolo", "hdnIdBloco"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txtAnotacao"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::AnotacaoDeDocumentoNoBloco,
    },
};

#[derive(PartialEq, Eq)]
struct IdentidadeDoFormulario {
    id_documento: String,
    sistema: String,
    unidade: String,
}

struct Oferta {
    url: String,
    identidade: IdentidadeDoFormulario,
}

struct Foto {
    instalacao: Instalacao,
    unidade: String,
    detalhe: BlocoDetalhado,
    alvo: usize,
    oferta: Oferta,
}

fn chave_decimal<'a>(
    consulta: &ConsultaDoControlador<'a>,
    chave: &'static str,
) -> anyhow::Result<&'a str> {
    let valor = consulta.unico(chave)?;
    ensure!(
        !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit()),
        "IdentidadeNaoDecimal"
    );
    Ok(valor)
}

fn oferta(
    instalacao: &Instalacao,
    html: &HtmlServido,
    alvo: usize,
    bloco: &str,
) -> anyhow::Result<Oferta> {
    let dom = arvore(html);
    let tabela =
        unico(dom.com_id("tblProtocolosBlocos")).context("TabelaDeDocumentosNaoReconhecida")?;
    let linha = tabela
        .elementos("tr")
        .filter(|tr| tr.filhos().any(|no| no.nome() == "td"))
        .nth(alvo)
        .context("LinhaDoDocumentoAusente")?;
    let link = unico(linha.elementos("a").filter(|a| {
        a.elementos("img")
            .any(|img| img.atributo("title") == Some("Anotações"))
    }))
    .context("AnotacaoNaoOferecida")?;
    ensure!(
        link.atributo("href") == Some("javascript:void(0);"),
        "LinkDeAnotacaoNaoReconhecido"
    );
    let href = link
        .atributo("onclick")
        .and_then(|v| {
            v.strip_prefix(
                "infraLimparFormatarTrAcessada(this.parentNode.parentNode);acaoAlterar('",
            )?
            .strip_suffix("');")
        })
        .context("LinkDeAnotacaoNaoReconhecido")?;
    let url = conferir_endereco_relativo_por(instalacao, href, ACAO, "id_bloco", bloco)?;
    let (_, consulta) = href.split_once('?').context("ConsultaDeAnotacaoAusente")?;
    let q = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        q.sem_chaves_repetidas()
            && consulta.split('&').count() == 9
            && q.unico("id_bloco_anotacao") == Ok(bloco)
            && q.acao_de_origem() == Ok(LISTA)
            && q.unico("acao_retorno") == Ok(LISTA),
        "LinkDeAnotacaoNaoReconhecido"
    );
    Ok(Oferta {
        url,
        identidade: IdentidadeDoFormulario {
            id_documento: chave_decimal(&q, "id_documento")?.to_owned(),
            sistema: chave_decimal(&q, "infra_sistema")?.to_owned(),
            unidade: chave_decimal(&q, "infra_unidade_atual")?.to_owned(),
        },
    })
}

fn observar<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    esperada: Option<&str>,
    bloco: &str,
    documento: &str,
    envio: &mut V,
) -> anyhow::Result<Foto> {
    let controle = super::ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if esperada.is_some_and(|v| v.split_whitespace().collect::<Vec<_>>().join(" ") != unidade) {
        return Err(FalhaLeitura::UnidadeInesperada.into());
    }
    let instalacao = controle.instalacao;
    let tipo = TipoBloco::Assinatura;
    let url_lista = bloco::link_do_menu(&instalacao, &controle.url, &controle.html, tipo)?;
    let cookie = sessao.cookie().valor()?;
    let html = transporte::decodificar_resposta(envio.get(&url_lista, cookie)?)?;
    let lista = bloco::ler_lista(&html, tipo)?;
    let publicado = lista
        .lista
        .itens
        .iter()
        .find(|item| item.numero == bloco)
        .context("BlocoAusenteNaPagina")?;
    ensure!(publicado.estado == EstadoDoBloco::Gerado, "BlocoNaoGerado");
    let url_detalhe = bloco::resolver_link(
        &instalacao,
        &url_lista,
        lista.href_do_bloco(bloco)?,
        AcaoDoSei::RelBlocoProtocoloListar,
        Some(bloco),
    )?;
    let html = transporte::decodificar_resposta(envio.get(&url_detalhe, cookie)?)?;
    let dom = arvore(&html);
    ensure!(
        controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade.as_str()),
        FalhaLeitura::UnidadeInesperada
    );
    let detalhe = ler_detalhe_anotacoes_literais(&html, bloco, tipo, publicado.estado)
        .map_err(FalhaLeitura::Detalhe)?;
    ensure!(
        detalhe.total_declarado == detalhe.itens.len(),
        "DetalheDoBlocoParcial"
    );
    let mut candidatos = detalhe
        .itens
        .iter()
        .enumerate()
        .filter_map(|(i, item)| (item.documento.as_deref() == Some(documento)).then_some(i));
    let alvo = candidatos.next().context("DocumentoAusenteNoBloco")?;
    ensure!(candidatos.next().is_none(), "DocumentoAmbiguoNoBloco");
    let oferta = oferta(&instalacao, &html, alvo, bloco)?;
    for link in [&controle.url, &url_detalhe] {
        let (_, consulta) = link.split_once('?').context("ConsultaDeBlocoAusente")?;
        let q = ConsultaDoControlador::ler(consulta)?;
        for (nome, valor) in [
            ("infra_sistema", &oferta.identidade.sistema),
            ("infra_unidade_atual", &oferta.identidade.unidade),
        ] {
            if q.valores(nome).next().is_some() {
                ensure!(
                    q.unico(nome) == Ok(valor.as_str()),
                    "UnidadeOuSistemaDoFormularioDivergente"
                );
            }
        }
    }
    Ok(Foto {
        instalacao,
        unidade,
        detalhe,
        alvo,
        oferta,
    })
}

fn unico<'a>(mut itens: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let item = itens.next()?;
    itens.next().is_none().then_some(item)
}

fn anotacao_do_formulario(
    html: &HtmlServido,
    bloco: &str,
    id_documento: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, OPERACAO.formulario)?;
    for (nome, valor) in [
        ("hdnIdBloco", bloco),
        ("hdnIdProtocolo", id_documento),
        ("hdnInfraTipoPagina", "2"),
    ] {
        let campo = unico(
            form.descendentes()
                .filter(|e| e.atributo("name") == Some(nome)),
        )
        .context("IdentidadeDoFormularioAusenteOuAmbigua")?;
        ensure!(
            campo.nome() == "input"
                && campo.atributo("type") == Some("hidden")
                && !campo.presente("disabled")
                && campo.atributo("value") == Some(valor),
            "IdentidadeDoFormularioDivergente"
        );
    }
    let texto = unico(
        form.descendentes()
            .filter(|e| e.atributo("name") == Some("txtAnotacao")),
    )
    .context("TextoDeAnotacaoAusenteOuAmbiguo")?;
    ensure!(
        texto.nome() == "textarea"
            && texto.atributo("maxlength") == Some("2000")
            && !texto.presente("readonly")
            && !texto.presente("disabled"),
        "AnotacaoNaoEditavel"
    );
    Ok(texto.texto())
}

pub(super) fn executar(
    cli: &Cli,
    bloco: &str,
    documento: &str,
    texto: &str,
    confirmar: bool,
) -> anyhow::Result<()> {
    ensure!(
        !bloco.is_empty() && bloco.bytes().all(|b| b.is_ascii_digit()),
        "IdentidadeDoBlocoInvalida"
    );
    let texto = texto.replace("\r\n", "\n").replace('\r', "\n");
    ensure!(
        !texto.contains('\0') && texto.encode_utf16().count() <= 2000,
        "TextoDeAnotacaoInvalido"
    );
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    ensure!(
        !confirmar || sessao.origem() == ORIGEM,
        "ConfirmacaoDeAnotacaoRestritaABancada"
    );
    let mut envio = EnvioHttps;
    let foto = observar(
        &sessao,
        cli.unidade.as_deref(),
        bloco,
        documento,
        &mut envio,
    )?;
    let resposta = envio.get(&foto.oferta.url, sessao.cookie().valor()?)?;
    let codificacao =
        super::codificacao_da_tela(&resposta.mime).context("CharsetDeAnotacaoNaoConfirmado")?;
    let html = transporte::decodificar_resposta(resposta)?;
    let identidade = &foto.oferta.identidade;
    let anterior = anotacao_do_formulario(&html, bloco, &identidade.id_documento)?;
    ensure!(
        foto.detalhe
            .itens
            .get(foto.alvo)
            .is_some_and(|i| i.anotacoes == anterior),
        "AnotacaoDivergenteEntreListaEFormulario"
    );
    let submissao = derivar_submissao(
        &OPERACAO,
        &foto.instalacao,
        &TelaServida {
            url: &foto.oferta.url,
            html: &html,
            codificacao,
        },
        Some(&foto.unidade),
        &[("txtAnotacao", &texto)],
    )?;
    let (_, consulta) = submissao
        .url()
        .split_once('?')
        .context("ActionDeAnotacaoSemConsulta")?;
    let q = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        q.sem_chaves_repetidas()
            && consulta.split('&').count() == 7
            && q.acao_de_origem() == Ok(ACAO.como_na_url())
            && q.unico("id_bloco") == Ok(bloco)
            && q.unico("id_bloco_anotacao") == Ok(bloco)
            && q.unico("infra_sistema") == Ok(identidade.sistema.as_str())
            && q.unico("infra_unidade_atual") == Ok(identidade.unidade.as_str()),
        "ActionDeAnotacaoDivergente"
    );
    let mut nomes = submissao
        .nomes_dos_campos()
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    nomes.sort_unstable();
    ensure!(
        nomes
            == [
                "hdnIdBloco",
                "hdnIdProtocolo",
                "hdnInfraTipoPagina",
                "sbmAlterarRelBlocoProtocolo",
                "txtAnotacao"
            ],
        "CamposDaAnotacaoDivergentes"
    );

    let alterado = confirmar && texto != anterior;
    if alterado {
        let limite = "Anotação não confirmada. Consulte o bloco antes de repetir";
        let resposta = enviar_submissao_via(
            submissao,
            sessao.cookie(),
            transporte::envio_post::enviar_post,
        );
        let releitura =
            observar(&sessao, Some(&foto.unidade), bloco, documento, &mut envio).context(limite)?;
        let RespostaDoEnvio::Html(resposta) = resposta.context(limite)? else {
            return Err(FalhaLeitura::NaoConfirmado).context(limite);
        };
        let retornado =
            anotacao_do_formulario(&resposta, bloco, &identidade.id_documento).context(limite)?;
        let mut esperado = foto.detalhe;
        esperado.itens.get_mut(foto.alvo).context(limite)?.anotacoes = texto.clone();
        ensure!(
            retornado == texto
                && releitura.oferta.identidade == *identidade
                && releitura.detalhe == esperado,
            limite
        );
    }
    if cli.json {
        println!(
            "{}",
            json!({
                "unidade": foto.unidade, "bloco": bloco, "documento": documento,
                "anotacao_anterior": anterior, "anotacao": texto,
                "confirmado": confirmar, "alterado": alterado, "requisicoes": if alterado { 8 } else { 4 },
            })
        );
    } else if alterado {
        println!("Anotação do documento {documento} conferida no bloco {bloco}.");
    } else if confirmar {
        println!("O documento {documento} já tem a anotação solicitada no bloco {bloco}.");
    } else {
        println!(
            "Prévia para o documento {documento} do bloco {bloco}\nAnotação anterior\n{anterior}\nAnotação solicitada\n{texto}"
        );
    }
    Ok(())
}
