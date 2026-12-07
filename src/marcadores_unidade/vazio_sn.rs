//! Testemunha positiva de lista de inativos vazia (#880).
use super::{ErroCatalogo, TABELA_INATIVOS, TABELA_MISTA};
use crate::tela_html::{Documento, Elemento};

const AVISO: &str = "Nenhum registro encontrado.";

fn aviso_sem_classe(area: Elemento<'_>) -> Option<Elemento<'_>> {
    let mut filhos = area.filhos();
    let aviso = filhos.next()?;
    (area.tem_classe("infraAreaTabela")
        && filhos.next().is_none()
        && aviso.nome() == "label"
        && aviso.total_de_atributos() == 0
        && aviso.filhos().next().is_none()
        && area.texto().trim() == AVISO)
        .then_some(aviso)
}

pub(super) fn reconhecido(dom: &Documento, formulario: Elemento<'_>) -> Result<bool, ErroCatalogo> {
    let mut avisos = dom
        .elementos("label")
        .filter(|e| e.tem_classe("infraLabelTabelaNenhumRegistro"));
    let com_classe = avisos.next();
    let mut areas = dom.com_id("divInfraAreaTabela");
    let Some(area) = areas.next() else {
        return if com_classe.is_some() {
            Err(ErroCatalogo::TabelaAusenteOuAmbigua)
        } else {
            Ok(false)
        };
    };
    let Some(aviso) = com_classe.or_else(|| aviso_sem_classe(area)) else {
        return Ok(false);
    };
    if avisos.next().is_some()
        || areas.next().is_some()
        || area.nome() != "div"
        || !formulario.com_id("divInfraAreaTabela").any(|e| e == area)
        || !area.elementos("label").any(|e| e == aviso)
        || aviso.texto().trim() != AVISO
        || area.elementos("table").next().is_some()
        || dom
            .elementos("table")
            .any(|e| matches!(e.atributo("summary"), Some(TABELA_MISTA | TABELA_INATIVOS)))
    {
        return Err(ErroCatalogo::TabelaAusenteOuAmbigua);
    }
    Ok(true)
}
