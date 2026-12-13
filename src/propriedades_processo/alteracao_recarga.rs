use super::*;

// A recarga de tipo não grava. Derivar o salvar exclusivamente do HTML novo.
pub(super) struct TelaRecarregada {
    pub(super) url: String,
    pub(super) html: crate::tela_html::HtmlServido,
    pub(super) codificacao: crate::formulario_web::CodificacaoDaTela,
    pub(super) propriedades: PropriedadesLidas,
}

pub(super) fn recarregar_tela<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    (nup, id): (&str, &str),
    esperado: &PropriedadesLidas,
) -> Result<TelaRecarregada, ErroAlterar> {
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
    let propriedades = ler_propriedades(&html, nup, id, FonteDasPropriedades::Alterar)?;
    if !recarregado_compativel(&propriedades, esperado) {
        return Err(ErroAlterar::RecargaDoTipoDivergente);
    }
    Ok(TelaRecarregada {
        url,
        html,
        codificacao,
        propriedades,
    })
}

pub(super) fn recarregar_tipo<V: EnvioDoProcesso>(
    sessao: &SessaoDoProcesso<'_>,
    rede: &mut Contador<'_, V>,
    submissao: SubmissaoDerivada,
    instalacao: &Instalacao,
    (nup, id): (&str, &str),
    unidade: Option<&str>,
    (esperado, especificacao): (&mut PropriedadesLidas, &str),
) -> Result<SubmissaoDerivada, ErroAlterar> {
    let recarregada = recarregar_tela(sessao, rede, submissao, (nup, id), esperado)?;
    let tela = TelaServida {
        url: &recarregada.url,
        html: &recarregada.html,
        codificacao: recarregada.codificacao,
    };
    let (_, salvar) = preparar(
        instalacao,
        &tela,
        nup,
        id,
        Campo::Especificacao,
        especificacao,
        unidade,
    )?;
    esperado.assuntos = recarregada.propriedades.assuntos;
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
        && recarregado.id_prioridade == esperado.id_prioridade
        && recarregado.prioridade == esperado.prioridade
        && recarregado.data_de_geracao == esperado.data_de_geracao
        && recarregado.fonte == esperado.fonte
}
