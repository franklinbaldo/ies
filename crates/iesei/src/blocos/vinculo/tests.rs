use super::*;
use crate::{
    banco_cassettes, bloco_disponibilizar_sintetico, blocos,
    observacao::{TabelaObservada, UnidadeExibida},
};

fn banco() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    for cenario in ["g", "a", "b", "vizinho"] {
        let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
        banco_cassettes::guardar(
            &mut db,
            cenario,
            &banco_cassettes::ControleResumido {
                instalacao: origem.clone(),
                unidade: UnidadeExibida::nova(cenario).unwrap(),
                recebidos: vazia.clone(),
                gerados: vazia,
            },
        )
        .unwrap();
        let linhas = if cenario == "g" || cenario == "vizinho" {
            vec![blocos::Linha {
                numero: "007".into(),
                estado: "Gerado".into(),
                descricao: "Mesmo título".into(),
            }]
        } else {
            vec![]
        };
        blocos::guardar(
            &mut db,
            &origem,
            cenario,
            &blocos::Pagina {
                tipo: TIPO,
                total: linhas.len(),
                faixa: (!linhas.is_empty()).then_some((1, linhas.len())),
                linhas,
            },
        )
        .unwrap();
    }
    bloco_detalhe::guardar(
        &mut db,
        &origem,
        "g",
        &bloco_detalhe::Detalhe {
            numero: "007".into(),
            tipo: TIPO,
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![bloco_detalhe::Item {
                processo: "0001".into(),
                documento: Some("42".into()),
                tipo: Some("Ofício".into()),
                anotacoes: "preservar".into(),
            }],
        },
    )
    .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,'g','assinatura','007','1')",
        [ORIGEM],
    )
    .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_geradora_sintetica VALUES(?1,'g','assinatura','007','g')",
        [ORIGEM],
    )
    .unwrap();
    for (pos, id, receptor) in [(0, "007", "a"), (1, "7", "b")] {
        db.execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,'g','assinatura','007',?2,?3,?4)",
            params![ORIGEM, pos, id, receptor],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sim_bloco_vinculo_sintetico(origem,gerador,receptor,tipo,numero,destino)
             VALUES(?1,'g',?2,'assinatura','007',?3)",
            params![ORIGEM, receptor, id],
        )
        .unwrap();
    }
    (db, origem)
}

fn estado(db: &Connection, origem: &Instalacao, cenario: &str) -> Option<String> {
    ler(db, origem, cenario, TIPO)
        .unwrap()
        .unwrap()
        .linhas
        .into_iter()
        .find(|l| l.numero == "007")
        .map(|l| l.estado)
}

#[test]
fn distribui_e_devolve_individualmente_ate_ultimo_destino() {
    let (db, origem) = banco();
    let detalhe = bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    for cenario in ["a", "b"] {
        assert_eq!(estado(&db, &origem, cenario).as_deref(), Some("Recebido"));
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, cenario, TIPO, "007").unwrap(),
            detalhe
        );
    }
    assert!(!devolver_vinculado(&db, &origem, "vizinho", "007").unwrap());
    assert!(!devolver_vinculado(&db, &origem, "a", "7").unwrap());
    assert!(devolver_vinculado(&db, &origem, "a", "007").unwrap());
    assert_eq!(estado(&db, &origem, "a"), None);
    assert_eq!(
        bloco_detalhe::ler(&db, &origem, "a", TIPO, "007").unwrap(),
        None
    );
    assert_eq!(estado(&db, &origem, "b").as_deref(), Some("Recebido"));
    assert_eq!(
        estado(&db, &origem, "g").as_deref(),
        Some("Disponibilizado")
    );
    assert!(!devolver_vinculado(&db, &origem, "a", "007").unwrap());
    assert!(devolver_vinculado(&db, &origem, "b", "007").unwrap());
    assert_eq!(estado(&db, &origem, "b"), None);
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Retornado"));
    assert_eq!(estado(&db, &origem, "vizinho").as_deref(), Some("Gerado"));
    assert_eq!(
        bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap(),
        detalhe
    );
    assert_eq!(
        blocos::acrescentar_assinatura(&db, &origem, "a", "Novo").unwrap(),
        "8"
    );
}

#[test]
fn cancelar_recolhe_receptores_e_permite_redistribuir() {
    let (db, origem) = banco();
    let original = ler(&db, &origem, "g", TIPO).unwrap();
    let detalhe = bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap();
    let vizinho = ler(&db, &origem, "vizinho", TIPO).unwrap();
    assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "a", "007").unwrap());
    assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "7").unwrap());
    assert!(bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
    assert_eq!(ler(&db, &origem, "g", TIPO).unwrap(), original);
    assert_eq!(ler(&db, &origem, "vizinho", TIPO).unwrap(), vizinho);
    assert_eq!(
        bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap(),
        detalhe
    );
    for receptor in ["a", "b"] {
        assert_eq!(estado(&db, &origem, receptor), None);
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, receptor, TIPO, "007").unwrap(),
            None
        );
    }
    assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    for receptor in ["a", "b"] {
        assert_eq!(estado(&db, &origem, receptor).as_deref(), Some("Recebido"));
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, receptor, TIPO, "007").unwrap(),
            detalhe
        );
    }
}

#[test]
fn cancelar_recusa_descricao_receptora_divergente_sem_alterar_estado() {
    for receptor in ["a", "b"] {
        let (db, origem) = banco();
        assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
        let oferta = || {
            let tx = db.unchecked_transaction().unwrap();
            let resultado =
                bloco_disponibilizar_sintetico::geradora_cancelavel(&tx, &origem, "g", "007")
                    .unwrap();
            tx.commit().unwrap();
            resultado
        };
        assert!(oferta());
        assert_eq!(
            db.execute(
                "UPDATE sim_bloco_linha SET descricao='Alterada'
                 WHERE (origem,cenario,tipo,pagina,numero,estado)=(?1,?2,'assinatura',1,'007','Recebido')",
                params![ORIGEM, receptor],
            )
            .unwrap(),
            1
        );
        let foto = || {
            let listas = ["g", "a", "b", "vizinho"].map(|cenario| {
                (
                    ler(&db, &origem, cenario, TIPO).unwrap(),
                    bloco_detalhe::ler(&db, &origem, cenario, TIPO, "007").unwrap(),
                )
            });
            let tx = db.unchecked_transaction().unwrap();
            let vinculos = receptores(&tx, "g", "007").unwrap();
            tx.commit().unwrap();
            let cadastro = crate::bloco_destino_sintetico::ler(&db, &origem, "g", "007").unwrap();
            (listas, vinculos, cadastro)
        };
        let antes = foto();
        assert!(!oferta());
        assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
        assert_eq!(foto(), antes);
    }
}

#[test]
fn cancelar_reverte_primeiro_receptor_se_segundo_falhar() {
    let (db, origem) = banco();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    db.execute_batch(
        "CREATE TRIGGER recusar_b_cancelar BEFORE DELETE ON sim_bloco_item
         WHEN old.cenario='b' BEGIN SELECT RAISE(ABORT,'teste'); END;",
    )
    .unwrap();
    assert!(bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").is_err());
    assert_eq!(
        estado(&db, &origem, "g").as_deref(),
        Some("Disponibilizado")
    );
    for receptor in ["a", "b"] {
        assert_eq!(estado(&db, &origem, receptor).as_deref(), Some("Recebido"));
        assert!(
            bloco_detalhe::ler(&db, &origem, receptor, TIPO, "007")
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn cancelar_apos_devolucao_parcial_permanece_fora_do_recorte() {
    let (db, origem) = banco();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert!(devolver_vinculado(&db, &origem, "a", "007").unwrap());
    assert!(!bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
    assert_eq!(estado(&db, &origem, "a"), None);
    assert_eq!(estado(&db, &origem, "b").as_deref(), Some("Recebido"));
    assert_eq!(
        estado(&db, &origem, "g").as_deref(),
        Some("Disponibilizado")
    );
}

#[test]
fn oferta_de_confirmacao_aparece_e_some_com_vinculo_ativo() {
    let (db, origem) = banco();
    let oferta = |cenario| {
        let tx = db.unchecked_transaction().unwrap();
        let resultado = devolucao_oferecida(&tx, &origem, cenario, "007").unwrap();
        tx.commit().unwrap();
        resultado
    };
    assert!(!oferta("a"));
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert!(oferta("a"));
    assert!(oferta("b"));
    assert!(!oferta("vizinho"));
    assert!(devolver_vinculado(&db, &origem, "a", "007").unwrap());
    assert!(!oferta("a"));
    assert!(oferta("b"));
}

#[test]
fn cobertura_parcial_nao_disponibiliza() {
    let (db, origem) = banco();
    db.execute(
        "DELETE FROM sim_bloco_vinculo_sintetico WHERE receptor='b'",
        [],
    )
    .unwrap();
    assert!(!bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
    assert_eq!(estado(&db, &origem, "a"), None);
}

#[test]
fn falha_no_segundo_receptor_reverte_primeiro_e_geradora() {
    let (db, origem) = banco();
    db.execute_batch(
        "CREATE TRIGGER recusar_b BEFORE INSERT ON sim_bloco_item WHEN new.cenario='b'
         BEGIN SELECT RAISE(ABORT,'teste'); END;",
    )
    .unwrap();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").is_err());
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
    assert_eq!(estado(&db, &origem, "a"), None);
    assert_eq!(
        bloco_detalhe::ler(&db, &origem, "a", TIPO, "007").unwrap(),
        None
    );
}

#[test]
fn falha_de_retorno_reverte_lista_detalhe_e_reserva() {
    let (db, origem) = banco();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    db.execute_batch(
        "CREATE TRIGGER recusar_retorno BEFORE UPDATE ON sim_bloco_vinculo_sintetico
         BEGIN SELECT RAISE(ABORT,'teste'); END;",
    )
    .unwrap();
    assert!(devolver_vinculado(&db, &origem, "a", "007").is_err());
    assert_eq!(estado(&db, &origem, "a").as_deref(), Some("Recebido"));
    assert!(
        bloco_detalhe::ler(&db, &origem, "a", TIPO, "007")
            .unwrap()
            .is_some()
    );
    let reservas: i64 = db
        .query_row("SELECT count(*) FROM sim_bloco_numero_retirado", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(reservas, 0);
}

#[test]
fn alias_na_segunda_receptora_reverte_projecao() {
    for orfao in [false, true] {
        let (mut db, origem) = banco();
        if !orfao {
            blocos::guardar(
                &mut db,
                &origem,
                "b",
                &blocos::Pagina {
                    tipo: TIPO,
                    total: 1,
                    faixa: Some((1, 1)),
                    linhas: vec![blocos::Linha {
                        numero: "7".into(),
                        estado: "Gerado".into(),
                        descricao: "Local".into(),
                    }],
                },
            )
            .unwrap();
        }
        db.execute(
            "INSERT INTO sim_bloco_detalhe(origem,cenario,tipo,numero,total)
             VALUES(?1,'b','assinatura','7',0)",
            [ORIGEM],
        )
        .unwrap();
        let lista_b = ler(&db, &origem, "b", TIPO).unwrap();
        let detalhe_b = bloco_detalhe::ler(&db, &origem, "b", TIPO, "7").unwrap();
        assert!(!bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
        assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
        assert_eq!(estado(&db, &origem, "a"), None);
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, "a", TIPO, "007").unwrap(),
            None
        );
        assert_eq!(ler(&db, &origem, "b", TIPO).unwrap(), lista_b);
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, "b", TIPO, "7").unwrap(),
            detalhe_b
        );
    }
}

#[test]
fn numeracao_cli_nao_satura_em_i64() {
    assert_ne!(
        numero_cli("18446744073709551614"),
        numero_cli("18446744073709551615")
    );
    assert_eq!(numero_cli("018446744073709551615"), Some(u64::MAX));
    assert_eq!(numero_cli("18446744073709551616"), None);
    assert_eq!(numero_cli("+7"), None);
}

#[test]
fn rotas_explicitas_materializam_lexicais_e_recusam_cobertura_parcial() {
    let (db, origem) = banco();
    db.execute("DELETE FROM sim_bloco_vinculo_sintetico", [])
        .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'g','007','a')",
        [ORIGEM],
    )
    .unwrap();
    assert!(!rotas_completas(&db, "g", "007").unwrap());
    assert!(!bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
    db.execute(
        "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'g','7','a')",
        [ORIGEM],
    )
    .unwrap();
    assert!(!rotas_completas(&db, "g", "007").unwrap());
    db.execute(
        "UPDATE sim_bloco_rota_sintetica SET receptor='b' WHERE destino='7'",
        [],
    )
    .unwrap();
    assert!(rotas_completas(&db, "g", "007").unwrap());
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    for cenario in ["a", "b"] {
        assert_eq!(estado(&db, &origem, cenario).as_deref(), Some("Recebido"));
    }
}

#[path = "retorno_conclusao.rs"]
mod retorno_conclusao;

#[test]
fn acrescentar_destino_apos_cancelar_preserva_vinculo_anterior() {
    let (db, origem) = banco();
    db.execute("DELETE FROM sim_bloco_vinculo_sintetico", [])
        .unwrap();
    db.execute("DELETE FROM sim_bloco_destino_sintetico WHERE id='7'", [])
        .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'g','007','a')",
        [ORIGEM],
    )
    .unwrap();
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert!(bloco_disponibilizar_sintetico::cancelar(&db, &origem, "g", "007").unwrap());
    assert_eq!(estado(&db, &origem, "a"), None);
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
    let detalhe = bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap();
    let vinculos = || {
        let mut stmt = db
            .prepare(
                "SELECT destino,receptor FROM sim_bloco_vinculo_sintetico
             WHERE (origem,gerador,tipo,numero)=(?1,'g','assinatura','007')
             ORDER BY destino",
            )
            .unwrap();
        stmt.query_map([ORIGEM], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    };
    let antigo = vec![("007".to_owned(), "a".to_owned())];
    assert_eq!(vinculos(), antigo);
    db.execute(
        "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,'g','assinatura','007',1,'7','b')",
        [ORIGEM],
    )
    .unwrap();
    // Primeiro sem rota; depois rota que colide com receptor já vinculado.
    for rota_duplicada in [false, true] {
        if rota_duplicada {
            db.execute(
                "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'g','7','a')",
                [ORIGEM],
            )
            .unwrap();
        }
        assert!(
            bloco_disponibilizar_sintetico::geradora_disponivel(&db, &origem, "g", "007")
                .unwrap()
                .is_none()
        );
        assert!(!bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
        assert_eq!(vinculos(), antigo);
        assert_eq!(estado(&db, &origem, "a"), None);
        assert_eq!(estado(&db, &origem, "b"), None);
        assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
    }
    // Alterar a rota de 007 não pode remapear o vínculo a já existente.
    db.execute("UPDATE sim_bloco_rota_sintetica SET receptor='b'", [])
        .unwrap();
    let antes: i64 = db
        .query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap();
    assert!(
        bloco_disponibilizar_sintetico::geradora_disponivel(&db, &origem, "g", "007")
            .unwrap()
            .is_some()
    );
    let depois: i64 = db
        .query_row("SELECT total_changes()", [], |r| r.get(0))
        .unwrap();
    assert_eq!(antes, depois);
    assert_eq!(vinculos(), antigo);
    assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
    assert_eq!(
        vinculos(),
        vec![
            ("007".to_owned(), "a".to_owned()),
            ("7".to_owned(), "b".to_owned())
        ]
    );
    for cenario in ["a", "b"] {
        assert_eq!(estado(&db, &origem, cenario).as_deref(), Some("Recebido"));
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, cenario, TIPO, "007").unwrap(),
            detalhe
        );
    }
    assert!(devolver_vinculado(&db, &origem, "a", "007").unwrap());
    assert_eq!(
        estado(&db, &origem, "g").as_deref(),
        Some("Disponibilizado")
    );
    assert!(devolver_vinculado(&db, &origem, "b", "007").unwrap());
    assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Retornado"));
    assert_eq!(estado(&db, &origem, "vizinho").as_deref(), Some("Gerado"));
}
