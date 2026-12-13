use super::*;

fn rodar_cli(
    args: &[&str],
    pasta: &Pasta,
    controle: &std::path::Path,
    cookie: &std::path::Path,
    origem: &std::path::Path,
    cert: &std::path::Path,
    porta: u16,
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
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
        .unwrap()
}

#[test]
fn bdd_anot_05_prioridade_e_atualizacao_com_releitura() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let chave = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{chave}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = estado("");
        while let Some(mut cliente) = aceitar(&backend, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let p = processos::ler(&banco, &instalacao, CENARIO, "10")
            .unwrap()
            .unwrap();
        let prio = processos::prioridade_anotacao(&banco, &instalacao, CENARIO, "10").unwrap();
        (p.anotacao_origem, prio)
    });
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let pedidos = Arc::clone(&trilha);
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (req, evento) = pedido_http(&mut canal);
            let mut destino = TcpStream::connect(endereco).unwrap();
            destino.write_all(&req).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            pedidos.lock().unwrap().push(evento);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });

    // 1. Registrar com --prioridade --confirmar
    let out1 = rodar_cli(
        &[
            "--json",
            "processo",
            "anotar",
            NUP,
            "--texto",
            "Urgente",
            "--prioridade",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(out1.status.success(), "{out1:?}");
    let j1: serde_json::Value = serde_json::from_slice(&out1.stdout).unwrap();
    assert_eq!(j1["texto"], "Urgente");
    assert_eq!(j1["prioridade"], true);
    assert_eq!(j1["prioridade_antes"], false);
    assert_eq!(j1["alterado"], true);

    // 2. Consultar mostra prioridade: true
    let out2 = rodar_cli(
        &["--json", "processo", "anotar", NUP],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(out2.status.success(), "{out2:?}");
    let j2: serde_json::Value = serde_json::from_slice(&out2.stdout).unwrap();
    assert_eq!(j2["anotacao"], "Urgente");
    assert_eq!(j2["prioridade"], true);

    // 3. Tentar novo --texto sem --alterar recusa com AnotacaoJaPresente sem POST
    let posts_antes = trilha
        .lock()
        .unwrap()
        .iter()
        .filter(|e| *e == "POST anotacao_registrar")
        .count();
    let out3 = rodar_cli(
        &[
            "--json",
            "processo",
            "anotar",
            NUP,
            "--texto",
            "Sobrescrever",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    falha(&out3, "AnotacaoJaPresente");
    assert_eq!(
        trilha
            .lock()
            .unwrap()
            .iter()
            .filter(|e| *e == "POST anotacao_registrar")
            .count(),
        posts_antes
    );

    // 4. Atualizar texto + --sem-prioridade + --alterar
    let out4 = rodar_cli(
        &[
            "--json",
            "processo",
            "anotar",
            NUP,
            "--texto",
            "Normal agora",
            "--sem-prioridade",
            "--alterar",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(out4.status.success(), "{out4:?}");
    let j4: serde_json::Value = serde_json::from_slice(&out4.stdout).unwrap();
    assert_eq!(j4["texto"], "Normal agora");
    assert_eq!(j4["prioridade"], false);
    assert_eq!(j4["prioridade_antes"], true);
    assert_eq!(j4["alterado"], true);

    // 5. Marcar prioridade mantendo o texto atual
    let out5 = rodar_cli(
        &[
            "--json",
            "processo",
            "anotar",
            NUP,
            "--prioridade",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(out5.status.success(), "{out5:?}");
    let j5: serde_json::Value = serde_json::from_slice(&out5.stdout).unwrap();
    assert_eq!(j5["texto"], "Normal agora");
    assert_eq!(j5["prioridade"], true);
    assert_eq!(j5["prioridade_antes"], false);
    assert_eq!(j5["alterado"], true);

    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let (texto_final, prio_final) = servidor.join().unwrap();
    assert_eq!(texto_final.as_deref(), Some("Normal agora"));
    assert!(prio_final);
}
