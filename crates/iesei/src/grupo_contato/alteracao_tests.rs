use super::{Connection, Escopo, Grupo, Instalacao, Membro, alterar, obter, semear};

#[test]
fn falha_na_descricao_reverte_a_substituicao_do_membro() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let escopo = Escopo {
        instalacao: &instalacao,
        cenario: "alteracao",
        unidade: "ATIVA",
    };
    let grupo = Grupo {
        id: "007".into(),
        nome: "Grupo de teste".into(),
        descricao: "Descrição anterior".into(),
        membros: vec![Membro {
            id: "01".into(),
            nome: "Contato anterior".into(),
        }],
    };
    let novo = Membro {
        id: "1".into(),
        nome: "Novo contato".into(),
    };
    for fk in [false, true] {
        let mut banco = Connection::open_in_memory().unwrap();
        banco.pragma_update(None, "foreign_keys", fk).unwrap();
        banco
            .execute_batch(include_str!("../../migrations/0084_grupos_contato.sql"))
            .unwrap();
        semear(&mut banco, escopo, std::slice::from_ref(&grupo)).unwrap();
        banco
            .execute_batch(
                "CREATE TRIGGER falha BEFORE UPDATE ON sim_grupo_contato
                 BEGIN SELECT RAISE(ABORT, 'falha esperada'); END;",
            )
            .unwrap();
        {
            let tx = banco.transaction().unwrap();
            let erro = alterar(&tx, escopo, &grupo.id, &grupo.nome, "Nova descrição", &novo)
                .expect_err("o UPDATE da descrição deve falhar");
            assert!(erro.to_string().contains("falha esperada"));
            let alterado = obter(&tx, escopo, &grupo.id).unwrap().unwrap();
            assert_eq!(alterado.membros.as_slice(), std::slice::from_ref(&novo));
        }
        assert_eq!(
            obter(&banco, escopo, &grupo.id).unwrap().as_ref(),
            Some(&grupo)
        );
    }
}

#[test]
fn exclusao_com_falha_no_membro_reverte_grupo_e_preserva_escopos() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let outra_instalacao = Instalacao::interpretar("https://outro.test/sei").unwrap();
    let ativo = Escopo {
        instalacao: &instalacao,
        cenario: "teste",
        unidade: "ATIVA",
    };
    let outra_unidade = Escopo {
        unidade: "OUTRA",
        ..ativo
    };
    let outro_cenario = Escopo {
        cenario: "outro",
        ..ativo
    };
    let outro_local = Escopo {
        instalacao: &outra_instalacao,
        ..ativo
    };
    let grupo = |id: &str| Grupo {
        id: id.into(),
        nome: "Grupo".into(),
        descricao: "Descrição".into(),
        membros: vec![Membro {
            id: "020".into(),
            nome: "Contato".into(),
        }],
    };
    for fk in [false, true] {
        let mut banco = Connection::open_in_memory().unwrap();
        banco.pragma_update(None, "foreign_keys", fk).unwrap();
        banco
            .execute_batch(include_str!("../../migrations/0084_grupos_contato.sql"))
            .unwrap();
        semear(&mut banco, ativo, &[grupo("007"), grupo("7")]).unwrap();
        let vizinhos = [(outra_unidade, "11"), (outro_cenario, "12"), (outro_local, "13")];
        for (escopo, maior_id) in vizinhos {
            semear(&mut banco, escopo, &[grupo("007"), grupo(maior_id)]).unwrap();
        }
        let conferir_vizinhos = |banco: &Connection| {
            assert_eq!(obter(banco, ativo, "7").unwrap(), Some(grupo("7")));
            for (escopo, maior_id) in vizinhos {
                assert_eq!(obter(banco, escopo, "007").unwrap(), Some(grupo("007")));
                assert_eq!(obter(banco, escopo, maior_id).unwrap(), Some(grupo(maior_id)));
            }
            for (escopo, esperado) in [
                (ativo, 7), (outra_unidade, 11), (outro_cenario, 12), (outro_local, 13),
            ] {
                let ultimo: i64 = banco.query_row(
                    "SELECT ultimo_id FROM sim_grupo_contato_catalogo
                     WHERE origem=?1 AND cenario=?2 AND unidade=?3",
                    rusqlite::params![
                        escopo.instalacao.url_base(), escopo.cenario, escopo.unidade
                    ],
                    |r| r.get(0),
                ).unwrap();
                assert_eq!(ultimo, esperado);
            }
        };
        banco.execute_batch(
            "CREATE TRIGGER falha_exclusao BEFORE DELETE ON sim_grupo_contato_membro
             WHEN OLD.unidade='ATIVA' AND OLD.id_grupo='007'
             BEGIN SELECT RAISE(ABORT, 'falha esperada'); END;"
        ).unwrap();
        {
            let tx = banco.transaction().unwrap();
            let erro = super::excluir(&tx, ativo, "007").unwrap_err();
            assert!(erro.to_string().contains("falha esperada"));
            // Sem FK, o DELETE do grupo precede o DELETE do membro.
            // Com FK, o ABORT cancela o próprio DELETE em cascata.
            assert_eq!(obter(&tx, ativo, "007").unwrap().is_some(), fk);
        }
        assert_eq!(obter(&banco, ativo, "007").unwrap(), Some(grupo("007")));
        conferir_vizinhos(&banco);
        banco.execute_batch("DROP TRIGGER falha_exclusao").unwrap();
        let tx = banco.transaction().unwrap();
        assert!(super::excluir(&tx, ativo, "007").unwrap());
        tx.commit().unwrap();
        assert_eq!(obter(&banco, ativo, "007").unwrap(), None);
        let membros: i64 = banco.query_row(
            "SELECT count(*) FROM sim_grupo_contato_membro",
            [], |r| r.get(0)
        ).unwrap();
        assert_eq!(membros, 7);
        conferir_vizinhos(&banco);
        let tx = banco.transaction().unwrap();
        assert!(!super::excluir(&tx, ativo, "007").unwrap());
        tx.commit().unwrap();
        conferir_vizinhos(&banco);
    }
}
