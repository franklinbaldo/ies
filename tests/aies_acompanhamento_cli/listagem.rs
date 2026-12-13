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
fn cli_reutiliza_oferta_apos_intercalar_listas_e_preserva_paginacao() {
    let pasta = Pasta::nova();
    let (a1, eventos_a1, _, _) = executar_comando_na_pasta(
        &pasta,
        LISTAR,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        a1.status.success(),
        "{}",
        String::from_utf8_lossy(&a1.stderr)
    );
    assert_eq!(
        eventos_a1,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 1",
            "POST acompanhamento_listar 0",
        ]
    );

    let (b, eventos_b, _, _) = executar_comando_na_pasta(
        &pasta,
        LISTAR,
        EstadoInicial::VazioObservado,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    assert_eq!(eventos_b, ["GET acompanhamento_listar"]);
    let b: serde_json::Value = serde_json::from_slice(&b.stdout).unwrap();
    assert_eq!(b["total_declarado"], 0);
    assert_eq!(b["itens"], serde_json::json!([]));

    let (a2, eventos_a2, _, _) = executar_comando_na_pasta(
        &pasta,
        LISTAR,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        a2.status.success(),
        "{}",
        String::from_utf8_lossy(&a2.stderr)
    );
    assert_eq!(
        eventos_a2,
        [
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 1",
            "POST acompanhamento_listar 0",
        ]
    );
    let a1: serde_json::Value = serde_json::from_slice(&a1.stdout).unwrap();
    let a2: serde_json::Value = serde_json::from_slice(&a2.stdout).unwrap();
    assert_eq!(a2, a1);
}

#[test]
fn cli_recusa_oferta_de_acompanhamentos_e_reabre_o_controle() {
    let pasta = Pasta::nova();
    let (primeira, _, _, _) = executar_comando_na_pasta(
        &pasta,
        LISTAR,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(primeira.status.success());

    let (segunda, eventos, _, _) = executar_comando_na_pasta(
        &pasta,
        LISTAR,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::NaoEncontrado,
        false,
    );
    assert!(
        segunda.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&segunda.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET acompanhamento_listar",
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 1",
            "POST acompanhamento_listar 0",
        ]
    );
    let valor: serde_json::Value = serde_json::from_slice(&segunda.stdout).unwrap();
    assert_eq!(valor["total_declarado"], 51);
    assert_eq!(
        valor["faixa_observada"],
        serde_json::json!({"inicio": 1, "fim": 51})
    );
    assert_eq!(valor["itens"].as_array().unwrap().len(), 51);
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

const LISTAR_PAGINA_2: Comando = Comando {
    args: &["unidade", "listar-acompanhamentos", "--pagina", "2"],
    post: "POST acompanhamento_listar",
};

const LISTAR_GRUPO_G: Comando = Comando {
    args: &["unidade", "listar-acompanhamentos", "--grupo", "G"],
    post: "POST acompanhamento_listar",
};

#[test]
fn cli_le_pagina_especifica_com_pagina_2() {
    let (saida, eventos, _, _) = executar_comando(
        LISTAR_PAGINA_2,
        EstadoInicial::DuasPaginas,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 1",
        ]
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["total_declarado"], 51);
    assert_eq!(valor["pagina_atual"], 2);
    assert_eq!(
        valor["faixa_observada"],
        serde_json::json!({"inicio": 51, "fim": 51})
    );
    assert_eq!(valor["itens"].as_array().unwrap().len(), 1);
    assert_eq!(valor["itens"][0]["id"], "51");
}

#[test]
fn cli_filtra_acompanhamentos_por_grupo() {
    let (saida, eventos, _, _) = executar_comando(
        LISTAR_GRUPO_G,
        EstadoInicial::GrupoG,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 0 grupo=19",
        ]
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["grupo"], "G");
    assert_eq!(valor["total_declarado"], 1);
    assert_eq!(valor["itens"].as_array().unwrap().len(), 1);
    assert_eq!(valor["itens"][0]["id"], "831");
    assert_eq!(valor["itens"][0]["grupo"], "G");
}

const LISTAR_GRUPO_H: Comando = Comando {
    args: &["unidade", "listar-acompanhamentos", "--grupo", "H"],
    post: "POST acompanhamento_listar",
};

#[test]
fn cli_filtra_grupo_vazio_aceita_rotulo_nenhum_registro() {
    let (saida, eventos, _, _) = executar_comando(
        LISTAR_GRUPO_H,
        EstadoInicial::SomenteG,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "POST acompanhamento_listar 0 grupo=20",
        ]
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["grupo"], "H");
    assert_eq!(valor["total_declarado"], 0);
    assert_eq!(valor["itens"], serde_json::json!([]));
}
