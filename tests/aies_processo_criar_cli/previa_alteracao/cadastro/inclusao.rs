//! Contraprova E2E da inclusão: hipótese sintética, não replay do POST original.
use super::*;

const AJAX: &str = "POST contato_auto_completar_contexto_RI1225 200";

fn banco_com_lacunas() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_cadastro();
    banco
        .execute(
            "DELETE FROM processo_criado_interessado
             WHERE id_interessado='021' AND id_processo IN (
                 SELECT id FROM processo_criado WHERE id_procedimento='91'
             )",
            [],
        )
        .unwrap();
    (banco, instalacao)
}

#[test]
fn incluir_interessado_previa_e_id_presente_nao_gravam() {
    for (nome, id, confirmar) in [
        ("Entidade sentinela", "022", false),
        (DISTINTA, "020", true),
    ] {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            NUP,
            "--incluir-interessado",
            nome,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, antes, depois) =
            executar_em_bancada(&args, false, false, banco_com_cadastro, fotografar);
        assert_eq!(antes, depois);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(pedidos.iter().any(|p| p == AJAX));
        assert!(
            pedidos
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar "))
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["interessado_id"], id);
        assert_eq!(json["alteracao_necessaria"], !confirmar);
        assert_eq!(json["alterado"], false);
        assert_eq!(json["confirmado"], confirmar);
    }
}

#[test]
fn incluir_interessado_acrescenta_apos_lacunas_sem_regravar_vizinhos() {
    let (saida, leitura, (pedidos, pedidos_releitura), mut antes, depois) =
        executar_em_bancada_com_fases(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--incluir-interessado",
                "Entidade sentinela",
                "--confirmar",
            ],
            true,
            false,
            banco_com_lacunas,
            fotografar,
            |_, _| {},
        );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let consulta = pedidos.iter().position(|p| p == AJAX).unwrap();
    let post = pedidos
        .iter()
        .position(|p| p == "POST procedimento_alterar 302")
        .unwrap();
    assert!(consulta < post);
    assert_eq!(
        pedidos
            .iter()
            .chain(&pedidos_releitura)
            .filter(|p| p.starts_with("POST procedimento_alterar "))
            .count(),
        1
    );
    assert!(
        pedidos[post + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["interessado_id"], "022");
    assert_eq!(json["alteracao_necessaria"], true);
    assert_eq!(json["alterado"], true);
    assert_eq!(json["confirmado"], true);
    let leitura = leitura.expect("releitura independente");
    assert_eq!(leitura.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    assert_eq!(
        json["propriedades"]["interessados"],
        serde_json::json!([NOME, DISTINTA, "Entidade sentinela"])
    );
    assert_eq!(json["propriedades"]["observacoes"], OBS_LIDA);
    assert_eq!(json["propriedades"]["especificacao"], ANTERIOR);
    antes.interessados.insert(
        2,
        ("91".into(), 4, "022".into(), "Entidade sentinela".into()),
    );
    antes.total_changes += 1;
    assert_eq!(antes, depois);
}

#[test]
fn incluir_interessado_nao_oferecido_ou_ambiguo_recusa_antes_da_escrita() {
    for nome in ["Entidade inexistente", NOME] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--incluir-interessado",
                nome,
                "--confirmar",
            ],
            false,
            false,
            banco_com_cadastro,
            fotografar,
        );
        assert_eq!(antes, depois);
        assert_eq!(saida.status.code(), Some(1));
        assert!(pedidos.iter().any(|p| p == AJAX));
        assert!(
            pedidos
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar "))
        );
    }
}
