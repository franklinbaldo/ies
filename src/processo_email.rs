//! Oferta de correspondência eletrônica do processo (PEN1 e Goiás).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento_email::web::scripts;
use crate::documento_email::web::{self, Email};
use crate::formulario_web::TelaServida;
use crate::indice_local::{ChaveDoLink, unidade_dos_links};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::{HtmlServido, arvore};
use anyhow::{Context, Result, ensure};

pub(crate) const ACAO: AcaoDoSei = AcaoDoSei::ProcedimentoEnviarEmail;

pub(crate) fn conferir_endereco(inst: &Instalacao, url: &str, processo: &str) -> Result<String> {
    let url = conferir_endereco_relativo_por(inst, url, ACAO, "id_procedimento", processo)?;
    let consulta = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q))?;
    ensure!(
        consulta.valores("id_documento").next().is_none(),
        "Oferta não corresponde ao processo inteiro"
    );
    Ok(url)
}

fn conferir_endereco_guardado(inst: &Instalacao, url: &str, processo: &str) -> Result<String> {
    let prefixo = format!("{}/", inst.url_base());
    let relativo = url
        .strip_prefix(&prefixo)
        .context("Oferta guardada fora da instalação")?;
    conferir_endereco(inst, relativo, processo)
}

pub(crate) fn link_do_formulario(
    inst: &Instalacao,
    tela: &HtmlServido,
    processo: &str,
) -> Result<String> {
    let dom = arvore(tela);
    let mut urls = Vec::new();
    for script in scripts(&dom) {
        let texto = script.texto();
        let mut linhas = texto.lines().map(str::trim);
        while let Some(linha) = linhas.next() {
            if let Some(literal) = linha.strip_prefix("var linkProcedimentoEnviarEmail = '") {
                let href = literal
                    .strip_suffix("';")
                    .context("Variável de envio fora da forma original")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            } else if linha == "function enviarEmailProcedimento(){" {
                let chamada = linhas.next().context("Função de envio sem janela")?;
                let (_, url) = chamada
                    .strip_prefix("abrirJanela('")
                    .and_then(|a| a.split_once("','"))
                    .context("Janela de envio fora da forma original")?;
                let (href, _) = url
                    .split_once('\'')
                    .context("Endereço de envio não literal")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            }
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("Endereço de envio do processo ausente ou ambíguo")
    };
    Ok(url.clone())
}

fn ler_formulario<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    url: &str,
    processo: &str,
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<crate::formulario_web::SubmissaoDerivada> {
    let (html, mime) = obter_tela(rede, cookie, url)?;
    web::derivar_processo(
        instalacao,
        &TelaServida {
            url,
            html: &html,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .context("Charset da tela de envio não reconhecido")?,
        },
        processo,
        unidade,
        email,
    )
}

/// Uma oferta guardada pode estar vencida, mas uma recusa de transporte não
/// autoriza nova navegação. Só 404/410 ou formulário/escopo desmentido permitem
/// voltar à janela publicada na árvore fresca.
fn tentar_formulario_guardado<V: EnvioDoProcesso>(
    rede: &mut Contador<'_, V>,
    cookie: &str,
    instalacao: &Instalacao,
    url: &str,
    processo: &str,
    unidade: Option<&str>,
    email: &Email<'_>,
) -> Result<Option<crate::formulario_web::SubmissaoDerivada>> {
    let Ok(url) = conferir_endereco_guardado(instalacao, url, processo) else {
        return Ok(None);
    };
    let (html, mime) = match obter_tela(rede, cookie, &url) {
        Ok(tela) => tela,
        Err(FalhaDaTela::Transporte(crate::transporte::FalhaTransporte::Status(status)))
            if matches!(status.status, 404 | 410) =>
        {
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Charset da tela de envio não reconhecido")?,
    };
    Ok(web::derivar_processo(instalacao, &tela, processo, unidade, email).ok())
}

pub(crate) fn tentar_enviar(cli: &crate::Cli) -> Option<anyhow::Result<()>> {
    use crate::arvore_processo::janela_email_do_processo;
    use crate::cli_processo::{Processo, ProcessoAcao};
    use crate::processo_concluir::escrita::{Contador, leitura};
    use crate::processo_concluir_cli::com_sessao;
    use crate::processo_obter::abrir_para_escrever;
    use crate::visao_do_controle::EnvioHttps;

    let crate::Domain::Processo(Processo {
        acao:
            Some(ProcessoAcao::EnviarEmail {
                numero,
                de,
                para,
                assunto,
                mensagem,
                confirmar,
            }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    let email = Email {
        de,
        para,
        assunto,
        mensagem,
    };
    Some(web::validar(&email).and_then(|()| {
        com_sessao(cli, |sessao, indice| {
            if *confirmar {
                crate::origem_de_treinamento::exigir_origem(sessao.origem)?;
            }
            let instalacao =
                Instalacao::interpretar(sessao.origem).context("Instalação inválida")?;
            let mut envio = EnvioHttps;
            let mut rede = Contador::novo(&mut envio);
            let (aberto, acoes) = abrir_para_escrever(
                sessao,
                &leitura(numero, cli.unidade.as_deref(), true),
                indice,
                &mut rede,
            )?;
            let alvo = aberto.arvore.processo.id.as_str();
            let janela =
                janela_email_do_processo(&instalacao, acoes.html_da_arvore.as_str(), alvo)?;
            let geracao = crate::sessao_login::geracao_da_sessao(&acoes.cookie);
            let unidade_id = unidade_dos_links(sessao.url_do_controle).ok();
            let chave = unidade_id.as_deref().map(|unidade| ChaveDoLink {
                geracao_sessao: &geracao,
                unidade,
                acao: ACAO,
                alvo,
            });
            let url_guardada = chave
                .and_then(|chave| indice.link(&instalacao, chave))
                .map(|url| url.url().to_owned());
            let formulario = if let Some(url) = url_guardada {
                match tentar_formulario_guardado(
                    &mut rede,
                    &acoes.cookie,
                    &instalacao,
                    &url,
                    alvo,
                    aberto.unidade.as_deref(),
                    &email,
                )? {
                    Some(formulario) => Some(formulario),
                    None => {
                        if let Some(chave) = chave {
                            indice.esquecer_link_lido(&instalacao, chave, &url);
                        }
                        None
                    }
                }
            } else {
                None
            };
            let post = if let Some(formulario) = formulario {
                formulario
            } else {
                let (tela, _) = obter_tela(&mut rede, &acoes.cookie, janela.as_str())?;
                let url = link_do_formulario(&instalacao, &tela, alvo)?;
                let post = ler_formulario(
                    &mut rede,
                    &acoes.cookie,
                    &instalacao,
                    &url,
                    alvo,
                    aberto.unidade.as_deref(),
                    &email,
                )?;
                if let Some(chave) = chave {
                    indice.guardar_link(&instalacao, chave, &url);
                }
                post
            };
            let correspondencia = if *confirmar {
                Some(web::confirmar(
                    &mut rede,
                    sessao,
                    &instalacao,
                    (alvo, numero.as_str()),
                    &acoes.html_da_arvore,
                    &acoes.cookie,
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
                let mut valor = serde_json::to_value(ReciboEmailProcesso {
                    processo: numero.as_str(),
                    id_procedimento: alvo,
                    correspondencia: correspondencia.as_ref(),
                    estado,
                    requisicoes: rede.feitas(),
                })?;
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!(
                    "Envio do processo {} ({})",
                    numero.as_str(),
                    estado.codigo()
                );
            }
            Ok(())
        })
    }))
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
struct ReciboEmailProcesso<'a, C: ?Sized> {
    processo: &'a str,
    id_procedimento: &'a str,
    correspondencia: Option<&'a C>,
    estado: EstadoEnvioEmail,
    requisicoes: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_email_processo_preserva_json_legado() {
        for (estado, texto, corr) in [
            (EstadoEnvioEmail::Previa, "previa", None),
            (EstadoEnvioEmail::Confirmado, "confirmado", Some("ok")),
        ] {
            let novo = serde_json::to_value(ReciboEmailProcesso {
                processo: "00001.000001/2026-01",
                id_procedimento: "20",
                correspondencia: corr,
                estado,
                requisicoes: 4,
            })
            .unwrap();
            let legado = serde_json::json!({
                "processo": "00001.000001/2026-01",
                "id_procedimento": "20",
                "correspondencia": corr,
                "estado": texto,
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
