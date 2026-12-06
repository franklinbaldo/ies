use iesei::grupos_envio::Escopo;
use iesei::lupa_unidades::{Forma, Unidade, semear};
use rusqlite::Connection;

// Dados sintéticos independentes da oferta do autocomplete de grupos.
pub(super) fn semear_lupa(banco: &Connection, escopo: Escopo<'_>, forma: Forma) {
    if forma == Forma::Go {
        let unidades: Vec<_> = (1..=51)
            .map(|i| Unidade {
                id: format!("{i:03}"),
                sigla: if i == 51 {
                    "SÃO/CDE".into()
                } else {
                    format!("UNIDADE-{i:03}")
                },
                descricao: format!("Descrição da unidade {i}"),
                orgao: "Órgão teste".into(),
            })
            .collect();
        semear(banco, escopo, forma, &unidades).unwrap();
        return;
    }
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
    semear(banco, escopo, forma, &unidades).unwrap();
}
