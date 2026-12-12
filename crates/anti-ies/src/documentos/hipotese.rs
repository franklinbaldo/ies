//! Campos e validação de nível de acesso e hipótese legal no anti-IES (#1725).
use super::campo_formulario_unico;
use crate::processo_criacao::nome_hipotese;

pub(crate) fn campos_form() -> &'static str {
    "<input type='radio' id='optRestrito' name='rdoNivelAcesso' value='1'>\
     <select id='selHipoteseLegal' name='selHipoteseLegal'><option value='null' selected>Selecione</option></select>"
}

pub(crate) fn script_ajax(hash: &str) -> String {
    format!(
        "\nobjAjaxHipoteseLegal = new infraAjaxMontarSelect('selHipoteseLegal','controlador_ajax.php?acao_ajax=hipotese_legal_select_nome_base_legal&infra_hash={hash}');\n"
    )
}

fn tem_campo(corpo: &str, nome: &str) -> bool {
    corpo
        .split('&')
        .any(|campo| campo.split('=').next() == Some(nome))
}

/// Valida `rdoNivelAcesso` e `selHipoteseLegal` no POST criador do documento.
pub(crate) fn extrair_do_post(corpo: &str) -> Option<(u8, Option<(String, &'static str)>)> {
    let nivel = campo_formulario_unico(corpo, "rdoNivelAcesso")?;
    let hipotese = campo_formulario_unico(corpo, "selHipoteseLegal");
    if hipotese.is_none() && tem_campo(corpo, "selHipoteseLegal") {
        return None;
    }
    match (nivel.as_str(), hipotese.as_deref()) {
        ("0", None | Some("null")) => Some((0, None)),
        ("1", Some(id)) => {
            let nome = nome_hipotese(id)?;
            Some((1, Some((id.to_owned(), nome))))
        }
        _ => None,
    }
}

/// Igual a [`extrair_do_post`], mantendo compatibilidade quando `rdoNivelAcesso` é omitido.
pub(crate) fn extrair_do_post_com_padrao_publico(
    corpo: &str,
) -> Option<(u8, Option<(String, &'static str)>)> {
    if !tem_campo(corpo, "rdoNivelAcesso") {
        let hipotese = campo_formulario_unico(corpo, "selHipoteseLegal");
        if hipotese.is_none() && tem_campo(corpo, "selHipoteseLegal") {
            return None;
        }
        return match hipotese.as_deref() {
            None | Some("null") => Some((0, None)),
            _ => None,
        };
    }
    extrair_do_post(corpo)
}
