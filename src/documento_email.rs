//! Envio por e-mail do documento selecionado e releitura do seu processo.
mod oferta;
pub(crate) mod web;

use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::Context;

pub(crate) fn tentar_enviar(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Documento(Documento {
        acao:
            Some(DocumentoAcao::EnviarEmail {
                numero,
                de,
                para,
                assunto,
                mensagem,
                confirmar,
            }),
        processo,
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some((|| {
        let processo = processo
            .as_ref()
            .context("Informe --processo NUP para enviar o documento")?;
        let email = web::Email {
            de,
            para,
            assunto,
            mensagem,
        };
        web::validar(&email)?;
        com_sessao(cli, |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
            }
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let aberto = abrir_documento_na_arvore(
                sessao,
                &PedidoDoDocumento {
                    numero,
                    processo: Some(processo),
                    unidade: cli.unidade.as_deref(),
                    anexo: PedidoDoAnexo::default(),
                },
                indice,
                &mut rede,
            )?;
            let alvo = (aberto.processo.id.as_str(), aberto.id_documento.as_str());
            let post = oferta::preparar(&instalacao, sessao, indice, &aberto, &mut rede, &email)?;
            let correspondencia = if *confirmar {
                Some(web::confirmar(
                    &mut rede,
                    sessao,
                    &instalacao,
                    (alvo.0, &aberto.processo.nup),
                    &aberto.html,
                    &aberto.cookie,
                    post,
                )?)
            } else {
                None
            };
            let estado = if correspondencia.is_some() {
                EstadoEnvioEmail::Confirmado
            } else {
                EstadoEnvioEmail::Previa
            };
            if cli.json {
                let mut valor = serde_json::to_value(ReciboEmail {
                    numero: &aberto.numero,
                    processo: &aberto.processo.nup,
                    id_documento: alvo.1,
                    id_procedimento: alvo.0,
                    correspondencia: correspondencia.as_ref(),
                    estado,
                    requisicoes: rede.feitas(),
                })?;
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!("Envio do documento {} ({})", aberto.numero, estado.codigo());
            }
            Ok(())
        })
    })())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoEnvioEmail {
    Previa,
    Confirmado,
}

impl EstadoEnvioEmail {
    const fn codigo(self) -> &'static str {
        match self {
            Self::Previa => "previa",
            Self::Confirmado => "confirmado",
        }
    }
}

#[derive(serde::Serialize)]
struct ReciboEmail<'a, C: ?Sized> {
    numero: &'a str,
    processo: &'a str,
    id_documento: &'a str,
    id_procedimento: &'a str,
    correspondencia: Option<&'a C>,
    estado: EstadoEnvioEmail,
    requisicoes: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_email_preserva_json_legado_para_previa_e_confirmado() {
        for (estado, texto, corr) in [
            (EstadoEnvioEmail::Previa, "previa", None),
            (EstadoEnvioEmail::Confirmado, "confirmado", Some("ok")),
        ] {
            let novo = serde_json::to_value(ReciboEmail {
                numero: "0001234",
                processo: "00001.000001/2026-01",
                id_documento: "10",
                id_procedimento: "20",
                correspondencia: corr,
                estado,
                requisicoes: 3,
            })
            .unwrap();
            let legado = serde_json::json!({
                "numero": "0001234",
                "processo": "00001.000001/2026-01",
                "id_documento": "10",
                "id_procedimento": "20",
                "correspondencia": corr,
                "estado": texto,
                "requisicoes": 3,
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}
