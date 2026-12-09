//! Criação, prévia, exclusão e nova criação por processos CLI no mesmo banco.
use super::*;

const CRIAR: &[&str] = &[
    "--json",
    "--unidade",
    "GERADORA",
    "bloco",
    "criar",
    "--descricao",
    "Alvo",
    "--confirmar",
];

fn preparar_com_vizinho() -> (Connection, Instalacao, Pagina) {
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
    (db, i, inicial)
}

#[test]
fn criar_excluir_criar_sem_reutilizar_id() {
    let (db, i, inicial) = preparar_com_vizinho();
    let (db, saida, _) = executar_cli(db, &i, CENARIO, CRIAR, 6);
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
    let (db, saida, _) = executar_cli(db, &i, CENARIO, CRIAR, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["bloco"]["numero"], "9");
    assert_eq!(lista(&db, &i, CENARIO).linhas[0], inicial.linhas[0]);
}

#[test]
fn oferta_da_lista_reduz_previa_e_confirmacao_da_exclusao() {
    const CONTROLE: (&str, &str) = ("GET", "procedimento_controlar");
    const LISTA: (&str, &str) = ("GET", "bloco_assinatura_listar");
    const DETALHE: (&str, &str) = ("GET", "rel_bloco_protocolo_listar");
    const EXCLUIR: (&str, &str) = ("POST", "bloco_assinatura_excluir_sintetico");
    const FILTRO: (&str, &str) = ("POST", "bloco_assinatura_listar");

    let mut recibos = Vec::new();
    for reusar in [false, true] {
        let (db, i, inicial) = preparar_com_vizinho();
        let (db, criado, _) = executar_cli(db, &i, CENARIO, CRIAR, 6);
        assert!(
            criado.status.success(),
            "{}",
            String::from_utf8_lossy(&criado.stderr)
        );
        let criado = json(&criado);
        let id = criado["bloco"]["numero"].as_str().unwrap();
        let listar = [
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
        ];
        let excluir = [
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "excluir",
            id,
            "--confirmar",
        ];
        let escopo = reusar.then_some("&infra_sistema=100000100&infra_unidade_atual=110000001");
        let fria = [
            CONTROLE, LISTA, CONTROLE, LISTA, DETALHE, CONTROLE, LISTA, DETALHE, EXCLUIR, CONTROLE,
            LISTA, FILTRO,
        ];
        let quente = [
            CONTROLE, LISTA, LISTA, DETALHE, LISTA, DETALHE, EXCLUIR, LISTA, FILTRO,
        ];
        let esperadas: &[(&str, &str)] = if reusar { &quente } else { &fria };
        let (db, saidas, pedidos) = executar_jornada(
            db,
            &i,
            CENARIO,
            &[&listar, &excluir[..6], &excluir],
            esperadas.len(),
            escopo,
        );
        let acoes: Vec<_> = pedidos
            .iter()
            .map(|pedido| {
                let (metodo, alvo) = pedido.split_once(' ').unwrap();
                let acao = alvo
                    .split_once("?acao=")
                    .unwrap()
                    .1
                    .split(['&', ' '])
                    .next()
                    .unwrap();
                (metodo, acao)
            })
            .collect();
        assert_eq!(acoes, esperadas);
        for saida in &saidas {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        let previa = json(&saidas[1]);
        let confirmado = json(&saidas[2]);
        assert_eq!(previa["excluido"], false);
        assert_eq!(confirmado["excluido"], true);
        recibos.push((previa, confirmado));
        assert_eq!(lista(&db, &i, CENARIO), inicial);
        assert!(
            bloco_detalhe::ler(&db, &i, CENARIO, TIPO, id)
                .unwrap()
                .is_none()
        );
    }
    assert_eq!(recibos[0], recibos[1]);
}
