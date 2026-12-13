//! Composição causal sintética: criação e primeiro destino na mesma sessão SQL.
use super::*;

#[test]
fn criar_e_acrescentar_primeiro_destino_sem_semear_id() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (db, instalacao) = banco(Caso::Confirmar);
        let antes = snapshot(&db);
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut alteracoes = Vec::new();
        loop {
            let mut tcp = match escuta.accept() {
                Ok((tcp, peer)) => {
                    assert!(peer.ip().is_loopback());
                    tcp
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if sinal.load(Ordering::SeqCst) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => panic!("accept: {e}"),
            };
            tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
            let (connect, _, _) = bancada::pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, _) = bancada::pedido(&mut canal);
            let texto = std::str::from_utf8(&bytes).unwrap();
            let (cab, corpo) = texto.split_once("\r\n\r\n").unwrap();
            let alvo = cab
                .lines()
                .next()
                .unwrap()
                .split_whitespace()
                .nth(1)
                .unwrap();
            if metodo == "POST" && alvo.contains("acao=bloco_assinatura_alterar&") {
                let campos: Vec<_> = form_urlencoded::parse(corpo.as_bytes()).collect();
                assert!(
                    campos
                        .iter()
                        .any(|(k, v)| k == "selGrupoBloco" && v == "null")
                );
                alteracoes.push(
                    campos
                        .iter()
                        .find(|(k, _)| k == "hdnIdBloco")
                        .unwrap()
                        .1
                        .to_string(),
                );
            }
            let resposta = encaminhar(&db, &instalacao, bytes);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        let depois = snapshot(&db);
        (db, instalacao, antes, depois, alteracoes)
    });
    let executar = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap()
    };
    let criado = executar(&[
        "--json",
        "bloco",
        "criar",
        "--descricao",
        "Novo bloco",
        "--confirmar",
    ]);
    let valor: Value = serde_json::from_slice(&criado.stdout).unwrap_or(Value::Null);
    let novo = valor["bloco"]["numero"].as_str().unwrap_or("0");
    let alterado = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        novo,
        "--para",
        "DESTINO",
        "--confirmar",
    ]);
    parar.store(true, Ordering::SeqCst);
    let (db, instalacao, antes, depois, alteracoes) = servidor.join().unwrap();
    assert!(
        criado.status.success(),
        "{}",
        String::from_utf8_lossy(&criado.stderr)
    );
    assert_eq!(novo, "10000");
    assert!(
        alterado.status.success(),
        "{}",
        String::from_utf8_lossy(&alterado.stderr)
    );
    let recibo: Value = serde_json::from_slice(&alterado.stdout).unwrap();
    assert_eq!(recibo["bloco"], novo);
    assert_eq!(recibo["atuais"], json!([]));
    assert_eq!(recibo["alterado"], true);
    assert_eq!(alteracoes, vec![novo.to_owned()]);
    let mut esperado = antes;
    esperado.insert(0, (0, novo.into(), "7".into(), "DESTINO - Área & B".into()));
    assert_eq!(depois, esperado);
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &instalacao, "destino", novo)
        .unwrap()
        .unwrap();
    assert_eq!(cadastro.grupo, "null");
    assert_eq!(cadastro.descricao, "Novo bloco");
    assert_eq!(cadastro.destinos.len(), 1);
    let geradora: String = db.query_row(
        "SELECT unidade FROM sim_bloco_geradora_sintetica WHERE origem=?1 AND cenario='destino' AND numero=?2",
        rusqlite::params![ORIGEM, novo], |r| r.get(0)
    ).unwrap();
    assert_eq!(geradora, "ORIGEM");
}

#[test]
fn criar_e_alterar_interno_e_reuniao_com_descricao_e_retirada() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (mut db, instalacao) = banco(Caso::Confirmar);
        iesei::blocos::guardar(
            &mut db,
            &instalacao,
            "destino",
            &iesei::blocos::Pagina {
                tipo: iesei::blocos::Tipo::Interno,
                total: 0,
                faixa: None,
                linhas: Vec::new(),
            },
        )
        .unwrap();
        iesei::blocos::guardar(
            &mut db,
            &instalacao,
            "destino",
            &iesei::blocos::Pagina {
                tipo: iesei::blocos::Tipo::Reuniao,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![iesei::blocos::Linha {
                    numero: "10005".into(),
                    estado: "Gerado".into(),
                    descricao: "Base reuniao".into(),
                }],
            },
        )
        .unwrap();
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        loop {
            let mut tcp = match escuta.accept() {
                Ok((tcp, peer)) => {
                    assert!(peer.ip().is_loopback());
                    tcp
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if sinal.load(Ordering::SeqCst) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => panic!("accept: {e}"),
            };
            tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
            let (connect, _, _) = bancada::pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, _, _) = bancada::pedido(&mut canal);
            let resposta = encaminhar(&db, &instalacao, bytes);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        (db, instalacao)
    });
    let executar = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap()
    };

    let criado_int = executar(&[
        "--json",
        "bloco",
        "criar",
        "--tipo",
        "interno",
        "--descricao",
        "Interno v1",
        "--confirmar",
    ]);
    assert!(
        criado_int.status.success(),
        "{}",
        String::from_utf8_lossy(&criado_int.stderr)
    );
    let num_int = serde_json::from_slice::<Value>(&criado_int.stdout).unwrap()["bloco"]["numero"]
        .as_str()
        .unwrap()
        .to_owned();

    let recusa_int = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        &num_int,
        "--tipo",
        "interno",
        "--para",
        "DESTINO",
    ]);
    assert_eq!(recusa_int.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&recusa_int.stderr).contains("InternoSemDestinos"));

    let alt_int = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        &num_int,
        "--tipo",
        "interno",
        "--descricao",
        "Interno v2",
        "--confirmar",
    ]);
    assert!(
        alt_int.status.success(),
        "{}",
        String::from_utf8_lossy(&alt_int.stderr)
    );
    let v_int: Value = serde_json::from_slice(&alt_int.stdout).unwrap();
    assert_eq!(v_int["alterado"], true);
    assert_eq!(v_int["descricao"], "Interno v2");

    let criado_reu = executar(&[
        "--json",
        "bloco",
        "criar",
        "--tipo",
        "reuniao",
        "--descricao",
        "Reuniao v1",
        "--confirmar",
    ]);
    assert!(
        criado_reu.status.success(),
        "{}",
        String::from_utf8_lossy(&criado_reu.stderr)
    );
    let num_reu = serde_json::from_slice::<Value>(&criado_reu.stdout).unwrap()["bloco"]["numero"]
        .as_str()
        .unwrap()
        .to_owned();

    let alt_reu = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        &num_reu,
        "--tipo",
        "reuniao",
        "--para",
        "DESTINO",
        "--descricao",
        "Reuniao v2",
        "--confirmar",
    ]);
    assert!(
        alt_reu.status.success(),
        "{}",
        String::from_utf8_lossy(&alt_reu.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&alt_reu.stdout).unwrap()["alterado"],
        true
    );

    let ret_reu = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        &num_reu,
        "--tipo",
        "reuniao",
        "--retirar-para",
        "DESTINO",
        "--confirmar",
    ]);
    assert!(
        ret_reu.status.success(),
        "{}",
        String::from_utf8_lossy(&ret_reu.stderr)
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&ret_reu.stdout).unwrap()["alterado"],
        true
    );

    parar.store(true, Ordering::SeqCst);
    let (db, instalacao) = servidor.join().unwrap();
    let cad_int = iesei::bloco_destino_sintetico::ler_tipado(
        &db,
        &instalacao,
        "destino",
        iesei::blocos::Tipo::Interno,
        &num_int,
    )
    .unwrap()
    .unwrap();
    assert_eq!(cad_int.descricao, "Interno v2");
    let cad_reu = iesei::bloco_destino_sintetico::ler_tipado(
        &db,
        &instalacao,
        "destino",
        iesei::blocos::Tipo::Reuniao,
        &num_reu,
    )
    .unwrap()
    .unwrap();
    assert_eq!(cad_reu.descricao, "Reuniao v2");
    assert!(cad_reu.destinos.is_empty());
}
