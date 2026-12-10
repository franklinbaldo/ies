use super::ErroProcessoComentarios;

pub(crate) fn endereco_do_cadastro_vazio(
    instalacao: &crate::instalacao::Instalacao,
    localizacao: Option<&str>,
    lista: &str,
    id: &str,
    unidade: Option<&str>,
) -> Result<String, ErroProcessoComentarios> {
    let consulta = localizacao
        .and_then(|loc| crate::formulario_web::consulta_do_controlador(loc, lista))
        .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    let relativo = format!("controlador.php?{consulta}");
    let url = crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &relativo,
        crate::acao_do_sei::AcaoDoSei::ComentarioCadastrar,
        id,
    )
    .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    if let Some(unidade) = unidade {
        conferir_unidade_da_consulta(&relativo, unidade)?;
    }
    Ok(url)
}

pub(super) fn conferir_unidade_da_consulta(
    url: &str,
    unidade: &str,
) -> Result<(), ErroProcessoComentarios> {
    let consulta = url
        .split_once('?')
        .map(|(_, consulta)| consulta)
        .ok_or(ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    let consulta = crate::consulta_do_controlador::ConsultaDoControlador::ler(consulta)
        .map_err(|_| ErroProcessoComentarios::RedirecionamentoNaoComprovado)?;
    if consulta.unico("infra_unidade_atual").ok() != Some(unidade)
        || unidade.is_empty()
        || !unidade.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(ErroProcessoComentarios::RedirecionamentoNaoComprovado);
    }
    Ok(())
}

fn acao_do_formulario(html: &crate::tela_html::HtmlServido, formulario: &str) -> Option<String> {
    let dom = crate::tela_html::arvore(html);
    let forms = dom.com_id(formulario).collect::<Vec<_>>();
    let [form] = forms.as_slice() else {
        return None;
    };
    (form.nome() == "form")
        .then(|| form.atributo("action").map(str::to_owned))
        .flatten()
}

pub(crate) fn formulario_confirma_escopo(
    instalacao: &crate::instalacao::Instalacao,
    html: &crate::tela_html::HtmlServido,
    formulario: &str,
    acao: crate::acao_do_sei::AcaoDoSei,
    id: &str,
    unidade: &str,
) -> bool {
    let Some(action) = acao_do_formulario(html, formulario) else {
        return false;
    };
    crate::arvore_processo::conferir_endereco_relativo(instalacao, &action, acao, id).is_ok()
        && conferir_unidade_da_consulta(&action, unidade).is_ok()
}
