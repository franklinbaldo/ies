use super::*;

#[test]
fn caixa_por_marcador_restaura_do_formulario_de_pagina_recusada() {
    let (saida, pedidos, filtro) = realizar("501", Falha::PaginaRecusada, "", Some("2"));
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    assert_eq!(filtro, "");
    assert_eq!(pedidos.len(), 6);
    assert_eq!(pedidos[4].evento, "POST procedimento_controlar");
    assert!(pedidos[4].modo_m);
    assert!(pedidos[4].corpo.contains("selRecebidosPaginacaoSuperior=1"));
    assert!(pedidos[4].corpo.contains("selRecebidosPaginacaoInferior=1"));
    assert_eq!(pedidos[5].evento, "GET procedimento_controlar");
    assert!(pedidos[5].modo_m);
    assert!(
        !String::from_utf8_lossy(&saida.stderr).contains("Restauracao do filtro nao confirmada")
    );
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        erro.contains("filtro anterior restaurado e confirmado"),
        "{erro}"
    );
    assert!(erro.contains("TotalDeclaradoAlteradoAposPaginar"), "{erro}");
}

#[test]
fn caixa_por_marcador_restaura_da_primeira_pagina_se_campo_recente_diverge() {
    for anterior in ["", "0501"] {
        let (saida, pedidos, filtro) = realizar(
            "501",
            Falha::PaginaRecusadaCampoDivergente,
            anterior,
            Some("2"),
        );
        assert!(!saida.status.success());
        assert!(saida.stdout.is_empty());
        assert_eq!(filtro, anterior);
        let trilha: Vec<_> = pedidos
            .iter()
            .map(|p| (p.evento.as_str(), p.modo_m))
            .collect();
        assert_eq!(
            trilha,
            [
                ("GET procedimento_controlar", false),
                ("GET procedimento_controlar", true),
                ("POST procedimento_controlar", false),
                ("POST procedimento_controlar", false),
                ("POST procedimento_controlar", anterior.is_empty()),
                ("GET procedimento_controlar", true),
            ]
        );
        let corpo: Vec<_> = pedidos[4]
            .corpo
            .split('&')
            .map(|par| par.split_once('=').unwrap())
            .collect();
        assert!(corpo.contains(&("selRecebidosPaginacaoSuperior", "0")));
        assert!(corpo.contains(&("selRecebidosPaginacaoInferior", "0")));
        assert!(corpo.contains(&("hdnIdMarcador110000001", anterior)));
        assert!(
            !corpo
                .iter()
                .any(|(nome, _)| *nome == "hdnIdMarcador110000002")
        );
        assert!(
            !String::from_utf8_lossy(&saida.stderr)
                .contains("Restauracao do filtro nao confirmada")
        );
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            erro.contains("filtro anterior restaurado e confirmado"),
            "{erro}"
        );
        assert!(erro.contains("TotalDeclaradoAlteradoAposPaginar"), "{erro}");
    }
}
