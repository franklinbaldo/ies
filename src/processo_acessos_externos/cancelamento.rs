//! Cancelamento de acesso externo por identidade da linha e releitura.
#[cfg(test)]
use super::ler;
use super::{UsoDaLista, abrir_lista, id_da_linha, ler_lista, mesmo_escopo};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::{
    conferir_endereco_relativo, conferir_endereco_relativo_por,
};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::tela_html::{HtmlServido, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context, ensure};
#[cfg(test)]
use serde_json::json;

const ACAO: AcaoDoSei = AcaoDoSei::AcessoExternoCancelar;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: "frmAcessoExternoCancelar",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmSalvar"),
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaMotivo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::CancelamentoDoAcessoExterno,
    },
};

fn endereco(
    instalacao: &Instalacao,
    relativo: &str,
    processo: &str,
    acesso: &str,
    acao_origem: &str,
    acao_retorno: Option<&str>,
) -> anyhow::Result<String> {
    conferir_endereco_relativo(instalacao, relativo, ACAO, processo)?;
    let absoluto =
        conferir_endereco_relativo_por(instalacao, relativo, ACAO, "id_acesso_externo", acesso)?;
    let (_, consulta) = relativo
        .split_once('?')
        .context("ConsultaDeCancelamentoAusente")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    ensure!(
        consulta.sem_chaves_repetidas()
            && consulta.acao_de_origem() == Ok(acao_origem)
            && consulta.valores("acao_retorno").next() == acao_retorno
            && consulta.unico("arvore") == Ok("1"),
        "ContextoDoCancelamentoDeAcessoExternoInvalido"
    );
    Ok(absoluto)
}

fn oferta(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
    acesso: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let area = dom
        .com_id("divInfraAreaTabela")
        .next()
        .context("AreaDeAcessoExternoAusente")?;
    let mut linhas = area.elementos("tr").filter(|tr| {
        tr.elementos("td")
            .next()
            .and_then(|selecao| id_da_linha(selecao).ok())
            == Some(acesso)
    });
    let linha = linhas.next().context("AcessoExternoAusente")?;
    ensure!(linhas.next().is_none(), "LinhaDeAcessoExternoAmbigua");
    let mut candidatos = linha
        .elementos("a")
        .filter_map(|no| no.atributo("onclick"))
        .filter_map(|codigo| {
            codigo
                .trim()
                .strip_prefix("acaoCancelarDisponibilizacao('")
                .and_then(|argumento| argumento.split_once("')"))
                .filter(|(_, sufixo)| matches!(sufixo.trim(), "" | ";" | "; return false;"))
                .map(|(url, _)| url)
        });
    let href = candidatos
        .next()
        .context("CancelamentoDeAcessoExternoNaoOferecido")?;
    ensure!(
        candidatos.next().is_none(),
        "OfertaDeCancelamentoDeAcessoExternoAmbigua"
    );
    endereco(
        instalacao,
        href,
        processo,
        acesso,
        "acesso_externo_gerenciar",
        Some("acesso_externo_gerenciar"),
    )
}

fn derivar(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
    acesso: &str,
    motivo: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, OPERACAO.formulario)?;
    let action = form
        .atributo("action")
        .context("AcaoDoCancelamentoAusente")?;
    let url = endereco(
        instalacao,
        action,
        processo,
        acesso,
        "acesso_externo_cancelar",
        None,
    )?;
    let submetido = derivar_submissao(&OPERACAO, instalacao, tela, None, &[("txaMotivo", motivo)])?;
    ensure!(submetido.url() == url, "DestinoDoCancelamentoDivergente");
    Ok(submetido)
}

pub(crate) fn tentar_cancelar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::CancelarAcessoExterno {
                numero,
                acesso,
                motivo,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let motivo = motivo.trim();
        ensure!(!motivo.is_empty(), "MotivoDeCancelamentoVazio");
        if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let lista = abrir_lista(
            sessao,
            numero,
            cli.unidade.as_deref(),
            indice,
            &mut rede,
            UsoDaLista::Revogacao,
        )?;
        let processo = &lista.id_processo;
        let itens = &lista.itens;
        let item = itens
            .iter()
            .find(|item| item.id == *acesso)
            .context("AcessoExternoAusente")?;
        ensure!(item.cancelada_em.is_empty(), "AcessoExternoJaCancelado");
        let modal = oferta(&instalacao, &lista.html, processo, acesso)?;
        if lista.de_oferta_guardada {
            ensure!(
                mesmo_escopo(&lista.url, &modal),
                "EscopoDoCancelamentoDivergente"
            );
        }
        let (html, mime) = obter_tela(&mut rede, &lista.cookie, &modal)?;
        let tela = TelaServida {
            url: &modal,
            html: &html,
            codificacao: codificacao_da_tela(&mime).context("CharsetDeCancelamentoInesperado")?,
        };
        let submissao = derivar(&instalacao, &tela, processo, acesso, motivo)?;
        if lista.de_oferta_guardada {
            ensure!(
                mesmo_escopo(&lista.url, submissao.url()),
                "EscopoDoCancelamentoDivergente"
            );
        }
        let cancelado_em = if *confirmar {
            let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
                rede.post(post, cookie)
            })
            .context("CancelamentoDeAcessoExternoIncerto")?;
            ensure!(
                matches!(resposta, RespostaDoEnvio::Html(_)),
                "CancelamentoDeAcessoExternoIncerto"
            );

            let (depois, _) = obter_tela(&mut rede, &lista.cookie, &lista.url)
                .context("CancelamentoDeAcessoExternoIncerto")?;
            let resultado = ler_lista(&instalacao, &depois, processo)
                .context("CancelamentoDeAcessoExternoIncerto")?;
            if lista.de_oferta_guardada {
                ensure!(
                    resultado.confere_escopo(&lista.url),
                    "CancelamentoDeAcessoExternoIncerto"
                );
            }
            let resultado = resultado.itens;
            let cancelado = resultado
                .iter()
                .find(|atual| atual.id == *acesso)
                .filter(|atual| !atual.cancelada_em.is_empty())
                .context("CancelamentoDeAcessoExternoIncerto")?;
            ensure!(
                resultado.len() == itens.len()
                    && itens
                        .iter()
                        .filter(|original| original.id != *acesso)
                        .all(|original| resultado.contains(original)),
                "CancelamentoDeAcessoExternoIncerto"
            );
            Some(cancelado.cancelada_em.clone())
        } else {
            None
        };
        let estado = if cancelado_em.is_some() {
            EstadoCancelamento::Cancelado
        } else {
            EstadoCancelamento::Previa
        };
        if cli.json {
            let mut valor = serde_json::to_value(ReciboCancelamento {
                processo: numero.as_str(),
                id_acesso_externo: acesso,
                estado,
                motivo,
                cancelada_em: cancelado_em.as_deref(),
                requisicoes: rede.feitas(),
            })?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "Acesso externo {acesso} do processo {}: {}. {motivo}",
                numero.as_str(),
                estado.codigo()
            );
        }
        Ok(())
    }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoCancelamento {
    Previa,
    Cancelado,
}

impl EstadoCancelamento {
    const fn codigo(self) -> &'static str {
        match self {
            Self::Previa => "previa",
            Self::Cancelado => "cancelado",
        }
    }
}

#[derive(serde::Serialize)]
struct ReciboCancelamento<'a> {
    processo: &'a str,
    id_acesso_externo: &'a str,
    estado: EstadoCancelamento,
    motivo: &'a str,
    cancelada_em: Option<&'a str>,
    requisicoes: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_cancelamento_acesso_externo_preserva_json_legado() {
        for (estado, texto, ts) in [
            (EstadoCancelamento::Previa, "previa", None),
            (
                EstadoCancelamento::Cancelado,
                "cancelado",
                Some("11/12/2026 10:00:00"),
            ),
        ] {
            let novo = serde_json::to_value(ReciboCancelamento {
                processo: "00001.000001/2026-01",
                id_acesso_externo: "88",
                estado,
                motivo: "Encerrado",
                cancelada_em: ts,
                requisicoes: 4,
            })
            .unwrap();
            let legado = json!({
                "processo": "00001.000001/2026-01",
                "id_acesso_externo": "88",
                "estado": texto,
                "motivo": "Encerrado",
                "cancelada_em": ts,
                "requisicoes": 4,
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}

#[cfg(test)]
mod acervo {
    use super::*;
    use crate::cassette::{ZipDoAcervo, acervo::gravacao, conferir_cassette_ate, html_da_resposta};
    use std::path::{Path, PathBuf};

    #[test]
    #[ignore = "exige lote original de Goiás em IES_ACERVO_CACHE"]
    fn replay_cancelamento_de_acesso_externo_em_go() {
        let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("acervo verificado"));
        let zip = ZipDoAcervo::ler(&cache.join("lote-c7a4af8d9d70ddc3.zip")).expect("lote GO");
        let card = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cassettes/go/processo-acesso-externo-go--34dedaf86d52.md");
        let gravacao = conferir_cassette_ate(&card, &zip, 120_000_000).expect("hashes do acervo");
        let respostas = gravacao::respostas(&gravacao.json);
        let instalacao = gravacao::instalacao(&gravacao.json).expect("origem GO");
        let [lista, modal, retorno, releitura] =
            [18, 19, 20, 21].map(|passo| respostas.get(passo).expect("passo"));
        assert_eq!(
            (modal.metodo, modal.operacao, modal.status),
            ("GET", "acesso_externo_cancelar", 200)
        );
        assert_eq!(
            (retorno.metodo, retorno.operacao, retorno.status),
            ("POST", "acesso_externo_cancelar", 200)
        );
        let processos = gravacao::parametro(modal.interacao, "id_procedimento");
        let acessos = gravacao::parametro(modal.interacao, "id_acesso_externo");
        let ([processo], [acesso]) = (processos.as_slice(), acessos.as_slice()) else {
            panic!("identidades do modal");
        };
        let html = |resposta: &gravacao::Resposta<'_>| {
            HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML do acervo"))
        };
        let disponiveis = ler(&instalacao, &html(lista), processo).expect("lista inicial");
        assert!(
            disponiveis
                .iter()
                .any(|item| item.id == *acesso && item.cancelada_em.is_empty())
        );
        let url =
            oferta(&instalacao, &html(lista), processo, acesso).expect("oferta de cancelamento");
        assert!(
            modal.interacao["response"]["url"].as_str() == Some(url.as_str()),
            "a oferta deve coincidir com o GET gravado"
        );
        let html_modal = html(modal);
        let tela = TelaServida {
            url: &url,
            html: &html_modal,
            codificacao: crate::formulario_web::CodificacaoDaTela::Utf8,
        };
        let post = derivar(&instalacao, &tela, processo, acesso, "Motivo de ensaio")
            .expect("formulário de cancelamento");
        assert!(
            retorno.interacao["response"]["url"].as_str() == Some(post.url()),
            "a ação servida deve coincidir com o POST gravado"
        );
        let ler_url = |passo: &gravacao::Resposta<'_>| {
            passo.interacao["response"]["url"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let url_lista = ler_url(lista);
        let url_releitura = ler_url(releitura);
        assert!(
            url_lista == url_releitura,
            "a releitura mantém a oferta inicial"
        );
        for campo in ["infra_sistema", "infra_unidade_atual"] {
            let esperado = crate::consulta_do_controlador::id_decimal(&url_lista, campo)
                .expect("escopo numérico da lista");
            assert!(
                [&url, post.url(), &url_releitura].iter().all(|endereco| {
                    crate::consulta_do_controlador::id_decimal(endereco, campo) == Ok(esperado)
                }),
                "{campo} deve ser comprovado na lista, oferta do modal, POST e releitura"
            );
        }
        let corpo = std::str::from_utf8(post.corpo()).expect("formulário codificado");
        let pares: Vec<_> = corpo.split('&').collect();
        assert_eq!(pares.len(), 2);
        assert!(pares.contains(&"txaMotivo=Motivo+de+ensaio"));
        assert!(pares.contains(&"sbmSalvar=Salvar"));
        let cancelados = ler(&instalacao, &html(releitura), processo).expect("lista final");
        assert!(
            cancelados
                .iter()
                .any(|item| item.id == *acesso && !item.cancelada_em.is_empty())
        );
    }
}
