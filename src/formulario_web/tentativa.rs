use super::enviar_submissao_via;
use super::{ErroSubmissaoFormulario, RespostaDoEnvio, RespostaDoPost, SubmissaoDerivada};
use crate::transporte::FalhaTransporte;
use crate::transporte::sessao::CookieDaSessao;
use std::io::Read;

#[derive(Debug)]
pub(crate) enum FalhaNaTentativa {
    AntesDoTransporte(ErroSubmissaoFormulario),
    RecusaExplicitaDoSei(String),
    AposChamarTransporte(ErroSubmissaoFormulario),
}

/// Distingue a falha antes de chamar o transporte, a recusa explícita de
/// validação do SEI e a falha após chamar o transporte.
/// A chamada ao transporte ainda não comprova que o servidor aplicou a ação.
pub(crate) fn tentar_submissao_via<R: Read>(
    submissao: SubmissaoDerivada,
    cookie: &CookieDaSessao,
    enviar: impl FnOnce(SubmissaoDerivada, &str) -> Result<RespostaDoPost<R>, FalhaTransporte>,
) -> Result<RespostaDoEnvio, FalhaNaTentativa> {
    let mut chamou_transporte = false;
    enviar_submissao_via(submissao, cookie, |submissao, cookie| {
        chamou_transporte = true;
        enviar(submissao, cookie)
    })
    .map_err(|erro| {
        if chamou_transporte {
            match erro {
                ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem) => {
                    FalhaNaTentativa::RecusaExplicitaDoSei(mensagem)
                }
                outro => FalhaNaTentativa::AposChamarTransporte(outro),
            }
        } else {
            FalhaNaTentativa::AntesDoTransporte(erro)
        }
    })
}
