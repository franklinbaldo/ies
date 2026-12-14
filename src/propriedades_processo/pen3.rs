//! Compatibilidade do formulário observado no PEN3 ao incluir/retirar assuntos.
use super::*;

pub(in crate::propriedades_processo) fn ajustar_assunto_pen3(
    html: &crate::tela_html::HtmlServido,
    id_inclusao: Option<&str>,
    pares: &mut Vec<(&'static str, String)>,
) -> Result<(), ErroPropriedades> {
    let dom = crate::tela_html::arvore(html);
    let formulario = dom
        .com_id(FORMULARIO)
        .next()
        .ok_or(ErroPropriedades::FormularioDasPropriedadesAusente)?;
    let campos = &Campos { formulario };
    let prioridade = campos.unico("selTipoPrioridade")?;
    let assunto = campos.unico("hdnIdAssunto")?;
    for nome in ["hdnContatoObject", "hdnAssuntoIdentificador"] {
        let _ = campos.unico(nome)?;
    }
    if prioridade.nome() != "select"
        || assunto.atributo("type") != Some("hidden")
        || !valor(assunto).is_empty()
        || valor(campos.unico("hdnInfraTipoPagina")?) != "2"
        || valor(campos.unico("hdnStaNivelAcessoGlobal")?) != "0"
        || pares.iter().any(|(nome, _)| *nome == "selAssuntos")
    {
        return Err(ErroPropriedades::CadastroDeAssuntoPen3Divergente);
    }
    if !pares.iter().any(|(nome, _)| *nome == "selTipoPrioridade") {
        pares_select(campos, "selTipoPrioridade", pares)?;
    }
    for nome in ["selTipoPrioridade", "selGrauSigilo", "selHipoteseLegal"] {
        if !pares
            .iter()
            .any(|(chave, valor)| *chave == nome && valor == "null")
        {
            return Err(ErroPropriedades::CadastroDeAssuntoPen3Divergente);
        }
    }
    if let Some(id) = id_inclusao {
        pares.push(("hdnIdAssunto", id.to_owned()));
        pares.push(("selAssuntos", id.to_owned()));
    }
    Ok(())
}
