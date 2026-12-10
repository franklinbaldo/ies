//! Oferta individual do último agendamento e releitura da barra do mesmo nó.
use super::{ler, link};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{barra_do_no, endereco::conferir_endereco_relativo_por};
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    consulta_do_controlador, decodificar_atributo, derivar_submissao_com_action,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore, javascript::url_da_acao_individual_inline};
use anyhow::{Context, ensure};

const CANCELAR: AcaoDoSei = AcaoDoSei::PublicacaoCancelarAgendamento;
const LISTA: AcaoDoSei = AcaoDoSei::PublicacaoListar;
const AGENDAR: AcaoDoSei = AcaoDoSei::PublicacaoAgendar;
const FORM: &str = "frmPublicacaoLista";
const ID: &str = "hdnInfraItemId";
const SELECIONADOS: &str = "hdnInfraItensSelecionados";
const OP: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CANCELAR,
    formulario: FORM,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnInfraNroItens",
        "hdnInfraItens",
        "hdnInfraItensHash",
        ID,
        SELECIONADOS,
    ],
    campos_ocultos_reescritos: &[ID],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::CancelamentoDoAgendamentoDePublicacao,
    },
};

#[derive(Clone, Copy)]
struct Alvo<'a> {
    processo: &'a str,
    documento: &'a str,
    numero: &'a str,
    publicacao: &'a str,
}

fn preparar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: Option<&str>,
    alvo: Alvo<'_>,
) -> anyhow::Result<SubmissaoDerivada> {
    let lista = ler(
        instalacao,
        tela.html,
        (alvo.documento, alvo.processo),
        alvo.numero,
    )?;
    ensure!(
        lista.len() == 1 && !crate::paginacao_controle::controles_de_paginacao(tela.html),
        "A prévia exige uma lista integral com um único agendamento"
    );
    let dom = arvore(tela.html);
    let form = localizar_formulario(&dom, FORM)?;
    for (nome, esperado) in [
        (ID, ""),
        (SELECIONADOS, ""),
        ("hdnInfraItens", alvo.publicacao),
    ] {
        let mut controles = form.com_id(nome);
        ensure!(
            controles.next().is_some_and(|no| no.nome() == "input"
                && no.atributo("type") == Some("hidden")
                && no.atributo("name") == Some(nome)
                && no.atributo("value") == Some(esperado))
                && controles.next().is_none(),
            "Identificação da publicação ausente, ambígua ou divergente"
        );
    }
    let mut linhas = form
        .elementos("table")
        .filter(|no| no.atributo("summary") == Some("Tabela de Publicações."))
        .flat_map(|no| no.elementos("tr"))
        .skip(1);
    let linha = linhas.next().context("Linha de publicação não oferecida")?;
    let marcados = linha
        .elementos("input")
        .filter(|no| no.atributo("type") == Some("checkbox"))
        .map(|no| no.atributo("value"))
        .collect::<Vec<_>>();
    ensure!(
        marcados == [Some(alvo.publicacao)],
        "Identidade do agendamento divergente"
    );
    let mut ofertas = linha.elementos("a").filter_map(|no| {
        no.atributo("onclick")?
            .trim()
            .starts_with("acaoCancelar")
            .then_some(no)
    });
    let oferta = ofertas
        .next()
        .context("A linha não oferece cancelar o agendamento")?;
    ensure!(ofertas.next().is_none(), "Oferta de cancelamento ambígua");
    ensure!(
        oferta
            .atributo("href")
            .and_then(|href| href.strip_prefix("#ID-"))
            == Some(alvo.publicacao)
            && oferta.atributo("onclick").is_some_and(|js| js.trim()
                == format!("acaoCancelar('{}','{}');", alvo.publicacao, lista[0].data)),
        "O cancelamento aponta para outro agendamento"
    );
    let action = url_da_acao_individual_inline(&dom, FORM, "acaoCancelar")
        .context("Destino de cancelamento individual ausente ou ambíguo")?;
    let action = decodificar_atributo(&action);
    conferir_endereco_relativo_por(
        instalacao,
        &action,
        CANCELAR,
        "id_procedimento",
        alvo.processo,
    )?;
    conferir_endereco_relativo_por(
        instalacao,
        &action,
        CANCELAR,
        "id_documento",
        alvo.documento,
    )?;
    let consulta =
        ConsultaDoControlador::ler(action.split_once('?').context("Ação sem consulta")?.1)?;
    ensure!(
        consulta.acao_de_origem() == Ok(LISTA.como_na_url()) && consulta.unico("arvore") == Ok("1"),
        "O formulário de cancelamento não volta à lista do mesmo documento"
    );
    Ok(derivar_submissao_com_action(
        &OP,
        instalacao,
        tela,
        unidade,
        &[(ID, alvo.publicacao)],
        Some(&action),
    )?)
}

fn aceite(localizacao: &str, post: &str, alvo: Alvo<'_>) -> anyhow::Result<()> {
    let consulta = ConsultaDoControlador::ler(
        consulta_do_controlador(localizacao, post)
            .context("Redirecionamento de cancelamento fora da origem")?,
    )?;
    ensure!(
        consulta.acao() == Ok(LISTA.como_na_url())
            && consulta.acao_de_origem() == Ok(CANCELAR.como_na_url())
            && consulta.unico("id_documento") == Ok(alvo.documento)
            && consulta.unico("id_procedimento") == Ok(alvo.processo)
            && consulta.unico("arvore") == Ok("1"),
        "O redirecionamento não confirmou o contexto do cancelamento"
    );
    Ok(())
}

fn verificar(instalacao: &Instalacao, html: &HtmlServido, alvo: Alvo<'_>) -> anyhow::Result<()> {
    let barra = barra_do_no(html, alvo.documento)?.context("O mesmo documento não foi relido")?;
    let dom = arvore(&barra);
    let mut agenda = None;
    for href in dom.elementos("a").filter_map(|no| no.atributo("href")) {
        ensure!(
            !menciona_acao(href, LISTA),
            "A lista de publicações ainda é oferecida"
        );
        if menciona_acao(href, AGENDAR) {
            ensure!(
                agenda.replace(href).is_none(),
                "Oferta de agendamento ambígua"
            );
        }
    }
    let href = agenda.context("A barra relida não voltou a oferecer agendamento")?;
    conferir_endereco_relativo_por(instalacao, href, AGENDAR, "id_procedimento", alvo.processo)?;
    conferir_endereco_relativo_por(instalacao, href, AGENDAR, "id_documento", alvo.documento)?;
    Ok(())
}

#[cfg(test)]
mod acervo;

pub(crate) fn id_da_publicacao(id: &str) -> anyhow::Result<String> {
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "Informe o ID decimal publicado da publicação"
    );
    Ok(id.to_owned())
}

pub(super) fn tentar_cancelar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    use crate::formulario_web::{RespostaDoEnvio, enviar_submissao_via};
    use crate::processo_concluir::escrita::{Contador, obter_tela};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_com_unidade};
    use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
    use crate::{Documento, DocumentoAcao, Domain};

    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::CancelarPublicacao {
                numero,
                publicacao,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let contexto = pela_lista::Contexto {
            sessao,
            indice,
            instalacao: &instalacao,
            pedido: &pedido,
            publicacao,
            confirmar: *confirmar,
        };
        if pela_lista::tentar(cli, contexto, &mut rede)? {
            return Ok(());
        }
        let aberto = abrir_documento_com_unidade(sessao, &pedido, indice, &mut rede)?;
        let alvo = Alvo {
            processo: &aberto.processo.id,
            documento: &aberto.id_documento,
            numero: &aberto.numero,
            publicacao,
        };
        let url = link(&instalacao, &aberto.html, alvo.documento, alvo.processo)?;
        let (html, mime) = obter_tela(&mut rede, &aberto.cookie, &url)?;
        let tela = TelaServida {
            url: &url,
            html: &html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .context("Codificação da lista de publicações desconhecida")?,
        };
        let submissao = preparar(&instalacao, &tela, aberto.unidade.as_deref(), alvo)?;
        if *confirmar {
            (|| -> anyhow::Result<()> {
                let resposta =
                    enviar_submissao_via(submissao, sessao.cookie, |s, c| rede.post(s, c))?;
                let RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
                    anyhow::bail!("O cancelamento não retornou o redirecionamento observado");
                };
                aceite(
                    resposta
                        .localizacao()
                        .context("O cancelamento não retornou Location")?,
                    resposta.url_do_envio(),
                    alvo,
                )?;
                let arvore_fresca =
                    match crate::processo_obter::reler_html_do_documento_publicado_com_unidade(
                        sessao, &pedido, indice, &mut rede, &aberto,
                    )? {
                        Some(html) => html,
                        None => super::reler_arvore(sessao, &pedido, indice, &mut rede, &aberto)?,
                    };
                verificar(&instalacao, &arvore_fresca, alvo)
            })()
            .context(
                "Cancelamento sem confirmação por releitura. Confira a publicação antes de repetir",
            )?;
        }
        if cli.json {
            let mut valor = serde_json::json!({
                "numero": alvo.numero, "processo": aberto.processo.nup, "publicacao": alvo.publicacao,
                "cancelado": confirmar, "requisicoes": rede.feitas(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else if *confirmar {
            println!(
                "Agendamento {} do documento {} cancelado e conferido pela árvore.",
                alvo.publicacao, alvo.numero
            );
        } else {
            println!(
                "Prévia: cancelar o agendamento {} do documento {}. Use --confirmar no treinamento.",
                alvo.publicacao, alvo.numero
            );
        }
        Ok(())
    }))
}

mod pela_lista;
