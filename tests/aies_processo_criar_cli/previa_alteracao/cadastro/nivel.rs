//! Alteração de acesso na bancada descartável, sem replay original.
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

fn banco_restrito() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_cadastro();
    banco
        .execute(
            "UPDATE processo_criado SET nivel=1, hipotese_id='031', hipotese_nome='Base A' WHERE id_procedimento='91'",
            [],
        )
        .unwrap();
    (banco, instalacao)
}

type FotoNivel = (Cadastro, criacao_processo::Criado, criacao_processo::Criado);

fn fotografar_nivel(banco: &Connection, instalacao: &Instalacao) -> FotoNivel {
    (
        fotografar(banco, instalacao),
        criacao_processo::ler_criado(banco, instalacao, CENARIO, "91")
            .unwrap()
            .unwrap(),
        criacao_processo::ler_criado(banco, instalacao, CENARIO, "92")
            .unwrap()
            .unwrap(),
    )
}

#[test]
fn nivel_confirmacao_preserva_cadastro_e_releitura() {
    type Preparar = fn() -> (Connection, Instalacao);
    type Caso = (
        &'static str,
        Option<&'static str>,
        &'static str,
        Preparar,
        i64,
        bool,
    );
    let casos: [Caso; 4] = [
        (
            "restrito",
            Some("031#Base A"),
            "publico",
            banco_com_cadastro,
            1,
            true,
        ),
        (
            "restrito",
            Some("31#Base B"),
            "restrito#031#Base A",
            banco_restrito,
            1,
            true,
        ),
        (
            "publico",
            None,
            "restrito#031#Base A",
            banco_restrito,
            0,
            true,
        ),
        (
            "restrito",
            Some("031#Base A"),
            "restrito#031#Base A",
            banco_restrito,
            1,
            false,
        ),
    ];
    for (nivel, hipotese, anterior, preparar, nivel_sql, mudou) in casos {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            NUP,
            "--nivel",
            nivel,
            "--confirmar",
        ];
        if let Some(hipotese) = hipotese {
            args.extend(["--hipotese-legal", hipotese]);
        }
        let (saida, _, pedidos, mut antes, depois) =
            executar_em_bancada(&args, false, false, preparar, fotografar_nivel);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["nivel_anterior"], anterior);
        assert_eq!(json["confirmado"], true);
        assert_eq!(json["alterado"], mudou);
        assert_eq!(json["alteracao_necessaria"], mudou);
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.starts_with("POST procedimento_alterar "))
                .count(),
            if mudou { 1 } else { 0 }
        );
        if mudou {
            assert!(
                pedidos
                    .iter()
                    .filter(|p| p.as_str() == "GET procedimento_alterar 200")
                    .count()
                    >= 2
            );
            antes.0.total_changes += 1;
        }
        antes.1.nivel = nivel_sql;
        antes.1.hipotese_id = hipotese.map(|h| h.split_once('#').unwrap().0.to_owned());
        antes.1.hipotese_nome = hipotese.map(|h| h.split_once('#').unwrap().1.to_owned());
        assert_eq!(antes, depois);
    }
}

#[test]
fn nivel_confirmacao_invalida_nao_grava() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--nivel",
            "restrito",
            "--hipotese-legal",
            "31#Base A",
            "--confirmar",
        ],
        false,
        false,
        banco_com_cadastro,
        fotografar_nivel,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(antes, depois);
    assert!(
        pedidos
            .iter()
            .all(|p| !p.starts_with("POST procedimento_alterar "))
    );
}
