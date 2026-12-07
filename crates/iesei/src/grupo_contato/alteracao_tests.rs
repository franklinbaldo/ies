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
