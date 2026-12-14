//! Alteração de bloco com múltiplos destinos (--para e --retirar-para repetíveis).
use super::*;

#[test]
fn alterar_com_multiplos_destinos_acrescenta_e_retira_em_um_post() {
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
        db.execute(
            "INSERT INTO sim_grupo_envio_unidade VALUES (?1,'destino','ORIGEM','8','EXTRA - Outra Área')",
            rusqlite::params![instalacao.url_base()],
        )
        .unwrap();
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut posts = Vec::new();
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
            let (cab, _) = texto.split_once("\r\n\r\n").unwrap();
            let alvo = cab
                .lines()
                .next()
                .unwrap()
                .split_whitespace()
                .nth(1)
                .unwrap();
            if metodo == "POST" && alvo.contains("acao=bloco_assinatura_alterar&") {
                posts.push(alvo.to_owned());
            }
            let resposta = encaminhar(&db, &instalacao, bytes);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        (db, instalacao, posts)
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

    let conflito = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--para",
        "DESTINO",
        "--retirar-para",
        "DESTINO",
    ]);
    // DESTINO ainda não está associado, então falha por DestinoNaoOferecido na retirada;
    // conflito real é testado com unidade já associada (Outra).
    assert_eq!(conflito.status.code(), Some(1));

    let previa = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--para",
        "DESTINO",
        "--para",
        "EXTRA",
    ]);
    assert!(
        previa.status.success(),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let pv: Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert!(pv["destino"].is_null());
    assert_eq!(pv["destinos"].as_array().map(Vec::len), Some(2));
    assert_eq!(pv["mudaria"], true);
    assert_eq!(pv["alterado"], false);

    let adicionar = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--para",
        "DESTINO",
        "--para",
        "EXTRA",
        "--para",
        "DESTINO",
        "--confirmar",
    ]);
    assert!(
        adicionar.status.success(),
        "{}",
        String::from_utf8_lossy(&adicionar.stderr)
    );
    let av: Value = serde_json::from_slice(&adicionar.stdout).unwrap();
    assert_eq!(av["alterado"], true);
    assert_eq!(av["destinos"].as_array().map(Vec::len), Some(2));

    let conflito_real = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--para",
        "DESTINO",
        "--retirar-para",
        "DESTINO",
    ]);
    assert_eq!(conflito_real.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&conflito_real.stderr).contains("DestinoConflitante"),
        "{}",
        String::from_utf8_lossy(&conflito_real.stderr)
    );

    let retirar = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--retirar-para",
        "DESTINO",
        "--retirar-para",
        "EXTRA",
        "--confirmar",
    ]);
    assert!(
        retirar.status.success(),
        "{}",
        String::from_utf8_lossy(&retirar.stderr)
    );
    let rv: Value = serde_json::from_slice(&retirar.stdout).unwrap();
    assert_eq!(rv["alterado"], true);
    assert!(rv["retirar"].is_null());
    assert_eq!(rv["retirar_destinos"].as_array().map(Vec::len), Some(2));

    parar.store(true, Ordering::SeqCst);
    let (db, instalacao, posts) = servidor.join().unwrap();
    assert_eq!(posts.len(), 2);
    let cad = iesei::bloco_destino_sintetico::ler(&db, &instalacao, "destino", "2195")
        .unwrap()
        .unwrap();
    assert_eq!(cad.destinos.len(), 2);
}

#[test]
fn alterar_grupo_atualiza_e_limpa_no_cadastro() {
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
        iesei::grupos_bloco::semear(
            &mut db,
            iesei::grupos_bloco::Escopo {
                instalacao: &instalacao,
                cenario: "destino",
                unidade: "ORIGEM",
            },
            &[iesei::grupos_bloco::Grupo {
                id: "11".into(),
                nome: "Contratos".into(),
            }],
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

    let definir = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--grupo",
        "Contratos",
        "--confirmar",
    ]);
    assert!(
        definir.status.success(),
        "{}",
        String::from_utf8_lossy(&definir.stderr)
    );
    let dv: Value = serde_json::from_slice(&definir.stdout).unwrap();
    assert_eq!(dv["mudaria"], true);
    assert_eq!(dv["alterado"], true);
    assert_eq!(dv["grupo"], "11");

    let limpar = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        "2195",
        "--grupo",
        "",
        "--confirmar",
    ]);
    assert!(
        limpar.status.success(),
        "{}",
        String::from_utf8_lossy(&limpar.stderr)
    );
    let lv: Value = serde_json::from_slice(&limpar.stdout).unwrap();
    assert_eq!(lv["mudaria"], true);
    assert_eq!(lv["alterado"], true);
    assert_eq!(lv["grupo_anterior"], "11");
    assert_eq!(lv["grupo"], "null");

    parar.store(true, Ordering::SeqCst);
    let (db, instalacao) = servidor.join().unwrap();
    let cad = iesei::bloco_destino_sintetico::ler(&db, &instalacao, "destino", "2195")
        .unwrap()
        .unwrap();
    assert_eq!(cad.grupo, "null");
}
