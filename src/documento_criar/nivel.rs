//! Validação e resolução da hipótese legal no cadastro de documento interno (#1725).
use super::fluxo::ErroNivelDeConfirmacao;
use crate::dominio::NivelDeAcesso;
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::processo_criar_hipotese::{self, ErroHipotese};
use crate::visao_do_controle::EnvioDoControle;

pub(crate) fn validar_nivel_de_confirmacao(
    nivel: Option<NivelDeAcesso>,
    hipotese_legal: Option<&str>,
) -> Result<(), ErroNivelDeConfirmacao> {
    match (nivel, hipotese_legal) {
        (Some(NivelDeAcesso::Publico), None) => Ok(()),
        (Some(NivelDeAcesso::Restrito), Some(escolha))
            if crate::processo_criar_cli::hipotese_legal(escolha).is_ok() =>
        {
            Ok(())
        }
        (None, _) => Err(ErroNivelDeConfirmacao::NivelNaoInformado),
        _ => Err(ErroNivelDeConfirmacao::NivelRestritoSemHipotese),
    }
}

/// Resolve a hipótese legal no cadastro `documento_gerar` quando `--nivel restrito`.
pub(super) fn resolver_no_cadastro<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    requisicoes: &mut u32,
    nivel: Option<NivelDeAcesso>,
    hipotese_legal: Option<&str>,
) -> Result<Option<String>, ErroHipotese> {
    if nivel != Some(NivelDeAcesso::Restrito) {
        return Ok(None);
    }
    let id = processo_criar_hipotese::resolver(
        envio,
        instalacao,
        tela,
        cookie,
        requisicoes,
        hipotese_legal,
    )?;
    Ok(Some(id))
}
