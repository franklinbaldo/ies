use super::{Contexto, ControleLido, OrigemDoTrabalho, Rede, conferir_trabalho};
use super::{link_do_processo_no_controle, submissao_no_controle};
use crate::pesquisa_web::fluxo::conferir_unidade_do_controle;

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
