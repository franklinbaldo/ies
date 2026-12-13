//! Cadeias sintéticas de disponibilização, devolução e conclusão de blocos.
use super::*;

#[path = "cadeia/disponibilizar_reuso.rs"]
mod disponibilizar_reuso;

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
    let (db, saida, pedidos) = executar_cli(
        db,
        i,
        cenario,
        &[
            "--json",
            "--unidade",
            unidade,
            "bloco",
            operacao,
            ALVO,
            "--confirmar",
        ],
        esperados,
    );
    assert!(
        saida.status.success(),
        "{operacao} {unidade}: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 1);
    assert!(posts[0].contains(&format!("acao=bloco_assinatura_{operacao}_sintetico")));
    assert!(posts[0].contains("id_bloco=2195"));
    db
}

fn executar_cli(
    db: Connection,
    i: &Instalacao,
    cenario: &'static str,
    argumentos: &[&str],
    esperados: usize,
) -> (Connection, Output, Vec<String>) {
    executar_cli_com_escopo(db, i, cenario, argumentos, esperados, None)
}

fn executar_cli_com_escopo(
    db: Connection,
    i: &Instalacao,
    cenario: &'static str,
    argumentos: &[&str],
    esperados: usize,
    escopo: Option<&str>,
) -> (Connection, Output, Vec<String>) {
    let (db, mut saidas, pedidos) =
        executar_jornada(db, i, cenario, &[argumentos], esperados, escopo);
    (db, saidas.pop().unwrap(), pedidos)
}

fn executar_jornada(
    db: Connection,
    i: &Instalacao,
    cenario: &'static str,
    comandos: &[&[&str]],
    esperados: usize,
    escopo: Option<&str>,
) -> (Connection, Vec<Output>, Vec<String>) {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{}&{nome_hash}={}",
            escopo.unwrap_or_default(),
            "a".repeat(64),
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
    let saidas = comandos
        .iter()
        .map(|argumentos| {
            Command::new(env!("CARGO_BIN_EXE_ies"))
                .args(*argumentos)
                .env("IES_URL_CONTROLE_FILE", &controle)
                .env("IES_COOKIE_FILE", &cookie)
                .env("IES_ORIGEM_FILE", &origem)
                .env("SSL_CERT_FILE", &cert)
                .env("https_proxy", format!("http://127.0.0.1:{porta}"))
                .env("HOME", &pasta.0)
                .env_remove("HTTPS_PROXY")
                .env_remove("all_proxy")
                .env_remove("ALL_PROXY")
                .env_remove("NO_PROXY")
                .env_remove("no_proxy")
                .env_remove("IES_CONFIG_FILE")
                .env_remove("IES_CREDENCIAIS_FILE")
                .env(
                    "IES_INDICE_FILE",
                    pasta.0.join("indice").join("ies.sqlite3"),
                )
                .env("IES_SEM_INDICE", if escopo.is_some() { "0" } else { "1" })
                .output()
                .unwrap()
        })
        .collect();
    let pedidos = tunel.join().unwrap();
    (simulador.join().unwrap(), saidas, pedidos)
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

fn preparar_conclusao() -> (Connection, Instalacao) {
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
    (db, i)
}

// Hipotese sintetica de conclusao individual; nao e replay do POST UnB.
// O banco atravessa quatro processos CLI reais, sem restaurar o filtro.
#[test]
fn concluir_gerado_preserva_alias_detalhe_e_lista_sqlite() {
    let (mut db, i) = preparar_conclusao();
    registrar_blocos(&mut db, &i, false, false, true);
    let mut inicial = lista(&db, &i, CENARIO);
    inicial.linhas.push(LinhaBloco {
        numero: "02195".into(),
        estado: "Gerado".into(),
        descricao: "Alias lexical".into(),
    });
    inicial.total = 3;
    inicial.faixa = Some((1, 3));
    blocos::guardar(&mut db, &i, CENARIO, &inicial).unwrap();
    registrar_detalhe(&mut db, &i);
    db.execute(
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,?2,'assinatura',?3,'42')",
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
    assert_eq!(cadastro.grupo, "42");
    assert_eq!(cadastro.destinos.len(), 1);
    assert_eq!(cadastro.destinos[0].id, "007");
    let membros = detalhe(&db, &i, CENARIO).unwrap();
    let previa = ["--json", "--unidade", "GERADORA", "bloco", "concluir", ALVO];
    let confirmar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "concluir",
        ALVO,
        "--confirmar",
    ];

    // Contagens apenas para o servidor de teste; nao equivalencia externa.
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &previa, 2);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "GERADORA");
    assert_eq!(valor["bloco"]["numero"], ALVO);
    assert_eq!(valor["bloco"]["estado"], "Gerado");
    assert_eq!(valor["alterado"], false);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), inicial);
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro)
    );

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "GERADORA");
    assert_eq!(valor["bloco"]["numero"], ALVO);
    assert_eq!(valor["bloco"]["estado"], "Concluído");
    assert_eq!(valor["alterado"], true);
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 2);
    assert!(posts[0].contains("acao=bloco_assinatura_concluir_sintetico"));
    assert!(posts[1].contains("acao=bloco_assinatura_listar"));
    assert!(!posts[1].contains("acao=bloco_assinatura_concluir_sintetico"));

    let mut concluida = inicial;
    "Concluído".clone_into(&mut concluida.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), concluida);
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro)
    );

    // Novo processo, perfil padrao: ocultar o alvo sem perder sua linha SQLite.
    let (db, saida, pedidos) = executar_cli(
        db,
        &i,
        CENARIO,
        &[
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
        ],
        2,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    let itens = valor["lista"]["itens"].as_array().unwrap();
    assert_eq!(valor["lista"]["total_declarado"], 2);
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0]["numero"], "2196");
    assert_eq!(itens[1]["numero"], "02195");
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), concluida);

    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 2);
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), concluida);
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO)
            .unwrap()
            .as_ref(),
        Some(&cadastro)
    );
}

#[test]
fn concluir_unico_bloco_visivel_rele_lista_vazia_e_confirma_por_filtro() {
    let (mut db, i) = preparar_conclusao();
    let inicial = Pagina {
        tipo: TIPO,
        total: 1,
        faixa: Some((1, 1)),
        linhas: vec![LinhaBloco {
            numero: ALVO.into(),
            estado: "Gerado".into(),
            descricao: "Despachos de teste".into(),
        }],
    };
    blocos::guardar(&mut db, &i, CENARIO, &inicial).unwrap();
    registrar_detalhe(&mut db, &i);
    let membros = detalhe(&db, &i, CENARIO).unwrap();
    let confirmar = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "concluir",
        ALVO,
        "--confirmar",
    ];
    let (db, saida, pedidos) = executar_cli(db, &i, CENARIO, &confirmar, 6);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "GERADORA");
    assert_eq!(valor["bloco"]["numero"], ALVO);
    assert_eq!(valor["bloco"]["estado"], "Concluído");
    assert_eq!(valor["alterado"], true);
    let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
    assert_eq!(posts.len(), 2);
    assert!(posts[0].contains("acao=bloco_assinatura_concluir_sintetico"));
    assert!(posts[1].contains("acao=bloco_assinatura_listar"));
    assert!(!posts[1].contains("acao=bloco_assinatura_concluir_sintetico"));

    let mut concluida = inicial;
    "Concluído".clone_into(&mut concluida.linhas[0].estado);
    assert_eq!(lista(&db, &i, CENARIO), concluida);

    let (db, saida, pedidos) = executar_cli(
        db,
        &i,
        CENARIO,
        &[
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
        ],
        2,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["lista"]["total_declarado"], 0);
    assert!(valor["lista"]["itens"].as_array().unwrap().is_empty());
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(lista(&db, &i, CENARIO), concluida);
    assert_eq!(detalhe(&db, &i, CENARIO).as_ref(), Some(&membros));
}

#[path = "cancelar_disponibilizacao_cadeia.rs"]
mod cancelar_disponibilizacao_cadeia;
#[path = "cadeia/ciclo_reuso.rs"]
mod ciclo_reuso;
#[path = "excluir_cadeia.rs"]
mod excluir_cadeia;
#[path = "reabrir_cadeia.rs"]
mod reabrir_cadeia;
#[path = "reabrir_tipos.rs"]
mod reabrir_tipos;

#[path = "retorno_conclusao_cadeia.rs"]
mod retorno_conclusao_cadeia;
