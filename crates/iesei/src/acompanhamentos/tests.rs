use super::*;
use crate::processos::{self, ProcessoSimulado};
use std::sync::{Arc, Barrier};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn preparar() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.exemplo/sei").unwrap();
    processos::guardar(
        &mut banco,
        &origem,
        "identidade",
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "UNIDADE".into(),
            aberto_em: vec!["UNIDADE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    (banco, origem)
}

fn foto_inicial() -> Observacao {
    Observacao {
        itens: vec![Acompanhamento {
            id: "41".into(),
            grupo: "Grupo".into(),
            observacao: "antigo".into(),
        }],
    }
}

#[test]
fn identidade_excluida_nao_e_reutilizada() {
    let (mut banco, origem) = preparar();
    registrar(
        &mut banco,
        &origem,
        "identidade",
        "10",
        "UNIDADE",
        &foto_inicial(),
    )
    .unwrap();
    assert!(retirar(&banco, &origem, "identidade", "10", "UNIDADE", "41").unwrap());
    assert_eq!(
        incluir(
            &banco,
            &origem,
            "identidade",
            "10",
            "UNIDADE",
            "Grupo",
            "novo"
        )
        .unwrap(),
        "42"
    );
    assert_eq!(
        ler(&banco, &origem, "identidade", "10", "UNIDADE")
            .unwrap()
            .unwrap()
            .itens[0]
            .id,
        "42"
    );
}

#[test]
fn inclusoes_concorrentes_alocam_ids_distintos() {
    let instante = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let caminho = std::env::temp_dir().join(format!(
        "ies-acompanhamento-{}-{instante}.sqlite3",
        std::process::id()
    ));
    let mut banco = Connection::open(&caminho).unwrap();
    banco.busy_timeout(Duration::from_secs(5)).unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.exemplo/sei").unwrap();
    processos::guardar(
        &mut banco,
        &origem,
        "concorrencia",
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "UNIDADE".into(),
            aberto_em: vec!["UNIDADE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    registrar(
        &mut banco,
        &origem,
        "concorrencia",
        "10",
        "UNIDADE",
        &foto_inicial(),
    )
    .unwrap();
    drop(banco);

    let barreira = Arc::new(Barrier::new(3));
    let trabalhadores: Vec<_> = (0..2)
        .map(|_| {
            let caminho = caminho.clone();
            let barreira = Arc::clone(&barreira);
            std::thread::spawn(move || {
                let banco = Connection::open(caminho).unwrap();
                banco.busy_timeout(Duration::from_secs(5)).unwrap();
                let origem = Instalacao::interpretar("https://sei.exemplo/sei").unwrap();
                barreira.wait();
                incluir(
                    &banco,
                    &origem,
                    "concorrencia",
                    "10",
                    "UNIDADE",
                    "Grupo",
                    "novo",
                )
                .unwrap()
            })
        })
        .collect();
    barreira.wait();
    let mut ids: Vec<_> = trabalhadores
        .into_iter()
        .map(|trabalhador| trabalhador.join().unwrap())
        .collect();
    ids.sort();
    assert_eq!(ids, vec!["42".to_owned(), "43".to_owned()]);

    let banco = Connection::open(&caminho).unwrap();
    let lidos = ler(&banco, &origem, "concorrencia", "10", "UNIDADE")
        .unwrap()
        .unwrap();
    assert_eq!(lidos.itens.len(), 3);
    drop(banco);
    std::fs::remove_file(caminho).unwrap();
}

#[test]
fn migracao_semeia_sequencia_a_partir_dos_ids_existentes() {
    let banco = Connection::open_in_memory().unwrap();
    banco
        .execute_batch(
            "CREATE TABLE processo_acompanhamento_linha (
               origem TEXT NOT NULL, cenario TEXT NOT NULL,
               id_acompanhamento TEXT NOT NULL
             ) STRICT;
             INSERT INTO processo_acompanhamento_linha VALUES
               ('https://sei.exemplo/sei', 'legado', '8'),
               ('https://sei.exemplo/sei', 'legado', '12');",
        )
        .unwrap();
    banco
        .execute_batch(include_str!(
            "../../migrations/0092_sequencia_acompanhamentos.sql"
        ))
        .unwrap();
    let ultimo: i64 = banco
        .query_row(
            "SELECT ultimo_id FROM processo_acompanhamento_sequencia
             WHERE origem='https://sei.exemplo/sei' AND cenario='legado'",
            [],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(ultimo, 12);
}
