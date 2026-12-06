//! Cadeia sintética: disponibilizar e devolver duas vezes sobre o mesmo banco.
use super::*;

const ALVO: &str = "2195";
const TIPO: Tipo = Tipo::Assinatura;

fn preparar() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let i = Instalacao::interpretar(ORIGEM).unwrap();
    for (cenario, unidade) in [(CENARIO, "GERADORA"), ("a", "A"), ("b", "B")] {
        let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
        banco_cassettes::guardar(
            &mut db,
            cenario,
            &ControleResumido {
                instalacao: i.clone(),
                unidade: UnidadeExibida::nova(unidade).unwrap(),
                recebidos: vazia.clone(),
                gerados: vazia,
            },
        )
        .unwrap();
        if cenario == CENARIO {
            registrar_blocos(&mut db, &i, false, true, true);
        } else {
            blocos::guardar(
                &mut db,
                &i,
                cenario,
                &Pagina {
                    tipo: TIPO,
                    total: 0,
                    faixa: None,
                    linhas: vec![],
                },
            )
            .unwrap();
        }
    }
    assert_eq!(
        db.execute(
            "UPDATE sim_bloco_item SET anotacoes='Revisão  inicial'
             WHERE (origem,cenario,tipo,numero,documento)=(?1,?2,'assinatura',?3,'100001')",
            rusqlite::params![ORIGEM, CENARIO, ALVO],
        )
        .unwrap(),
        1
    );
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
    for (pos, id, receptor, unidade) in [(1, "007", "a", "A"), (2, "9", "b", "B")] {
        db.execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,?2,'assinatura',?3,?4,?5,?6)",
            rusqlite::params![ORIGEM, CENARIO, ALVO, pos, id, unidade],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sim_bloco_vinculo_sintetico(origem,gerador,receptor,tipo,numero,destino)
             VALUES(?1,?2,?3,'assinatura',?4,?5)",
            rusqlite::params![ORIGEM, CENARIO, receptor, ALVO, id],
        )
        .unwrap();
    }
    (db, i)
}

fn executar(
    db: Connection,
    i: &Instalacao,
    cenario: &'static str,
    unidade: &str,
    operacao: &str,
    esperados: usize,
) -> Connection {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let instalacao = i.clone();
    let simulador = thread::spawn(move || {
        for _ in 0..esperados {
            atender_http(&mut aceitar(&servidor), Some((&db, &instalacao, cenario))).unwrap();
        }
        db
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, esperados);
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "--json",
            "--unidade",
            unidade,
            "bloco",
            operacao,
            ALVO,
            "--confirmar",
        ])
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{operacao} {unidade}: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let pedidos = tunel.join().unwrap();
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(&format!("acao=bloco_assinatura_{operacao}_sintetico")));
    assert!(posts[0].contains("id_bloco=2195"));
    simulador.join().unwrap()
}

fn detalhe(db: &Connection, i: &Instalacao, cenario: &str) -> Option<Detalhe> {
    bloco_detalhe::ler(db, i, cenario, TIPO, ALVO).unwrap()
}

fn lista(db: &Connection, i: &Instalacao, cenario: &str) -> Pagina {
    blocos::ler(db, i, cenario, TIPO).unwrap().unwrap()
}

#[test]
fn disponibilizar_e_devolver_a_b_cli_mesmo_sqlite() {
    let (db, i) = preparar();
    let membros = detalhe(&db, &i, CENARIO).unwrap();
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap();
    let mut geradora = lista(&db, &i, CENARIO);
    let mut recebida = geradora.linhas[0].clone();
    "Recebido".clone_into(&mut recebida.estado);
    let recebidas = Pagina {
        tipo: TIPO,
        total: 1,
        faixa: Some((1, 1)),
        linhas: vec![recebida],
    };
    let vazia = lista(&db, &i, "a");
    assert_eq!(vazia.linhas, [] as [iesei::blocos::Linha; 0]);
    assert_eq!(lista(&db, &i, "b"), vazia);
    assert_eq!(detalhe(&db, &i, "a"), None);
    assert_eq!(detalhe(&db, &i, "b"), None);

    let db = executar(db, &i, CENARIO, "GERADORA", "disponibilizar", 10);
    "Disponibilizado".clone_into(&mut geradora.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), geradora);
    for cenario in ["a", "b"] {
        assert_eq!(lista(&db, &i, cenario), recebidas);
        assert_eq!(detalhe(&db, &i, cenario).as_ref(), Some(&membros));
    }
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));

    let db = executar(db, &i, "a", "A", "devolver", 7);
    assert_eq!(lista(&db, &i, CENARIO), geradora);
    assert_eq!(lista(&db, &i, "a"), vazia);
    assert_eq!(detalhe(&db, &i, "a"), None);
    assert_eq!(lista(&db, &i, "b"), recebidas);
    assert_eq!(detalhe(&db, &i, "b").as_ref(), Some(&membros));
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));

    let db = executar(db, &i, "b", "B", "devolver", 7);
    "Retornado".clone_into(&mut geradora.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), geradora);
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    for cenario in ["a", "b"] {
        assert_eq!(lista(&db, &i, cenario), vazia);
        assert_eq!(detalhe(&db, &i, cenario), None);
    }
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap(),
        cadastro
    );
}
