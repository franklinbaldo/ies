use super::{Contexto, ControleLido, OrigemDoTrabalho, Rede, conferir_trabalho};
use super::{link_do_processo_no_controle, submissao_no_controle};
use crate::pesquisa_web::fluxo::conferir_unidade_do_controle;

/// Após uma tentativa anterior, o Controle fresco pode publicar uma oferta
/// diferente da que o login acabou de guardar.
pub(super) fn para_abertura<V>(
    contexto: &Contexto<'_>,
    rede: &mut Rede<'_, V>,
) -> Option<ControleLido> {
    let tela = rede.controle_do_relogin.take()?;
    if rede.requisicoes.total() != 0 {
        return None;
    }
    let unidade = conferir_unidade_do_controle(&tela, contexto.unidade_pedida).ok()?;
    let controle = ControleLido { tela, unidade };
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
