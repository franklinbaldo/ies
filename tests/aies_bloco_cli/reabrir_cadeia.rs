use super::*;

#[test]
fn concluir_reabrir_mesmo_sqlite_preserva_alias_e_documentos() {
    let (mut db, i) = preparar_conclusao();
    let inicial = Pagina {
        tipo: TIPO,
        total: 2,
        faixa: Some((1, 2)),
        linhas: [(ALVO, "Gerado"), ("02195", "Concluído")]
            .into_iter()
            .map(|(numero, estado)| LinhaBloco {
                numero: numero.into(),
                estado: estado.into(),
                descricao: "Mesmo texto de teste".into(),
            })
            .collect(),
    };
    blocos::guardar(&mut db, &i, CENARIO, &inicial).unwrap();
    registrar_detalhe(&mut db, &i);
    let membros = detalhe(&db, &i, CENARIO).unwrap();
    db.execute(
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,?2,'assinatura',?3,'42')",
        rusqlite::params![ORIGEM, CENARIO, ALVO],
    )
    .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_geradora_sintetica VALUES(?1,?2,'assinatura',?3,'GERADORA')",
        rusqlite::params![ORIGEM, CENARIO, ALVO],
    )
    .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,?2,'assinatura',?3,1,'007','A')",
        rusqlite::params![ORIGEM, CENARIO, ALVO],
    )
    .unwrap();
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
        .unwrap()
        .unwrap();
    let elegivel = |db: &Connection| -> bool {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sim_bloco_disponivel_sintetico
             WHERE (origem,cenario,tipo,numero,unidade)=(?1,?2,'assinatura',?3,'GERADORA'))",
            rusqlite::params![ORIGEM, CENARIO, ALVO],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert!(elegivel(&db));
    let concluir = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "concluir",
        ALVO,
        "--confirmar",
    ];
    let previa = ["--json", "--unidade", "GERADORA", "bloco", "reabrir", ALVO];
    let reabrir = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "reabrir",
        ALVO,
        "--confirmar",
    ];
    let (db, saida, _) = executar_cli(db, &i, CENARIO, &concluir, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let mut concluida = inicial.clone();
    "Concluído".clone_into(&mut concluida.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), concluida);
    assert!(!elegivel(&db));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro),
    );

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &previa, 3);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["bloco"]["numero"], ALVO);
    assert_eq!(valor["bloco"]["estado"], "Concluído");
    assert_eq!(valor["alterado"], false);
    assert_eq!(valor["filtro_consultado"], true);
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert!(
        !pedidos
            .iter()
            .any(|p| p.contains("acao=bloco_assinatura_reabrir_sintetico"))
    );
    assert_eq!(lista(&db, &i, CENARIO), concluida);
    assert!(!elegivel(&db));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro),
    );
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &reabrir, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["bloco"]["numero"], ALVO);
    assert_eq!(valor["bloco"]["estado"], "Gerado");
    assert_eq!(valor["alterado"], true);
    assert_eq!(valor["filtro_consultado"], true);
    let mut mutacoes = pedidos
        .iter()
        .filter(|p| p.contains("acao=bloco_assinatura_reabrir_sintetico"));
    let mutacao = mutacoes.next().unwrap();
    assert!(mutacao.starts_with("GET "));
    assert!(mutacao.contains("id_bloco=2195"));
    assert!(mutacoes.next().is_none());
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert_eq!(lista(&db, &i, CENARIO), inicial);
    assert!(elegivel(&db));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro),
    );
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &reabrir, 2);
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(
        pedidos.iter().all(
            |p| p.starts_with("GET ") && !p.contains("acao=bloco_assinatura_reabrir_sintetico")
        )
    );
    assert_eq!(lista(&db, &i, CENARIO), inicial);
    assert!(elegivel(&db));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro),
    );
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
}
