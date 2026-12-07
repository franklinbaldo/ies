//! Envio por e-mail do documento selecionado e releitura do seu processo.
pub(crate) mod web;
use crate::formulario_web::{RespostaDoEnvio, TelaServida, enviar_submissao_via};
use crate::historico_processo::{ler_andamentos, ler_link_do_historico};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::{PedidoDoAnexo, PedidoDoDocumento, abrir_documento_na_arvore};
use crate::visao_do_controle::{EnvioDoControle as _, EnvioHttps};
use crate::{Cli, Documento, DocumentoAcao, Domain};
use anyhow::{Context, ensure};

const INCERTO: &str = "EnvioDeEmailIncerto: confira o histórico e não repita a confirmação";

fn endereco_de_email(endereco: &str) -> bool {
    let Some((antes, depois)) = endereco.split_once('@') else {
        return false;
    };
    !antes.is_empty()
        && depois.split('.').all(|parte| !parte.is_empty())
        && depois.contains('.')
        && endereco
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+_@".contains(&b))
        && !depois.contains('@')
}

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
        ensure!(
            endereco_de_email(de) && endereco_de_email(para),
            "Remetente ou destinatário inválido"
        );
        ensure!(
            !assunto.trim().is_empty()
                && !assunto.contains(['\r', '\n', '\0'])
                && !mensagem.trim().is_empty()
                && !mensagem.contains('\0'),
            "Informe assunto em uma linha e mensagem não vazia"
        );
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
            let janela = web::janela(&instalacao, &aberto.html, alvo)?;
            let (tela, _) = obter_tela(&mut rede, &aberto.cookie, &janela)?;
            let url = web::link_do_formulario(&instalacao, &tela, alvo)?;
            let (html, mime) = obter_tela(&mut rede, &aberto.cookie, &url)?;
            let post = web::derivar(
                &instalacao,
                &TelaServida {
                    url: &url,
                    html: &html,
                    codificacao: codificacao_da_tela(&mime)
                        .context("Charset da tela de envio não reconhecido")?,
                },
                alvo,
                aberto.unidade.as_deref(),
                &web::Email {
                    de,
                    para,
                    assunto,
                    mensagem,
                },
            )?;
            let correspondencia = if *confirmar {
                let historico = ler_link_do_historico(&instalacao, &aberto.html, alvo.0)?;
                let (antes, _) = obter_tela(&mut rede, &aberto.cookie, historico.as_str())?;
                let antes = ler_andamentos(&antes, &aberto.processo.nup)?;
                ensure!(
                    antes.total_declarado == u64::try_from(antes.itens.len())?,
                    "Histórico inicial incompleto"
                );
                let resposta = enviar_submissao_via(post, sessao.cookie, |pedido, cookie| {
                    rede.post(pedido, cookie)
                });
                // A leitura é independente mesmo quando o HTTP da escrita se perde.
                let (depois, _) =
                    obter_tela(&mut rede, &aberto.cookie, historico.as_str()).context(INCERTO)?;
                let depois = ler_andamentos(&depois, &aberto.processo.nup).context(INCERTO)?;
                let RespostaDoEnvio::Html(aceite) = resposta.context(INCERTO)? else {
                    anyhow::bail!(INCERTO);
                };
                ensure!(web::aceita(&aceite), INCERTO);
                Some(web::novo_registro(antes, depois).context(INCERTO)?)
            } else {
                None
            };
            let estado = if correspondencia.is_some() {
                "confirmado"
            } else {
                "previa"
            };
            if cli.json {
                let mut valor = serde_json::json!({
                    "numero": aberto.numero,
                    "processo": aberto.processo.nup,
                    "id_documento": alvo.1,
                    "id_procedimento": alvo.0,
                    "correspondencia": correspondencia,
                    "estado": estado,
                    "requisicoes": rede.feitas(),
                });
                crate::indice_local::anexar_avisos(&mut valor, indice);
                println!("{valor}");
            } else {
                println!("Envio do documento {} ({estado})", aberto.numero);
            }
            Ok(())
        })
    })())
}
