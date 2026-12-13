//! Prioridade legal sintética (`selTipoPrioridade`) para a bancada `anti-ies`.
use crate::escapar;
use std::fmt::Write as _;

pub(super) const PRIORIDADES: [(&str, &str); 2] = [
    ("1", "Pessoa com Deficiência - PcD"),
    ("2", "Idoso com mais de 80 anos - ESPECIAL"),
];

pub(super) fn select_html(selecionada: Option<&str>) -> String {
    let mut html = String::from("<select id='selTipoPrioridade' name='selTipoPrioridade'>");
    let sel_null = if selecionada.is_none() {
        " selected"
    } else {
        ""
    };
    html.push_str(&format!("<option value='null'{sel_null}> </option>"));
    for (id, nome) in PRIORIDADES {
        let sel = if selecionada == Some(id) {
            " selected"
        } else {
            ""
        };
        let _ = write!(
            html,
            "<option value='{}'{sel}>{}</option>",
            escapar(id),
            escapar(nome)
        );
    }
    html.push_str("</select>");
    html
}

pub(super) fn resolver_enviada(
    valor: Option<&str>,
) -> Result<Option<(&'static str, &'static str)>, ()> {
    match valor {
        None | Some("null") | Some("") => Ok(None),
        Some(id) => PRIORIDADES
            .iter()
            .copied()
            .find(|(cid, _)| *cid == id)
            .map(Some)
            .ok_or(()),
    }
}
