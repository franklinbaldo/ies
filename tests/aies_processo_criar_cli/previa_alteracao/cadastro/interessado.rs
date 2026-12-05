//! Hipótese sintética de retirada por ID lexical; POST original não comprovado.
use super::*;

#[test]
fn retirar_interessado_previa_e_ausente_nao_gravam() {
    for (id, confirmar) in [("021", false), ("999", true)] {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            NUP,
            "--retirar-interessado",
            id,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, antes, depois) =
            executar_em_bancada(&args, false, false, banco_com_cadastro, fotografar);
        assert_eq!(saida.status.code(), Some(0));
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["interessado_id"], id);
        assert_eq!(json["alteracao_necessaria"], !confirmar);
        assert_eq!(json["confirmado"], confirmar);
        assert_eq!(json["alterado"], false);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn retirar_interessado_preserva_homonimo_e_outro_processo() {
    let (saida, leitura, (pedidos, pedidos_releitura), mut antes, depois) =
        executar_em_bancada_com_fases(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--retirar-interessado",
                "021",
                "--confirmar",
            ],
            true,
            false,
            banco_com_cadastro,
            fotografar,
            |_, _| {},
        );
    assert_eq!(saida.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["numero"], NUP);
    assert_eq!(json["interessado_anterior"], "021");
    assert_eq!(json["interessado_id"], "021");
    assert_eq!(json["confirmado"], true);
    assert_eq!(json["alterado"], true);
    let post = pedidos
        .iter()
        .position(|p| p == "POST procedimento_alterar 302")
        .unwrap();
    assert_eq!(
        pedidos
            .iter()
            .chain(&pedidos_releitura)
            .filter(|p| p.starts_with("POST "))
            .count(),
        1
    );
    assert!(
        pedidos[post + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    let leitura = leitura.expect("releitura independente");
    assert_eq!(leitura.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    assert_eq!(
        json["propriedades"]["interessados"],
        serde_json::json!([NOME, DISTINTA])
    );
    assert_eq!(json["propriedades"]["observacoes"], OBS_LIDA);
    assert_eq!(json["propriedades"]["especificacao"], ANTERIOR);
    antes.interessados.retain(|i| i.0 != "91" || i.2 != "021");
    antes.total_changes += 2;
    assert_eq!(antes, depois);
}
