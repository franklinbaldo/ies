//! Testemunha positiva de lista de inativos vazia (#880).
use super::{ErroCatalogo, TABELA_INATIVOS, TABELA_MISTA};
use crate::tela_html::Documento;

pub(super) fn reconhecido(dom: &Documento) -> Result<bool, ErroCatalogo> {
    let mut avisos = dom
        .elementos("label")
        .filter(|e| e.tem_classe("infraLabelTabelaNenhumRegistro"));
    let Some(aviso) = avisos.next() else {
        return Ok(false);
    };
    let mut areas = dom.com_id("divInfraAreaTabela");
    let area = areas.next().ok_or(ErroCatalogo::TabelaAusenteOuAmbigua)?;
    if avisos.next().is_some()
        || areas.next().is_some()
        || area.nome() != "div"
        || !area.elementos("label").any(|e| e == aviso)
        || aviso.texto().trim() != "Nenhum registro encontrado."
        || area.elementos("table").next().is_some()
        || dom
            .elementos("table")
            .any(|e| matches!(e.atributo("summary"), Some(TABELA_MISTA | TABELA_INATIVOS)))
    {
        return Err(ErroCatalogo::TabelaAusenteOuAmbigua);
    }
    Ok(true)
}
