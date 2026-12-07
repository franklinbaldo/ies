use super::{Connection, Escopo, Grupo, Instalacao, Membro, alterar, obter, semear};

#[test]
fn falha_na_descricao_reverte_a_substituicao_do_membro() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco
        .execute_batch(include_str!("../../migrations/0084_grupos_contato.sql"))
        .unwrap();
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
    semear(&mut banco, escopo, std::slice::from_ref(&grupo)).unwrap();
    banco
        .execute_batch(
            "CREATE TRIGGER falha BEFORE UPDATE ON sim_grupo_contato
             BEGIN SELECT RAISE(ABORT, 'falha esperada'); END;",
        )
        .unwrap();
    let novo = Membro {
        id: "02".into(),
        nome: "Novo contato".into(),
    };
    {
        let tx = banco.transaction().unwrap();
        let erro = alterar(&tx, escopo, &grupo.id, &grupo.nome, "Nova descrição", &novo)
            .expect_err("o UPDATE da descrição deve falhar");
        assert!(erro.to_string().contains("falha esperada"));
        assert_eq!(
            obter(&tx, escopo, &grupo.id).unwrap().unwrap().membros,
            [novo]
        );
    }
    assert_eq!(obter(&banco, escopo, &grupo.id).unwrap(), Some(grupo));
}
