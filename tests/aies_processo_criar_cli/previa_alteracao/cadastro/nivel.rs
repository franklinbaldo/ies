//! Prévia de acesso, sem alteração do banco descartável.
use super::*;

#[test]
fn nivel_publico_ja_igual_nao_grava() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &["--json", "processo", "alterar", NUP, "--nivel", "publico"],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(0), "{pedidos:?}");
    assert_eq!(antes, depois);
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["nivel_anterior"], "publico");
    assert_eq!(json["nivel_pedido"], "publico");
    assert_eq!(json["alteracao_necessaria"], false);
}

#[test]
fn nivel_restrito_previa_exige_id_e_nome_exatos_sem_post_cadastral() {
    for (escolha, status) in [("031#Base A", 0), ("31#Base A", 1), ("999#Base A", 1)] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--nivel",
                "restrito",
                "--hipotese-legal",
                escolha,
            ],
            false,
            false,
            banco_com_cadastro,
            fotografar,
        );
        assert_eq!(saida.status.code(), Some(status), "{pedidos:?}");
        assert_eq!(antes, depois);
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.as_str() == "POST hipotese_legal_select_nome_base_legal 200")
                .count(),
            1
        );
        assert!(
            pedidos
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar "))
        );
        if status == 0 {
            let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["nivel_pedido"], "restrito#031#Base A");
            assert_eq!(json["alteracao_necessaria"], true);
            assert_eq!(json["confirmado"], false);
        }
    }
}

#[test]
fn nivel_confirmacao_ainda_nao_implementada_nao_grava() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--nivel",
            "restrito",
            "--hipotese-legal",
            "031#Base A",
            "--confirmar",
        ],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(antes, depois);
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
}
