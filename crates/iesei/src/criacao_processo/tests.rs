use super::*;
use crate::banco_cassettes::iniciar;

#[test]
fn mudar_sugestao_do_tipo_nao_reescreve_assuntos_dos_processos_criados() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
    let mut tipo = TipoDeProcesso {
        id: "12".to_owned(),
        nome: "Ensaio".to_owned(),
        id_assunto: "021".to_owned(),
        assunto: "Assunto anterior".to_owned(),
    };
    registrar(&banco, &origem, "cenario", &tipo).unwrap();
    let a = criar(&banco, &origem, "cenario", "12", "Processo A", "U1").unwrap();
    let b = criar(&banco, &origem, "cenario", "12", "Processo B", "U1").unwrap();

    tipo.id_assunto = "022".to_owned();
    tipo.assunto = "Assunto novo".to_owned();
    registrar(&banco, &origem, "cenario", &tipo).unwrap();
    let sugestao: (String, String) = banco
        .query_row(
            "SELECT id_assunto, assunto FROM tipo_processo_simulado
             WHERE origem=?1 AND cenario=?2 AND id_tipo=?3",
            params![origem.url_base(), "cenario", "12"],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(sugestao, ("022".to_owned(), "Assunto novo".to_owned()));

    let c = criar(&banco, &origem, "cenario", "12", "Processo C", "U1").unwrap();
    assert_eq!(c.id_tipo, tipo.id);
    assert_eq!(c.tipo, tipo.nome);
    assert_eq!(
        c.assuntos,
        [AssuntoDoProcesso {
            id: "022".to_owned(),
            rotulo: "Assunto novo".to_owned(),
        }]
    );
    let reler = |p: &Criado| {
        ler_criado(&banco, &origem, "cenario", &p.id_procedimento)
            .unwrap()
            .unwrap()
    };
    assert_eq!(reler(&c), c);
    let mut consulta = banco
        .prepare(
            "SELECT id_procedimento, especificacao FROM processo_criado
             WHERE origem=?1 AND cenario=?2 ORDER BY id",
        )
        .unwrap();
    let linhas: Vec<(String, String)> = consulta
        .query_map(params![origem.url_base(), "cenario"], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        linhas,
        [&a, &b, &c].map(|p| (p.id_procedimento.clone(), p.especificacao.clone()))
    );

    let mut associacoes = banco
        .prepare(
            "SELECT c.id_procedimento, a.id_assunto, a.assunto
             FROM processo_criado_assunto a
             JOIN processo_criado c ON c.id=a.id_processo
             ORDER BY c.id, a.posicao",
        )
        .unwrap();
    let persistidas: Vec<(String, String, String)> = associacoes
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        persistidas,
        [
            (
                a.id_procedimento.clone(),
                "021".to_owned(),
                "Assunto anterior".to_owned(),
            ),
            (
                b.id_procedimento.clone(),
                "021".to_owned(),
                "Assunto anterior".to_owned(),
            ),
            (
                c.id_procedimento.clone(),
                "022".to_owned(),
                "Assunto novo".to_owned(),
            ),
        ]
    );
    assert_eq!([reler(&a), reler(&b)], [a, b]);
}

#[test]
fn falha_na_abertura_reverte_cadastro_e_assuntos_na_mesma_transacao() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
    let tipo = TipoDeProcesso {
        id: "12".to_owned(),
        nome: "Ensaio".to_owned(),
        id_assunto: "021".to_owned(),
        assunto: "Assunto".to_owned(),
    };
    registrar(&banco, &origem, "cenario", &tipo).unwrap();
    let anterior = criar(&banco, &origem, "cenario", "12", "Anterior", "U1").unwrap();
    let contar = || {
        [
            "SELECT COUNT(*) FROM processo_criado",
            "SELECT COUNT(*) FROM processo_criado_assunto",
            "SELECT COUNT(*) FROM sim_processo",
            "SELECT COUNT(*) FROM processo_simulado",
            "SELECT COUNT(*) FROM processo_abertura",
        ]
        .map(|sql| banco.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap())
    };
    assert_eq!(contar(), [1; 5]);
    // A abertura é a última escrita de criar(), depois das associações.
    banco
        .execute_batch(
            "CREATE TEMP TRIGGER falha_abertura BEFORE INSERT ON processo_abertura
             BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
        )
        .unwrap();
    assert!(matches!(
        criar(&banco, &origem, "cenario", "12", "Recusado", "U1"),
        Err(ErroCriacaoProcesso::Sqlite(_))
    ));
    assert_eq!(contar(), [1; 5]);
    assert_eq!(
        ler_criado(&banco, &origem, "cenario", &anterior.id_procedimento).unwrap(),
        Some(anterior)
    );
    banco.execute_batch("DROP TRIGGER falha_abertura").unwrap();
    let posterior = criar(&banco, &origem, "cenario", "12", "Posterior", "U1").unwrap();
    assert_eq!(contar(), [2; 5]);
    assert_eq!(
        ler_criado(&banco, &origem, "cenario", &posterior.id_procedimento).unwrap(),
        Some(posterior)
    );
}

#[test]
fn registrar_processo_e_propriedades_num_unico_sqlite() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
    let tipo = TipoDeProcesso {
        id: "12".to_owned(),
        nome: "Ensaio".to_owned(),
        id_assunto: "21".to_owned(),
        assunto: "Assunto de Ensaio".to_owned(),
    };
    registrar(&banco, &origem, "cenario", &tipo).unwrap();
    assert!(
        ler_criado(&banco, &origem, "cenario", "91")
            .unwrap()
            .is_none()
    );
    let novo = criar(&banco, &origem, "cenario", "12", "Nova origem", "U1").unwrap();
    assert_eq!(novo.id_tipo, tipo.id);
    assert_eq!(novo.tipo, tipo.nome);
    assert_eq!(
        novo.assuntos,
        [AssuntoDoProcesso {
            id: tipo.id_assunto,
            rotulo: tipo.assunto,
        }]
    );
    assert_eq!(
        ler_criado(&banco, &origem, "cenario", &novo.id_procedimento).unwrap(),
        Some(novo.clone())
    );
    let processo = crate::processos::ler(&banco, &origem, "cenario", &novo.id_procedimento)
        .unwrap()
        .unwrap();
    assert_eq!(processo.numero, novo.nup);
    assert_eq!(processo.aberto_em, ["U1"]);
    assert!(matches!(
        criar(&banco, &origem, "cenario", "999", "Invalido", "U1"),
        Err(ErroCriacaoProcesso::DadoInvalido)
    ));
    assert_eq!(
        banco
            .query_row("SELECT COUNT(*) FROM sim_processo", [], |r| r
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
}

#[test]
fn criacao_pula_identidades_vivas_e_excluidas_sem_mudar_outro_cenario() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
    let tipo = TipoDeProcesso {
        id: "12".to_owned(),
        nome: "Ensaio".to_owned(),
        id_assunto: "21".to_owned(),
        assunto: "Assunto".to_owned(),
    };
    registrar(&banco, &origem, "cenario", &tipo).unwrap();
    let anterior = criar(&banco, &origem, "cenario", "12", "Anterior", "U1").unwrap();
    assert_eq!(anterior.id_procedimento, "91");
    banco
        .execute(
            "INSERT INTO sim_processo (origem, cenario, id_procedimento, nup, unidade)
             VALUES (?1, 'cenario', '92', '99999.000001/2026-00', 'U1')",
            [origem.url_base()],
        )
        .unwrap();
    for (cenario, id, nup) in [
        ("cenario", "93", "99999.000002/2026-00"),
        ("cenario", "77", "00000.000004/2026-01"),
        ("vizinho", "95", "00000.000005/2026-01"),
    ] {
        banco
            .execute(
                "INSERT INTO processo_excluido (origem, cenario, id_procedimento, nup, unidade)
                 VALUES (?1, ?2, ?3, ?4, 'U1')",
                params![origem.url_base(), cenario, id, nup],
            )
            .unwrap();
    }
    banco
        .execute_batch(
            "CREATE TEMP TRIGGER falha_abertura BEFORE INSERT ON processo_abertura
             BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
        )
        .unwrap();
    assert!(criar(&banco, &origem, "cenario", "12", "Recusado", "U1").is_err());
    let sequencia: i64 = banco
        .query_row(
            "SELECT seq FROM sqlite_sequence WHERE name='processo_criado'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(sequencia, 1);
    banco.execute_batch("DROP TRIGGER falha_abertura").unwrap();
    let novo = criar(&banco, &origem, "cenario", "12", "Novo", "U1").unwrap();
    assert_eq!(novo.id_procedimento, "95");
    assert_eq!(novo.nup, "00000.000005/2026-01");
    assert_eq!(
        ler_criado(&banco, &origem, "cenario", &novo.id_procedimento).unwrap(),
        Some(novo)
    );
    let contagens = [
        "SELECT COUNT(*) FROM processo_criado",
        "SELECT COUNT(*) FROM processo_criado_assunto",
        "SELECT COUNT(*) FROM sim_processo",
        "SELECT COUNT(*) FROM processo_excluido",
    ]
    .map(|sql| banco.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap());
    assert_eq!(contagens, [2, 2, 3, 3]);
}
