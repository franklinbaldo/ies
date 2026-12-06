//! #877: inclusão de assunto, hipótese sintética separada da captura original.
use super::*;

const AJAX_ASSUNTO: &str = "POST assunto_auto_completar_RI1223 200";
const CODIGO_NOVO: &str = "000.02";
const ROTULO_NOVO: &str = "000.02 - Sugestão posterior";

fn banco_com_lacuna_de_assunto() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_cadastro();
    banco
        .execute(
            "UPDATE processo_criado_assunto SET posicao=3
             WHERE id_processo IN (
                 SELECT id FROM processo_criado WHERE id_procedimento='91'
             )",
            [],
        )
        .unwrap();
    (banco, instalacao)
}

#[test]
fn incluir_assunto_previa_e_codigo_ja_presente_nao_gravam() {
    for (nup, confirmar) in [(NUP, false), (SENTINELA, true)] {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            nup,
            "--incluir-assunto",
            CODIGO_NOVO,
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
        if !confirmar {
            assert!(pedidos.iter().any(|p| p == AJAX_ASSUNTO));
        }
        assert!(
            pedidos
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar "))
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["numero"], nup);
        assert_eq!(json["alteracao_necessaria"], !confirmar);
        assert_eq!(json["alterado"], false);
        assert_eq!(json["confirmado"], confirmar);
    }
}

#[test]
fn incluir_assunto_acrescenta_sem_regravar_cadastro_ou_outro_processo() {
    let (saida, leitura, (pedidos, pedidos_releitura), mut antes, depois) =
        executar_em_bancada_com_fases(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--incluir-assunto",
                CODIGO_NOVO,
                "--confirmar",
            ],
            true,
            false,
            banco_com_lacuna_de_assunto,
            fotografar,
            |_, _| {},
        );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let consulta = pedidos.iter().position(|p| p == AJAX_ASSUNTO).unwrap();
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
    assert_eq!(json["alteracao_necessaria"], true);
    assert_eq!(json["alterado"], true);
    assert_eq!(json["confirmado"], true);
    let leitura = leitura.expect("releitura independente");
    assert_eq!(leitura.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    assert_eq!(
        json["propriedades"]["assuntos"],
        serde_json::json!([
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"},
            {"codigo": CODIGO_NOVO, "descricao": "Sugestão posterior"}
        ])
    );
    assert_eq!(json["propriedades"]["observacoes"], OBS_LIDA);
    assert_eq!(json["propriedades"]["especificacao"], ANTERIOR);
    antes
        .anterior
        .associacoes
        .insert(1, ("91".into(), 4, "022".into(), ROTULO_NOVO.into()));
    antes.anterior.contagens_globais[3] += 1;
    antes.total_changes += 1;
    assert_eq!(antes, depois);
}

#[test]
fn incluir_assunto_ausente_recusa_antes_do_post_cadastral() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--incluir-assunto",
            "999.999",
            "--confirmar",
        ],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(antes, depois);
    assert_eq!(saida.status.code(), Some(1));
    assert!(pedidos.iter().any(|p| p == AJAX_ASSUNTO));
    assert!(
        pedidos
            .iter()
            .all(|p| !p.starts_with("POST procedimento_alterar "))
    );
}
