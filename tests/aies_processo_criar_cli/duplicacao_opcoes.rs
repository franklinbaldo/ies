//! E2E da duplicação com `--interessado` e `--com-relacionados`.
use super::duplicacao::{ID_ORIGEM, NUMERO_B, NUP, preparar as preparar_duplicacao};
use super::{CENARIO, ORIGEM, OrigemNaBancada, TIPO, executar_em_bancada_com_jornada};
use iesei::{
    criacao_processo::{self, TipoDeProcesso},
    instalacao::Instalacao,
    processos::{self, ProcessoSimulado},
    relacionamentos,
};
use rusqlite::Connection;
use serde_json::Value;

const ID_VIZINHO: &str = "11";
const NUP_VIZINHO: &str = "00001.000002/2026-01";

fn preparar_com_relacao_e_tipo() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = preparar_duplicacao();
    criacao_processo::registrar(
        &banco,
        &instalacao,
        CENARIO,
        &TipoDeProcesso {
            id: "12".into(),
            nome: TIPO.into(),
            id_assunto: "100".into(),
            assunto: "00.01.02 - Ensaio".into(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: ID_VIZINHO.into(),
            numero: NUP_VIZINHO.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    relacionamentos::observar(&banco, &instalacao, CENARIO, ID_ORIGEM).unwrap();
    relacionamentos::observar(&banco, &instalacao, CENARIO, ID_VIZINHO).unwrap();
    relacionamentos::registrar(&banco, &instalacao, CENARIO, ID_ORIGEM, ID_VIZINHO).unwrap();
    (banco, instalacao)
}

fn total_processos(banco: &Connection, instalacao: &Instalacao) -> i64 {
    let mut stmt = banco
        .prepare("SELECT COUNT(*) FROM sim_processo WHERE origem=?1 AND cenario=?2")
        .unwrap();
    stmt.query_row(rusqlite::params![instalacao.url_base(), CENARIO], |r| {
        r.get(0)
    })
    .unwrap()
}

fn observar_duplicacao(banco: &Connection, instalacao: &Instalacao) -> (i64, Option<Vec<String>>) {
    let total = total_processos(banco, instalacao);
    let ultimo_id: Option<String> = banco
        .query_row(
            "SELECT id_procedimento FROM sim_processo
             WHERE origem=?1 AND cenario=?2 AND id_procedimento NOT IN (?3, ?4)
             ORDER BY CAST(id_procedimento AS INTEGER) DESC LIMIT 1",
            rusqlite::params![instalacao.url_base(), CENARIO, ID_ORIGEM, ID_VIZINHO],
            |r| r.get(0),
        )
        .ok();
    let vizinhos = ultimo_id.and_then(|novo_id| {
        relacionamentos::listar(banco, instalacao, CENARIO, &novo_id)
            .unwrap()
            .map(|lista| lista.into_iter().map(|r| r.id).collect())
    });
    (total, vizinhos)
}

#[test]
fn previa_e_confirmacao_com_interessado_e_relacionados_e_releitura_independente() {
    let base_cmd = [
        "--json",
        "processo",
        "duplicar",
        NUP,
        "--documento",
        NUMERO_B,
        "--interessado",
        "Entidade distinta",
        "--com-relacionados",
    ];
    let (previa, _, (trilha_previa, _), antes_previa, depois_previa) =
        executar_em_bancada_com_jornada(
            &base_cmd,
            false,
            preparar_com_relacao_e_tipo,
            observar_duplicacao,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM,
                corpo_post: None,
            },
            |_, _, _, _| None,
        );
    assert!(
        previa.status.success(),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    assert_eq!(antes_previa, depois_previa);
    let json_previa: Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(json_previa["confirmado"], false);
    assert_eq!(
        json_previa["interessado"],
        serde_json::json!({"id": "020", "nome": "Entidade distinta"})
    );
    assert_eq!(json_previa["com_relacionados"], true);
    assert_eq!(json_previa["requisicoes"], trilha_previa.len());
    assert!(
        trilha_previa
            .iter()
            .any(|p| p == "POST contato_auto_completar_contexto_RI1225 200")
    );
    assert!(
        trilha_previa
            .iter()
            .all(|p| !p.starts_with("POST procedimento_duplicar"))
    );

    let confirmacao_cmd = [
        "--json",
        "processo",
        "duplicar",
        NUP,
        "--documento",
        NUMERO_B,
        "--interessado",
        "Entidade distinta",
        "--com-relacionados",
        "--confirmar",
    ];
    let mut leitura_props: Option<Vec<u8>> = None;
    let mut leitura_rel: Option<Vec<u8>> = None;
    let (saida, _, (trilha_escrita, _), antes, depois) = executar_em_bancada_com_jornada(
        &confirmacao_cmd,
        false,
        preparar_com_relacao_e_tipo,
        observar_duplicacao,
        |_, _| {},
        OrigemNaBancada {
            url: ORIGEM,
            corpo_post: None,
        },
        |executar_cli, saida, _, _| {
            let recibo: Value = serde_json::from_slice(&saida.stdout).unwrap();
            let novo_nup = recibo["novo_nup"].as_str().unwrap();
            let props = executar_cli(&[
                "--json",
                "processo",
                novo_nup,
                "--sem-andamentos",
                "--sem-marcadores",
            ]);
            assert!(
                props.status.success(),
                "{}",
                String::from_utf8_lossy(&props.stderr)
            );
            leitura_props = Some(props.stdout);
            let rel = executar_cli(&[
                "--json",
                "processo",
                "relacionar",
                novo_nup,
                "--com",
                NUP_VIZINHO,
            ]);
            assert!(
                rel.status.success(),
                "{}",
                String::from_utf8_lossy(&rel.stderr)
            );
            leitura_rel = Some(rel.stdout);
            None
        },
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let recibo: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(recibo["confirmado"], true);
    assert_eq!(
        recibo["interessado"],
        serde_json::json!({"id": "020", "nome": "Entidade distinta"})
    );
    assert_eq!(recibo["com_relacionados"], true);
    assert_eq!(trilha_escrita.len(), 8, "trilha={trilha_escrita:?}");
    assert_eq!(recibo["requisicoes"], 8);
    assert_eq!(
        trilha_escrita
            .iter()
            .filter(|p| p.starts_with("POST procedimento_duplicar"))
            .count(),
        1
    );
    assert!(trilha_escrita.contains(&"POST contato_auto_completar_contexto_RI1225 200".to_owned()));
    assert_eq!(antes, (2, None));
    assert_eq!(depois, (3, Some(vec![ID_VIZINHO.to_owned()])));

    let json_props: Value = serde_json::from_slice(&leitura_props.unwrap()).unwrap();
    assert_eq!(
        json_props["propriedades"]["interessados"],
        serde_json::json!(["Entidade distinta"])
    );

    let json_rel: Value = serde_json::from_slice(&leitura_rel.unwrap()).unwrap();
    assert_eq!(json_rel["sem_efeito"], true);
}

#[test]
fn recusa_interessado_inexistente_ou_ambiguo_antes_de_duplicar() {
    for interessado in ["Pessoa inexistente", "Entidade & <A> + %"] {
        let cmd = [
            "--json",
            "processo",
            "duplicar",
            NUP,
            "--documento",
            NUMERO_B,
            "--interessado",
            interessado,
            "--confirmar",
        ];
        let (saida, _, (trilha, _), antes, depois) = executar_em_bancada_com_jornada(
            &cmd,
            false,
            preparar_com_relacao_e_tipo,
            observar_duplicacao,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM,
                corpo_post: None,
            },
            |_, _, _, _| None,
        );
        assert_eq!(saida.status.code(), Some(1), "trilha={trilha:?}");
        assert_eq!(antes, depois);
        assert!(trilha.contains(&"POST contato_auto_completar_contexto_RI1225 200".to_owned()));
        assert!(
            trilha
                .iter()
                .all(|p| !p.starts_with("POST procedimento_duplicar"))
        );
    }
}
