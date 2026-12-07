//! Criação, prévia, exclusão e nova criação por processos CLI no mesmo banco.
use super::*;

#[test]
fn criar_excluir_criar_sem_reutilizar_id() {
    let (mut db, i) = preparar_conclusao();
    let inicial = Pagina {
        tipo: TIPO,
        total: 1,
        faixa: Some((1, 1)),
        linhas: vec![LinhaBloco {
            numero: "7".into(),
            estado: "Gerado".into(),
            descricao: "Vizinho".into(),
        }],
    };
    blocos::guardar(&mut db, &i, CENARIO, &inicial).unwrap();
    let criar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "criar",
        "--descricao",
        "Alvo",
        "--confirmar",
    ];
    let (db, saida, _) = executar_cli(db, &i, CENARIO, &criar, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let id = json(&saida)["bloco"]["numero"].as_str().unwrap().to_owned();
    assert_eq!(id, "8");
    let antes = lista(&db, &i, CENARIO);
    let previa = ["--json", "--unidade", "GERADORA", "bloco", "excluir", &id];
    let confirmar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "excluir",
        &id,
        "--confirmar",
    ];
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &previa, 3);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["excluido"], false);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), antes);
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 7);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["excluido"], true);
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 2);
    assert!(posts[0].contains("acao=bloco_assinatura_excluir_sintetico"));
    assert!(posts[1].contains("acao=bloco_assinatura_listar"));
    assert_eq!(lista(&db, &i, CENARIO), inicial);
    assert!(
        bloco_detalhe::ler(&db, &i, CENARIO, TIPO, &id)
            .unwrap()
            .is_none()
    );
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 2);
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    let (db, saida, _) = executar_cli(db, &i, CENARIO, &criar, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["bloco"]["numero"], "9");
    assert_eq!(lista(&db, &i, CENARIO).linhas[0], inicial.linhas[0]);
}
