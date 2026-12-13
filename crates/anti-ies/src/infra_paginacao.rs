//! Paginação Infra compartilhada dos catálogos de unidade no anti-IES.
use crate::processo_envio::{campo_unico, pares};
use std::fmt::Write as _;

pub(crate) const TAMANHO_PAGINA: usize = 50;

pub(crate) fn pagina_do_pedido(metodo: &str, corpo: &str, total: usize) -> Option<usize> {
    let total_paginas = total.div_ceil(TAMANHO_PAGINA).max(1);
    let indice = if metodo == "GET" {
        0
    } else {
        let pares = pares(corpo)?;
        let indice = campo_unico(&pares, "hdnInfraPaginaAtual")?
            .parse::<usize>()
            .ok()?;
        for nome in ["selInfraPaginacaoSuperior", "selInfraPaginacaoInferior"] {
            if let Some(valor) = campo_unico(&pares, nome) {
                let atual = valor.parse::<usize>().ok()?;
                if atual >= total_paginas {
                    return None;
                }
            }
        }
        indice
    };
    (indice < total_paginas).then_some(indice)
}

pub(crate) fn intervalo(total: usize, indice: usize) -> (usize, usize) {
    let inicio = indice * TAMANHO_PAGINA;
    let fim = (inicio + TAMANHO_PAGINA).min(total);
    (inicio, fim)
}

pub(crate) fn legenda(prefixo: &str, total: usize, inicio: usize, fim: usize) -> String {
    if total <= TAMANHO_PAGINA {
        let palavra = if total == 1 { "registro" } else { "registros" };
        format!("{prefixo} ({total} {palavra}):")
    } else {
        format!("{prefixo} ({total} registros - {} a {fim}):", inicio + 1)
    }
}

pub(crate) fn controles(html: &mut String, total: usize, indice: usize) {
    if total <= TAMANHO_PAGINA {
        return;
    }
    let total_paginas = total.div_ceil(TAMANHO_PAGINA);
    let _ = write!(
        html,
        "<input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{indice}'>"
    );
    if indice > 0 {
        html.push_str(
            r#"<a id="lnkInfraPaginaAnteriorSuperior" onclick="infraAcaoPaginar('-',0,'Infra', null);">Anterior</a>"#,
        );
    }
    for pos in ["Superior", "Inferior"] {
        let id = format!("selInfraPaginacao{pos}");
        let _ = write!(
            html,
            r#"<select id="{id}" name="{id}" onchange="infraAcaoPaginar('=',this.value,'Infra',null);">"#
        );
        for p in 0..total_paginas {
            let sel = if p == indice { " selected" } else { "" };
            let _ = write!(html, "<option value='{p}'{sel}>{}</option>", p + 1);
        }
        html.push_str("</select>");
    }
    if indice + 1 < total_paginas {
        html.push_str(
            r#"<a id="lnkInfraProximaPaginaSuperior" onclick="infraAcaoPaginar('+',0,'Infra', null);">Próxima</a>"#,
        );
    }
}
