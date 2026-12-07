//! Candidato E2E: disponibilizar, cancelar e redistribuir no mesmo SQLite.
//! Sintético; nome da CLI, ação e recibo propostos para alinhar com o cliente.
use super::*;

const COMANDO: &str = "cancelar-disponibilizacao";
const ACAO_CANCELAR: &str = "acao=bloco_assinatura_cancelar_disponibilizacao_sintetico";

fn elegivel(db: &Connection) -> bool {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_disponivel_sintetico
         WHERE (origem,cenario,tipo,numero,unidade)=(?1,?2,'assinatura',?3,'GERADORA'))",
        rusqlite::params![ORIGEM, CENARIO, ALVO],
        |r| r.get(0),
    )
    .unwrap()
}

#[test]
fn disponibilizar_cancelar_redistribuir_a_b_cli_mesmo_sqlite() {
    let (mut db, i) = preparar();
    let original = lista(&db, &i, CENARIO);
    let membros = detalhe(&db, &i, CENARIO).unwrap();
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap();
    let locais = [("a", "31"), ("b", "32")].map(|(receptor, numero)| {
        let mut pagina = lista(&db, &i, receptor);
        pagina.linhas.push(LinhaBloco {
            numero: numero.into(),
            estado: "Gerado".into(),
            descricao: format!("Local {receptor}"),
        });
        pagina.total = 1;
        pagina.faixa = Some((1, 1));
        blocos::guardar(&mut db, &i, receptor, &pagina).unwrap();
        (receptor, pagina)
    });
    let recebidas = locais.clone().map(|(receptor, mut pagina)| {
        let mut linha = original.linhas[0].clone();
        "Recebido".clone_into(&mut linha.estado);
        pagina.linhas.push(linha);
        pagina.total = 2;
        pagina.faixa = Some((1, 2));
        (receptor, pagina)
    });
    assert!(elegivel(&db));

    let db = executar(db, &i, CENARIO, "GERADORA", "disponibilizar", 10);
    let mut distribuida = original.clone();
    "Disponibilizado".clone_into(&mut distribuida.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), distribuida);
    for (receptor, esperada) in &recebidas {
        assert_eq!(&lista(&db, &i, receptor), esperada);
    }
    assert!(!elegivel(&db));

    let previa = ["--json", "--unidade", "GERADORA", "bloco", COMANDO, ALVO];
    let confirmar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        COMANDO,
        ALVO,
        "--confirmar",
    ];
    // Cancelar deriva o POST da lista: quatro leituras, POST singular e quatro releituras.
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &previa, 4);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let v = json(&saida);
    assert_eq!(v["bloco"], ALVO);
    assert_eq!(v["unidade"], "GERADORA");
    assert_eq!(v["antes"], "Disponibilizado");
    assert_eq!(v["pretendido"], "Gerado");
    assert_eq!(v["cancelado"], false);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), distribuida);
    for (receptor, esperada) in &recebidas {
        assert_eq!(&lista(&db, &i, receptor), esperada);
        assert_eq!(detalhe(&db, &i, receptor).as_ref(), Some(&membros));
    }
    assert!(!elegivel(&db));

    let previa_humana = ["--unidade", "GERADORA", "bloco", COMANDO, ALVO];
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &previa_humana, 4);
    assert!(saida.status.success());
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains("Disponibilizado → Gerado"));
    assert!(texto.contains("Nenhum POST."));
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), distribuida);

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 9);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let v = json(&saida);
    assert_eq!(v["bloco"], ALVO);
    assert_eq!(v["unidade"], "GERADORA");
    assert_eq!(v["antes"], "Disponibilizado");
    assert_eq!(v["pretendido"], "Gerado");
    assert_eq!(v["cancelado"], true);
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(ACAO_CANCELAR));
    assert!(posts[0].contains("acao_origem=bloco_assinatura_listar"));
    assert!(!posts[0].contains("id_bloco="));
    let pos = pedidos.iter().position(|p| p == posts[0]).unwrap();
    assert!(
        pedidos[pos + 1..]
            .iter()
            .any(|p| { p.starts_with("GET ") && p.contains("acao=bloco_assinatura_listar") })
    );
    assert_eq!(lista(&db, &i, CENARIO), original);
    for (receptor, esperada) in &locais {
        assert_eq!(&lista(&db, &i, receptor), esperada);
        assert_eq!(detalhe(&db, &i, receptor), None);
    }
    assert!(elegivel(&db));
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap(),
        cadastro
    );

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 2);
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), original);
    assert!(elegivel(&db));
    for (receptor, esperada) in &locais {
        assert_eq!(&lista(&db, &i, receptor), esperada);
        assert_eq!(detalhe(&db, &i, receptor), None);
    }

    let db = executar(db, &i, CENARIO, "GERADORA", "disponibilizar", 10);
    assert_eq!(lista(&db, &i, CENARIO), distribuida);
    for (receptor, esperada) in &recebidas {
        assert_eq!(&lista(&db, &i, receptor), esperada);
        assert_eq!(detalhe(&db, &i, receptor).as_ref(), Some(&membros));
    }
    assert!(!elegivel(&db));
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap(),
        cadastro
    );
}
