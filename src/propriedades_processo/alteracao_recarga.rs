use super::*;

// A recarga de tipo não grava. Derivar o salvar exclusivamente do HTML novo.
pub(super) fn recarregar_tipo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    instalacao: &Instalacao,
    (nup, id): (&str, &str),
    unidade: Option<&str>,
    (esperado, especificacao): (&mut PropriedadesLidas, &str),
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
    if !recarregado_compativel(&recarregado, esperado) {
        return Err(ErroAlterar::RecargaDoTipoDivergente);
    }
    esperado.assuntos.clone_from(&recarregado.assuntos);
    Ok(salvar)
}

pub(super) fn recarregado_compativel(
    recarregado: &PropriedadesLidas,
    esperado: &PropriedadesLidas,
) -> bool {
    let assuntos_preservados = !recarregado.assuntos.is_empty()
        && esperado
            .assuntos
            .iter()
            .all(|assunto| recarregado.assuntos.contains(assunto));
    assuntos_preservados
        && recarregado.id_tipo == esperado.id_tipo
        && recarregado.tipo == esperado.tipo
        && recarregado.especificacao == esperado.especificacao
        && recarregado.interessados == esperado.interessados
        && recarregado.observacoes == esperado.observacoes
        && recarregado.nivel_de_acesso == esperado.nivel_de_acesso
        && recarregado.id_hipotese_legal == esperado.id_hipotese_legal
        && recarregado.hipotese_legal == esperado.hipotese_legal
        && recarregado.data_de_geracao == esperado.data_de_geracao
        && recarregado.fonte == esperado.fonte
}
