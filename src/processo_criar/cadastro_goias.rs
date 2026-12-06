//! Campos públicos da forma observada na criação em Goiás.
use crate::processo_criar_cadastro::ErroCadastro;
use crate::tela_html::{Elemento, HtmlServido, arvore};

pub(super) fn campos_publicos(
    html: &HtmlServido,
    id_tipo: &str,
) -> Result<Vec<(&'static str, String)>, ErroCadastro> {
    let dom = arvore(html);
    let Some(form) = dom.com_id("frmProcedimentoCadastro").next() else {
        return Err(ErroCadastro::CadastroDeProcessoAusenteOuRepetido);
    };
    // A combinação distingue esta forma dos cadastros anteriores.
    if ![
        "hdnContatoObject",
        "hdnAssuntoIdentificador",
        "selTipoPrioridade",
    ]
    .iter()
    .all(|nome| {
        form.descendentes()
            .any(|c| c.atributo("name") == Some(*nome))
    }) {
        return Ok(Vec::new());
    }
    let mut campos = Vec::new();
    for (nome, esperado) in [
        ("selTipoProcedimento", id_tipo),
        ("selTipoPrioridade", "null"),
        ("selGrauSigilo", "null"),
        ("selHipoteseLegal", "null"),
    ] {
        let select = controle(form, nome, "select")?;
        let opcoes: Vec<_> = select.elementos("option").collect();
        let marcadas: Vec<_> = opcoes.iter().filter(|o| o.presente("selected")).collect();
        let valor = match marcadas.as_slice() {
            [] => opcoes.first(),
            [unica] => Some(*unica),
            _ => None,
        }
        .filter(|o| !o.presente("disabled"))
        .and_then(|o| o.atributo("value"));
        if valor != Some(esperado) {
            return Err(ErroCadastro::CampoDoCadastroGoiasDivergente(nome));
        }
        campos.push((nome, esperado.to_owned()));
    }
    for nome in [
        "txtAssunto",
        "txtInteressadoProcedimento",
        "txtInteressadoUsuario",
    ] {
        controle(form, nome, "input")?;
        campos.push((nome, String::new()));
    }
    controle(form, "txaObservacoes", "textarea")?;
    campos.push(("txaObservacoes", String::new()));
    Ok(campos)
}

fn controle<'a>(
    form: Elemento<'a>,
    nome: &'static str,
    tipo: &str,
) -> Result<Elemento<'a>, ErroCadastro> {
    let encontrados: Vec<_> = form
        .descendentes()
        .filter(|c| c.atributo("name") == Some(nome))
        .collect();
    match encontrados.as_slice() {
        [unico] if unico.nome() == tipo && !unico.presente("disabled") => Ok(*unico),
        _ => Err(ErroCadastro::CampoDoCadastroGoiasDivergente(nome)),
    }
}
