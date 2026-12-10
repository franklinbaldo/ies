use super::super::{IndiceLocal, Instalacao, reuso};
use super::{Alvo, aceite, preparar, verificar};
use crate::Cli;
use crate::formulario_web::TelaServida;
use crate::processo::NumeroProcesso;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_obter::{
    EnvioDoProcesso, PedidoDoDocumento, SessaoDoProcesso, abrir_documento_na_arvore,
};
use crate::visao_do_controle::EnvioDoControle as _;
use anyhow::{Context, ensure};

pub(super) struct Contexto<'a, 's, 'p> {
    pub(super) sessao: &'a SessaoDoProcesso<'s>,
    pub(super) indice: &'a IndiceLocal,
    pub(super) instalacao: &'a Instalacao,
    pub(super) pedido: &'a PedidoDoDocumento<'p>,
    pub(super) publicacao: &'a str,
    pub(super) confirmar: bool,
}

pub(super) fn tentar<V: EnvioDoProcesso>(
    cli: &Cli,
    contexto: Contexto<'_, '_, '_>,
    rede: &mut Contador<'_, V>,
) -> anyhow::Result<bool> {
    let Contexto {
        sessao,
        indice,
        instalacao,
        pedido,
        publicacao,
        confirmar,
    } = contexto;
    let Some(oferta) = reuso::buscar(instalacao, sessao, pedido, indice) else {
        return Ok(false);
    };
    let alvo = Alvo {
        processo: &oferta.processo,
        documento: &oferta.documento,
        numero: &oferta.numero,
        publicacao,
    };
    let (html, mime) = match obter_tela(rede, &oferta.cookie, &oferta.url) {
        Ok(tela) => tela,
        Err(FalhaDaTela::Transporte(erro))
            if erro
                .status_http()
                .is_some_and(|status| matches!(status.status, 400 | 404 | 410)) =>
        {
            reuso::esquecer(indice, instalacao, &oferta);
            return Ok(false);
        }
        Err(FalhaDaTela::Transporte(erro)) => return Err(erro.into()),
        Err(FalhaDaTela::SessaoEncerrada(erro)) => return Err(erro.into()),
        Err(FalhaDaTela::Redirecionada) => {
            anyhow::bail!("A lista de publicações redirecionou durante o reúso")
        }
    };
    let tela = TelaServida {
        url: &oferta.url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Codificação da lista de publicações desconhecida")?,
    };
    let submissao = match preparar(instalacao, &tela, pedido.unidade, alvo) {
        Ok(submissao) => submissao,
        Err(_) => {
            reuso::esquecer(indice, instalacao, &oferta);
            return Ok(false);
        }
    };
    if pedido.unidade.is_some()
        && !crate::consulta_do_controlador::id_decimal(&oferta.url, "infra_sistema").is_ok_and(
            |sistema| {
                crate::colheita_do_controle::compativel_com_unidade(
                    submissao.url(),
                    sistema,
                    &oferta.unidade,
                )
            },
        )
    {
        reuso::esquecer(indice, instalacao, &oferta);
        return Ok(false);
    }
    if confirmar {
        let resposta =
            crate::formulario_web::enviar_submissao_via(submissao, sessao.cookie, |s, c| {
                rede.post(s, c)
            })?;
        let crate::formulario_web::RespostaDoEnvio::Redirecionamento(resposta) = resposta else {
            anyhow::bail!("O cancelamento não retornou o redirecionamento observado");
        };
        aceite(
            resposta
                .localizacao()
                .context("O cancelamento não retornou Location")?,
            resposta.url_do_envio(),
            alvo,
        )?;
        let nup = NumeroProcesso::novo(&oferta.nup)?;
        let pedido_fresco = PedidoDoDocumento {
            numero: pedido.numero,
            processo: Some(&nup),
            unidade: pedido.unidade,
            anexo: pedido.anexo,
        };
        let arvore = abrir_documento_na_arvore(sessao, &pedido_fresco, indice, rede).context(
            "Cancelamento sem confirmação por releitura. Confira a publicação antes de repetir",
        )?;
        ensure!(
            arvore.numero == oferta.numero
                && arvore.id_documento == oferta.documento
                && arvore.processo.id == oferta.processo
                && arvore.processo.nup == oferta.nup,
            "Documento ou processo divergente na releitura"
        );
        verificar(instalacao, &arvore.html, alvo)?;
    }
    publicar_resultado(cli, indice, confirmar, alvo, &oferta.nup, rede.feitas());
    Ok(true)
}

fn publicar_resultado(
    cli: &Cli,
    indice: &IndiceLocal,
    confirmar: bool,
    alvo: Alvo<'_>,
    nup: &str,
    requisicoes: u8,
) {
    if cli.json {
        let mut valor = serde_json::json!({
            "numero": alvo.numero, "processo": nup, "publicacao": alvo.publicacao,
            "cancelado": confirmar, "requisicoes": requisicoes,
        });
        crate::indice_local::anexar_avisos(&mut valor, indice);
        println!("{valor}");
    } else if confirmar {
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
}
