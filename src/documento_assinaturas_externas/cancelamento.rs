//! Cancela a liberação indicada na lista e confirma pela linha relida.
use super::{
    Liberacao, consultar, id_da_linha, id_da_url, id_decimal, ler_lista, linhas_publicadas,
};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDoProcesso,
    OperacaoDeFormulario, RespostaDoEnvio, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao, enviar_submissao_via, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento};
use crate::tela_html::{HtmlServido, arvore};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};
#[cfg(test)]
use serde_json::json;
use time::{PrimitiveDateTime, macros::format_description};

const GERENCIAR: AcaoDoSei = AcaoDoSei::AssinaturaExternaGerenciar;
const CANCELAR: AcaoDoSei = AcaoDoSei::AssinaturaExternaCancelar;
const OPERACAO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: CANCELAR,
    formulario: "frmAcessoExternoCancelar",
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmSalvar"),
    campos_ocultos_exigidos: &[],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["txaMotivo"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDoProcesso {
        o_que: EstadoDoProcesso::CancelamentoDaAssinaturaExterna,
    },
};

#[derive(Clone, Copy)]
struct Alvo<'a> {
    documento: &'a str,
    processo: &'a str,
    acesso: &'a str,
}

impl<'a> Alvo<'a> {
    fn identidade(self) -> (&'a str, &'a str) {
        (self.documento, self.processo)
    }

    fn ancora(self) -> String {
        format!("ID-{}", self.acesso)
    }

    fn endereco(
        self,
        instalacao: &Instalacao,
        relativo: &str,
        acao: AcaoDoSei,
        origem: AcaoDoSei,
        retorno: Option<AcaoDoSei>,
    ) -> anyhow::Result<String> {
        conferir_endereco_relativo_por(instalacao, relativo, acao, "id_documento", self.documento)?;
        conferir_endereco_relativo_por(
            instalacao,
            relativo,
            acao,
            "id_procedimento",
            self.processo,
        )?;
        let absoluto = conferir_endereco_relativo_por(
            instalacao,
            relativo,
            acao,
            "id_acesso_externo",
            self.acesso,
        )?;
        let (_, consulta) = relativo
            .split_once('?')
            .context("ConsultaDeCancelamentoAusente")?;
        let consulta = ConsultaDoControlador::ler(consulta)?;
        ensure!(
            consulta.sem_chaves_repetidas()
                && consulta.acao_de_origem() == Ok(origem.como_na_url())
                && consulta.valores("acao_retorno").next() == retorno.map(AcaoDoSei::como_na_url)
                && consulta.unico("arvore") == Ok("1"),
            "ContextoDeCancelamentoDeAssinaturaExternaInvalido"
        );
        Ok(absoluto)
    }

    fn oferta(self, instalacao: &Instalacao, html: &HtmlServido) -> anyhow::Result<Option<String>> {
        let dom = arvore(html);
        let linhas = linhas_publicadas(instalacao, &dom, self.identidade())?.linhas;
        let mut candidatas = linhas.into_iter().filter(|linha| {
            linha
                .elementos("td")
                .next()
                .and_then(|selecao| id_da_linha(selecao).ok().flatten())
                == Some(self.acesso)
        });
        let linha = candidatas
            .next()
            .context("LiberacaoDeAssinaturaExternaAusente")?;
        ensure!(
            candidatas.next().is_none(),
            "LiberacaoDeAssinaturaExternaAmbigua"
        );
        let celula = linha
            .elementos("td")
            .last()
            .context("AcoesDaLiberacaoAusentes")?;
        let mut acoes = celula.elementos("a").filter_map(|no| {
            let argumento = no
                .atributo("onclick")?
                .trim()
                .strip_prefix("acaoCancelarLiberacao(")?;
            Some((no, argumento))
        });
        let Some((no, argumento)) = acoes.next() else {
            return Ok(None);
        };
        ensure!(
            acoes.next().is_none(),
            "OfertaDeCancelamentoDeAssinaturaExternaAmbigua"
        );
        let ancora = format!("#{}", self.ancora());
        ensure!(
            no.atributo("href") == Some(&ancora),
            "AncoraDeCancelamentoDivergente"
        );
        let relativo = argumento
            .strip_prefix('\'')
            .and_then(|valor| valor.strip_suffix("');"))
            .context("OfertaDeCancelamentoInvalida")?;
        self.endereco(instalacao, relativo, CANCELAR, GERENCIAR, Some(GERENCIAR))
            .map(Some)
    }

    fn derivar(
        self,
        instalacao: &Instalacao,
        tela: &TelaServida<'_>,
        motivo: &str,
    ) -> anyhow::Result<SubmissaoDerivada> {
        let dom = arvore(tela.html);
        let form = localizar_formulario(&dom, OPERACAO.formulario)?;
        let action = form
            .atributo("action")
            .context("AcaoDeCancelamentoAusente")?;
        let url = self.endereco(instalacao, action, CANCELAR, CANCELAR, None)?;
        let submissao =
            derivar_submissao(&OPERACAO, instalacao, tela, None, &[("txaMotivo", motivo)])?;
        ensure!(submissao.url() == url, "DestinoDeCancelamentoDivergente");
        Ok(submissao)
    }

    fn conferir_resposta(self, instalacao: &Instalacao, html: &HtmlServido) -> anyhow::Result<()> {
        let dom = arvore(html);
        let mut total = 0;
        for script in dom.elementos("script") {
            let texto = script.texto();
            let linhas = || texto.lines().map(str::trim);
            for valor in linhas().filter_map(|linha| {
                linha.strip_prefix("infraObterJanelaOrigemModal().location.href = ")
            }) {
                let destino = valor
                    .strip_prefix('\'')
                    .and_then(|valor| valor.strip_suffix("';"))
                    .context("RetornoDeCancelamentoInvalido")?;
                ensure!(
                    linhas().any(|linha| linha == "infraFecharJanelaModal();"),
                    "FechamentoDoModalDeCancelamentoAusente"
                );
                let (relativo, ancora) = destino
                    .split_once('#')
                    .context("AncoraDeCancelamentoAusente")?;
                ensure!(ancora == self.ancora(), "AncoraDeCancelamentoDivergente");
                self.endereco(instalacao, relativo, GERENCIAR, CANCELAR, None)?;
                total += 1;
            }
        }
        ensure!(total == 1, "RetornoDeCancelamentoAusenteOuAmbiguo");
        Ok(())
    }

    fn releitura(
        self,
        instalacao: &Instalacao,
        antes: &[Liberacao],
        html: &HtmlServido,
        oferta_guardada: Option<&str>,
    ) -> anyhow::Result<String> {
        let lista = ler_lista(instalacao, html, self.identidade())?;
        ensure!(
            oferta_guardada.is_none_or(|url| {
                id_da_url(url, "infra_sistema")
                    .is_ok_and(|sistema| lista.sistema.as_deref() == Some(sistema))
                    && id_da_url(url, "infra_unidade_atual")
                        .is_ok_and(|unidade| lista.unidade.as_deref() == Some(unidade))
            }),
            "EscopoDaReleituraDeAssinaturaExternaDivergente"
        );
        let depois = lista.itens;
        let anterior = self.selecionar(antes)?;
        let cancelada = self.selecionar(&depois)?;
        let mut esperada = anterior.clone();
        esperada.cancelamento.clone_from(&cancelada.cancelamento);
        let outra_liberacao = |item: &&Liberacao| item.id.as_deref() != Some(self.acesso);
        ensure!(
            PrimitiveDateTime::parse(
                &cancelada.cancelamento,
                format_description!("[day]/[month]/[year] [hour]:[minute]")
            )
            .is_ok()
                && *cancelada == esperada
                && antes
                    .iter()
                    .filter(outra_liberacao)
                    .eq(depois.iter().filter(outra_liberacao))
                && self.oferta(instalacao, html)?.is_none(),
            "ReleituraDeCancelamentoDivergente"
        );
        Ok(cancelada.cancelamento.clone())
    }

    fn selecionar(self, itens: &[Liberacao]) -> anyhow::Result<&Liberacao> {
        itens
            .iter()
            .find(|item| item.id.as_deref() == Some(self.acesso))
            .context("LiberacaoDeAssinaturaExternaAusente")
    }
}

#[derive(Debug, thiserror::Error)]
#[error("CancelamentoDeAssinaturaExternaIncerto")]
struct CancelamentoIncerto(#[source] anyhow::Error);

pub(super) fn mesmo_escopo(lista: &str, destino: &str) -> bool {
    ["infra_sistema", "infra_unidade_atual"]
        .into_iter()
        .all(|campo| {
            id_da_url(lista, campo).is_ok_and(|valor| id_da_url(destino, campo) == Ok(valor))
        })
}

pub(crate) fn tentar_cancelar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::CancelarAssinaturaExterna {
                numero,
                acesso,
                motivo,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let motivo = motivo.trim();
        ensure!(id_decimal(acesso), "IdDeAssinaturaExternaInvalido");
        ensure!(!motivo.is_empty(), "MotivoDeCancelamentoVazio");
        if *confirmar {
            crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
        }
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let pedido = PedidoDoDocumento {
            numero,
            processo: processo.as_ref(),
            unidade: cli.unidade.as_deref(),
            anexo: PedidoDoAnexo::default(),
        };
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let lista = consultar(sessao, &pedido, indice, &mut rede, true)?;
        let alvo = Alvo {
            documento: &lista.id_documento,
            processo: &lista.id_processo,
            acesso,
        };
        let escopo_guardado = lista.oferta_guardada.then_some(lista.url.as_str());
        ensure!(
            alvo.selecionar(&lista.itens)?.cancelamento.is_empty(),
            "LiberacaoDeAssinaturaExternaJaCancelada"
        );
        let modal = alvo
            .oferta(&instalacao, &lista.html)?
            .context("CancelamentoDeAssinaturaExternaNaoOferecido")?;
        ensure!(
            escopo_guardado.is_none_or(|url| mesmo_escopo(url, &modal)),
            "EscopoDoModalDeAssinaturaExternaDivergente"
        );
        let (html, mime) = obter_tela(&mut rede, &lista.cookie, &modal)?;
        let tela = TelaServida {
            url: &modal,
            html: &html,
            codificacao: codificacao_da_tela(&mime).context("CharsetDeCancelamentoInesperado")?,
        };
        let submissao = alvo.derivar(&instalacao, &tela, motivo)?;
        ensure!(
            escopo_guardado.is_none_or(|url| mesmo_escopo(url, submissao.url())),
            "EscopoDoCancelamentoDeAssinaturaExternaDivergente"
        );
        let cancelada_em = if *confirmar {
            let verificar = || -> anyhow::Result<String> {
                let resposta = enviar_submissao_via(submissao, sessao.cookie, |post, cookie| {
                    rede.post(post, cookie)
                })?;
                let RespostaDoEnvio::Html(html) = resposta else {
                    anyhow::bail!("RedirecionamentoDeCancelamentoInesperado");
                };
                alvo.conferir_resposta(&instalacao, &html)?;
                let (depois, _) = obter_tela(&mut rede, &lista.cookie, &lista.url)?;
                alvo.releitura(&instalacao, &lista.itens, &depois, escopo_guardado)
            };
            Some(verificar().map_err(CancelamentoIncerto)?)
        } else {
            None
        };
        let estado = if cancelada_em.is_some() {
            EstadoCancelamento::Cancelado
        } else {
            EstadoCancelamento::Previa
        };
        if cli.json {
            let mut valor = serde_json::to_value(ReciboCancelamento {
                numero: numero.as_str(),
                processo: &lista.nup,
                id_acesso_externo: acesso,
                estado,
                cancelada_em: cancelada_em.as_deref(),
                requisicoes: rede.feitas(),
            })?;
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "Assinatura externa {acesso} do documento {}: {}.",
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
    numero: &'a str,
    processo: &'a str,
    id_acesso_externo: &'a str,
    estado: EstadoCancelamento,
    cancelada_em: Option<&'a str>,
    requisicoes: u8,
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_cancelamento_assinatura_externa_preserva_json_legado() {
        for (estado, texto, ts) in [
            (EstadoCancelamento::Previa, "previa", None),
            (
                EstadoCancelamento::Cancelado,
                "cancelado",
                Some("11/12/2026 10:00:00"),
            ),
        ] {
            let novo = serde_json::to_value(ReciboCancelamento {
                numero: "0001234",
                processo: "00001.000001/2026-01",
                id_acesso_externo: "55",
                estado,
                cancelada_em: ts,
                requisicoes: 4,
            })
            .unwrap();
            let legado = json!({
                "numero": "0001234",
                "processo": "00001.000001/2026-01",
                "id_acesso_externo": "55",
                "estado": texto,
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
