use super::*;

const LISTAR: Comando = Comando {
    args: &["unidade", "listar-acompanhamentos"],
    post: "",
};

#[test]
fn cli_le_duas_paginas_de_acompanhamentos_e_restaura_a_primeira() {
    let (saida, eventos, banco, _) = executar_comando(
        LISTAR,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 1",
            "POST acompanhamento_listar 0",
        ]
    );
    let lido: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(lido["unidade"], "TESTE");
    assert_eq!(lido["total_declarado"], 51);
    assert_eq!(
        lido["faixa_observada"],
        serde_json::json!({ "inicio": 1, "fim": 51 })
    );
    let itens = lido["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 51);
    let observados = banco.unwrap().itens;
    for (lido, original) in itens.iter().zip(observados) {
        assert_eq!(lido["processo"], NUP);
        assert_eq!(lido["id"], original.id);
        assert_eq!(lido["grupo"], original.grupo);
        assert_eq!(lido["observacao"], original.observacao);
    }
}

#[test]
fn cli_distingue_zero_observado_de_lista_sem_fotografia() {
    for (estado, observado) in [
        (EstadoInicial::VazioObservado, true),
        (EstadoInicial::NaoObservado, false),
    ] {
        let (saida, eventos, banco, _) =
            executar_comando(LISTAR, estado, false, RespostaDeReleitura::Normal, false);
        assert_eq!(
            eventos,
            ["GET procedimento_controlar", "GET acompanhamento_listar"]
        );
        assert_eq!(
            saida.status.success(),
            observado,
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(banco.is_some(), observado);
        if observado {
            let lido: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(
                lido,
                serde_json::json!({"unidade": "TESTE", "itens": [], "total_declarado": 0})
            );
        } else {
            assert!(saida.stdout.is_empty());
        }
    }
}
