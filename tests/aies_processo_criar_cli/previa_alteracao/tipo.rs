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
fn confirmar_tipo_recarrega_salva_e_rele_cadastro() {
    for (nome, id) in [(TIPO, "12"), (OUTRO, "013"), ("Outro tipo distinto", "13")] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--tipo",
                nome,
                "--confirmar",
            ],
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
        assert_eq!(json["tipo_anterior"], format!("12#{TIPO}"));
        assert_eq!(json["tipo_pedido"], format!("{id}#{nome}"));
        assert_eq!(json["confirmado"], true);
        assert_eq!(json["alterado"], id != "12");
        let posts: Vec<_> = pedidos
            .iter()
            .filter(|p| p.starts_with("POST "))
            .map(String::as_str)
            .collect();
        if id == "12" {
            assert!(posts.is_empty());
        } else {
            assert_eq!(
                posts,
                ["POST procedimento_alterar 200", "POST procedimento_alterar 302"]
            );
            assert_eq!(
                pedidos.last().map(String::as_str),
                Some("GET procedimento_alterar 200")
            );
        }
        let mut esperado = antes;
        esperado.id_tipo = id.to_owned();
        esperado.tipo = nome.to_owned();
        assert_eq!(depois, esperado);
    }
}
