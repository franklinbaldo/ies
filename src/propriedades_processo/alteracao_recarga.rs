use super::*;

// A recarga de tipo não grava. Derivar o salvar exclusivamente do HTML novo.
pub(super) fn recarregar_tipo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    instalacao: &Instalacao,
    (nup, id): (&str, &str),
    unidade: Option<&str>,
    (esperado, especificacao): (&PropriedadesLidas, &str),
) -> Result<SubmissaoDerivada, ErroAlterar> {
    let url = submissao.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(submissao, sessao.cookie, |submissao, cookie| {
        let resposta = rede.post(submissao, cookie)?;
        mime.clone_from(&resposta.resposta.mime);
        Ok(resposta)
    })?;
    let RespostaDoEnvio::Html(html) = resposta else {
        return Err(ErroAlterar::RecargaDoTipoDivergente);
    };
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&mime)
        .ok_or(ErroAlterar::CharsetNaoSuportado)?;
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao,
    };
    let (recarregado, salvar) = preparar(
        instalacao,
        &tela,
        nup,
        id,
        Campo::Especificacao,
        especificacao,
        unidade,
    )?;
    if &recarregado != esperado {
        return Err(ErroAlterar::RecargaDoTipoDivergente);
    }
    Ok(salvar)
}
