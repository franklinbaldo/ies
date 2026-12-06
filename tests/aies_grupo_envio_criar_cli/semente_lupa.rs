use iesei::grupos_envio::Escopo;
use iesei::lupa_unidades::{Unidade, semear};
use rusqlite::Connection;

// Dados sintéticos independentes da oferta do autocomplete de grupos.
pub(super) fn semear_lupa(banco: &Connection, escopo: Escopo<'_>) {
    let unidades = [
        Unidade {
            id: "007".into(),
            sigla: "SÃO/CDE".into(),
            descricao: "Coordenação & Ensino".into(),
            orgao: "Órgão teste".into(),
        },
        Unidade {
            id: "7".into(),
            sigla: "OUTRA".into(),
            descricao: "Outra unidade".into(),
            orgao: "Órgão teste".into(),
        },
    ];
    semear(banco, escopo, &unidades).unwrap();
}
