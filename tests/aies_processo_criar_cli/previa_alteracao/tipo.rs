//! Prévia do tipo cadastral: CLI real, anti-IES e SQLite sintético.
use super::*;

const OUTRO: &str = "Outro tipo";

fn banco_com_tipos() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_processo();
    for (id, nome) in [
        ("013", OUTRO),
        ("13", "Outro tipo distinto"),
        ("14", "Ambíguo"),
        ("15", "Ambíguo"),
    ] {
        criacao_processo::registrar(
            &banco,
            &instalacao,
            CENARIO,
            &TipoDeProcesso {
                id: id.into(),
                nome: nome.into(),
                id_assunto: "22".into(),
                assunto: "000.02 - Outro assunto".into(),
            },
        )
        .unwrap();
    }
    (banco, instalacao)
}

#[test]
fn previa_tipo_exato_preserva_cadastro_sem_post() {
    for (nome, id, necessario) in [
        (TIPO, "12", false),
        (OUTRO, "013", true),
        ("Outro tipo distinto", "13", true),
    ] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &["--json", "processo", "alterar", NUP, "--tipo", nome],
            false,
            false,
            banco_com_tipos,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["numero"], NUP);
        assert_eq!(json["id_procedimento"], "91");
        assert_eq!(json["tipo_anterior"], format!("12#{TIPO}"));
        assert_eq!(json["tipo_pedido"], format!("{id}#{nome}"));
        assert_eq!(json["alteracao_necessaria"], necessario);
        assert_eq!(json["alterado"], false);
        assert_eq!(json["confirmado"], false);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn previa_tipo_ausente_ou_ambiguo_recusa_sem_post() {
    for nome in ["Ausente", "Ambíguo", "outro tipo"] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &["--json", "processo", "alterar", NUP, "--tipo", nome],
            false,
            false,
            banco_com_tipos,
            observar,
        );
        assert_eq!(saida.status.code(), Some(1));
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn confirmar_tipo_ainda_recusa_antes_da_rede() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--tipo",
            OUTRO,
            "--confirmar",
        ],
        false,
        false,
        banco_com_tipos,
        observar,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(pedidos.is_empty());
    assert_eq!(antes, depois);
}
