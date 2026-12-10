use super::{Contexto, ControleLido, OrigemDoTrabalho, Rede, conferir_trabalho};
use super::{link_do_processo_no_controle, submissao_no_controle};
use crate::pesquisa_web::fluxo::conferir_unidade_do_controle;

/// Como `abrir_para_escrever`, usando o Controle do relogin somente quando
/// sua sessão e a oferta do processo passam pelas mesmas conferências.
pub(crate) fn abrir_para_escrever_com_controle_do_relogin<V: super::EnvioDoProcesso>(
    sessao: &super::SessaoDoProcesso<'_>,
    pedido: &super::PedidoDoProcesso<'_>,
    indice: &crate::indice_local::IndiceLocal,
    envio: &mut V,
    controle: Option<crate::transporte::envio_post::TelaDoControle>,
) -> Result<(super::ProcessoAberto, super::AcoesDeEstado), super::ErroProcessoObter> {
    let (aberto, acoes, _) =
        super::abrir_para_escrever_interno(sessao, pedido, indice, envio, false, controle)?;
    Ok((aberto, acoes))
}

/// Após uma tentativa anterior, o Controle fresco pode publicar uma oferta
/// diferente da que o login acabou de guardar.
pub(super) fn para_abertura<V>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
) -> Option<ControleLido> {
    let controle = controle_da_retomada(contexto, rede)?;
    match link_do_processo_no_controle(&controle.tela.html, contexto.nup).ok()? {
        Some((id, href)) => {
            conferir_trabalho(
                Some(&href),
                &controle.tela.url,
                &contexto.instalacao,
                OrigemDoTrabalho::Controle { id: &id },
            )
            .ok()?;
        }
        None => {
            submissao_no_controle(contexto, &controle, contexto.nup).ok()?;
        }
    }
    Some(controle)
}

pub(in crate::processo_obter) fn para_pesquisa_de_documento<V>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
    numero: &str,
) -> Option<ControleLido> {
    let controle = controle_da_retomada(contexto, rede)?;
    submissao_no_controle(contexto, &controle, numero).ok()?;
    Some(controle)
}

/// Depois de uma tentativa, o Controle fresco pode oferecer outro link.
fn controle_da_retomada<V>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
) -> Option<ControleLido> {
    let tela = rede.controle_do_relogin.take()?;
    if rede.requisicoes.total() != 0 {
        return None;
    }
    let unidade = conferir_unidade_do_controle(&tela, contexto.unidade_pedida).ok()?;
    Some(ControleLido { tela, unidade })
}
