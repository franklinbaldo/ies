fn executar_caso(caso: Caso) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    // Mesmo host fictício, base distinta: não autoriza escrita sintética.
    // O proxy local continua instalado para interceptar qualquer tentativa.
    let base = if matches!(caso, Caso::OrigemNaoSintetica) {
        "https://sei.test/treinamento/sei"
    } else {
        ORIGEM
    };
    let origem = pasta.privado("origem", base);
    let controle = pasta.privado(
        "url",
        &format!("{base}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        servir(
            &escuta,
            &sinal,
            &TlsAcceptor::new(identidade_tls).unwrap(),
            caso,
        )
    });
    let unidade = if matches!(caso, Caso::OrigemErrada) {
        "ERRADA"
    } else {
        "ORIGEM"
    };
    let mut args = vec!["--json", "--unidade", unidade, "bloco", "alterar", "2195"];
    if !matches!(caso, Caso::SemPara) {
        args.extend(["--para", "DESTINO"]);
    }
    if confirmar(caso) {
        args.push("--confirmar");
    }
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .output();
    parar.store(true, Ordering::SeqCst);
    let saida = saida.unwrap();
    if matches!(caso, Caso::Confirmar) && !saida.status.success() {
        eprintln!(
            "nominal: exit={:?}; stderr={}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let (eventos, antes, depois, sem_escrita_sql) = servidor.join().unwrap();
    if matches!(caso, Caso::Confirmar) && !saida.status.success() {
        confirmacao::conferir_red_causal(&saida, &eventos, &antes, &depois, sem_escrita_sql);
        panic!("RED_CAUSAL: confirmação nominal ainda não implementada");
    }
    conferir_trilha_e_estado(caso, &eventos, &antes, &depois);
    conferir_saida(caso, &saida);
}
