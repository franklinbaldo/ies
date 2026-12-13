use super::*;

#[test]
fn reabrir_interno_e_reuniao_atualiza_sqlite() {
    for (tipo_sei, tipo_cli, numero) in [
        (Tipo::Interno, "interno", "901"),
        (Tipo::Reuniao, "reuniao", "903"),
    ] {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        banco_cassettes::iniciar(&db).unwrap();
        let i = Instalacao::interpretar(ORIGEM).unwrap();
        let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
        banco_cassettes::guardar(
            &mut db,
            CENARIO,
            &ControleResumido {
                instalacao: i.clone(),
                unidade: UnidadeExibida::nova("GERADORA").unwrap(),
                recebidos: vazia.clone(),
                gerados: vazia,
            },
        )
        .unwrap();
        let inicial = Pagina {
            tipo: tipo_sei,
            total: 2,
            faixa: Some((1, 2)),
            linhas: [(numero, "Concluído"), ("999", "Gerado")]
                .into_iter()
                .map(|(n, estado)| LinhaBloco {
                    numero: n.into(),
                    estado: estado.into(),
                    descricao: format!("Bloco {tipo_cli} {n}"),
                })
                .collect(),
        };
        blocos::guardar(&mut db, &i, CENARIO, &inicial).unwrap();

        let (db, saida, pedidos) = executar_cli(
            db,
            &i,
            CENARIO,
            &[
                "--json",
                "--unidade",
                "GERADORA",
                "bloco",
                "reabrir",
                "--tipo",
                tipo_cli,
                numero,
            ],
            2,
        );
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let previa = json(&saida);
        assert_eq!(previa["unidade"], "GERADORA");
        assert_eq!(previa["bloco"]["tipo"], tipo_cli);
        assert_eq!(previa["bloco"]["numero"], numero);
        assert_eq!(previa["bloco"]["estado"], "Concluído");
        assert_eq!(previa["alterado"], false);
        assert_eq!(previa["filtro_consultado"], false);
        assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
        assert_eq!(
            blocos::ler(&db, &i, CENARIO, tipo_sei).unwrap(),
            Some(inicial.clone())
        );

        let (db, saida, pedidos) = executar_cli(
            db,
            &i,
            CENARIO,
            &[
                "--json",
                "--unidade",
                "GERADORA",
                "bloco",
                "reabrir",
                "--tipo",
                tipo_cli,
                numero,
                "--confirmar",
            ],
            5,
        );
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let confirmado = json(&saida);
        assert_eq!(confirmado["unidade"], "GERADORA");
        assert_eq!(confirmado["bloco"]["tipo"], tipo_cli);
        assert_eq!(confirmado["bloco"]["numero"], numero);
        assert_eq!(confirmado["bloco"]["estado"], "Gerado");
        assert_eq!(confirmado["alterado"], true);
        assert_eq!(confirmado["filtro_consultado"], false);
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.contains("bloco_assinatura_reabrir_sintetico"))
                .count(),
            1
        );

        let mut esperado = inicial;
        "Gerado".clone_into(&mut esperado.linhas[0].estado);
        assert_eq!(
            blocos::ler(&db, &i, CENARIO, tipo_sei).unwrap(),
            Some(esperado)
        );
    }
}
