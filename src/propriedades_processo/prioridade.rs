//! Leitura e resolução de prioridade legal (`selTipoPrioridade`) em
//! `frmProcedimentoCadastro`.
use super::tela::espacos;
use crate::formulario_web::localizar_formulario;
use crate::tela_html::HtmlServido;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroPrioridade {
    CampoPrioridadeAusente,
    PrioridadeNaoOferecida,
    PrioridadeAmbigua,
    LimpezaPrioridadeNaoOferecida,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrioridadeResolvida {
    pub(crate) id: String,
    pub(crate) nome: String,
}

/// Resolve uma opção habilitada e unívoca em `selTipoPrioridade`.
/// Aceita ID literal (`"1"`), nome literal normalizado ou `"ID#NOME"`.
pub(crate) fn resolver(
    html: &HtmlServido,
    pedida: &str,
) -> Result<PrioridadeResolvida, ErroPrioridade> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro")
        .map_err(|_| ErroPrioridade::CampoPrioridadeAusente)?;
    let selects: Vec<_> = form.com_id("selTipoPrioridade").collect();
    let [select] = selects.as_slice() else {
        return Err(ErroPrioridade::CampoPrioridadeAusente);
    };
    if select.nome() != "select"
        || select.atributo("name") != Some("selTipoPrioridade")
        || select.presente("disabled")
    {
        return Err(ErroPrioridade::CampoPrioridadeAusente);
    }

    let alvo = espacos(pedida);
    if alvo.is_empty() {
        return Err(ErroPrioridade::PrioridadeNaoOferecida);
    }
    let alvo_min = alvo.to_lowercase();

    let mut opcoes_validas = Vec::new();
    for no in select.elementos("option") {
        let Some(id) = no.atributo("value") else {
            continue;
        };
        if id.is_empty() || id == "null" || id.contains('#') {
            continue;
        }
        let nome = espacos(&no.texto());
        if nome.is_empty() {
            continue;
        }
        opcoes_validas.push((id.to_owned(), nome, no.presente("disabled")));
    }

    let mut candidatas = Vec::new();
    for (idx, (id, nome, disabled)) in opcoes_validas.iter().enumerate() {
        if *disabled {
            continue;
        }
        let combinado = format!("{id}#{nome}");
        let corresponde = pedida == combinado || pedida == id || alvo_min == nome.to_lowercase();
        if corresponde {
            candidatas.push((idx, id.as_str(), nome.as_str()));
        }
    }

    match candidatas.as_slice() {
        [] => Err(ErroPrioridade::PrioridadeNaoOferecida),
        [(_, id, nome)] => {
            if opcoes_validas
                .iter()
                .filter(|(outro_id, _, _)| outro_id == id)
                .count()
                != 1
            {
                return Err(ErroPrioridade::PrioridadeAmbigua);
            }
            Ok(PrioridadeResolvida {
                id: (*id).to_owned(),
                nome: (*nome).to_owned(),
            })
        }
        _ => Err(ErroPrioridade::PrioridadeAmbigua),
    }
}

/// Confere que `selTipoPrioridade` está ativo e oferece `<option value="null">`.
pub(crate) fn conferir_limpeza(html: &HtmlServido) -> Result<(), ErroPrioridade> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro")
        .map_err(|_| ErroPrioridade::CampoPrioridadeAusente)?;
    let selects: Vec<_> = form.com_id("selTipoPrioridade").collect();
    let [select] = selects.as_slice() else {
        return Err(ErroPrioridade::CampoPrioridadeAusente);
    };
    if select.nome() != "select"
        || select.atributo("name") != Some("selTipoPrioridade")
        || select.presente("disabled")
    {
        return Err(ErroPrioridade::CampoPrioridadeAusente);
    }
    let tem_null = select
        .elementos("option")
        .any(|no| no.atributo("value") == Some("null") && !no.presente("disabled"));
    if !tem_null {
        return Err(ErroPrioridade::LimpezaPrioridadeNaoOferecida);
    }
    Ok(())
}
