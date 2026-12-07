//! Envio por e-mail do documento selecionado e releitura do seu processo.
pub(crate) mod web;
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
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
                &email,
            )?;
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
