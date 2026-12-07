use super::*;

#[test]
fn concluir_reabrir_apos_retorno_integral_permite_segunda_rodada() {
    let (db, origem) = banco();
    let detalhe = bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap();
    let cadastro = crate::bloco_destino_sintetico::ler(&db, &origem, "g", "007").unwrap();
    let vizinho = ler(&db, &origem, "vizinho", TIPO).unwrap();
    for rodada in 0..2 {
        assert!(bloco_disponibilizar_sintetico::confirmar(&db, &origem, "g", "007").unwrap());
        for receptor in ["a", "b"] {
            assert_eq!(estado(&db, &origem, receptor).as_deref(), Some("Recebido"));
            assert_eq!(
                bloco_detalhe::ler(&db, &origem, receptor, TIPO, "007").unwrap(),
                detalhe
            );
        }
        assert!(devolver_vinculado(&db, &origem, "a", "007").unwrap());
        assert!(!blocos::concluir_gerado(&db, &origem, "g", "007").unwrap());
        assert_eq!(estado(&db, &origem, "b").as_deref(), Some("Recebido"));
        assert!(devolver_vinculado(&db, &origem, "b", "007").unwrap());
        assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Retornado"));
        assert!(blocos::concluir_gerado(&db, &origem, "g", "007").unwrap());
        assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Concluído"));
        let flags = |esperado| {
            let tx = db.unchecked_transaction().unwrap();
            assert_eq!(
                receptores(&tx, "g", "007").unwrap(),
                vec![("a".into(), esperado), ("b".into(), esperado)]
            );
            tx.commit().unwrap();
        };
        flags(true);
        if rodada == 0 {
            db.execute_batch("CREATE TRIGGER recusar_reset BEFORE UPDATE OF retornado ON sim_bloco_vinculo_sintetico
                WHEN old.receptor='b' AND new.retornado=0 BEGIN SELECT RAISE(ABORT,'teste'); END;").unwrap();
            assert!(blocos::reabrir_concluido(&db, &origem, "g", "007").is_err());
            assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Concluído"));
            flags(true);
            db.execute_batch("DROP TRIGGER recusar_reset").unwrap();
        }
        assert!(blocos::reabrir_concluido(&db, &origem, "g", "007").unwrap());
        assert_eq!(estado(&db, &origem, "g").as_deref(), Some("Gerado"));
        flags(false);
        assert_eq!(ler(&db, &origem, "vizinho", TIPO).unwrap(), vizinho);
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, "g", TIPO, "007").unwrap(),
            detalhe
        );
        assert_eq!(
            crate::bloco_destino_sintetico::ler(&db, &origem, "g", "007").unwrap(),
            cadastro
        );
        for receptor in ["a", "b"] {
            assert_eq!(estado(&db, &origem, receptor), None);
            assert_eq!(
                bloco_detalhe::ler(&db, &origem, receptor, TIPO, "007").unwrap(),
                None
            );
        }
    }
}
