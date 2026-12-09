use super::{Falha, realizar};

#[test]
fn primeira_pagina_reusa_filtro_ja_aplicado_na_caixa() {
    let (ativa, pedidos, filtro) = realizar("501", Falha::Nenhuma, "501", None);
    assert!(
        ativa.status.success(),
        "{}",
        String::from_utf8_lossy(&ativa.stderr)
    );
    let trilha: Vec<_> = pedidos
        .iter()
        .map(|pedido| (pedido.evento.as_str(), pedido.modo_m))
        .collect();
    assert_eq!(
        trilha,
        [
            ("GET procedimento_controlar", false),
            ("GET procedimento_controlar", true),
        ]
    );
    assert_eq!(filtro, "501");

    let (fria, pedidos, filtro) = realizar("501", Falha::Nenhuma, "", None);
    assert!(
        fria.status.success(),
        "{}",
        String::from_utf8_lossy(&fria.stderr)
    );
    assert_eq!(pedidos.len(), 5);
    assert!(filtro.is_empty());
    let json = |saida: &std::process::Output| {
        serde_json::from_slice::<serde_json::Value>(&saida.stdout).unwrap()
    };
    assert_eq!(json(&ativa), json(&fria));
}
