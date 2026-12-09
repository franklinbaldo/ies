fn executar_caso(caso: Caso) {
    executar_com_indice(caso, false);
}

#[test]
fn oferta_da_lista_reduz_a_previa_e_as_duas_leituras_da_confirmacao() {
    executar_com_indice(Caso::Novo, true);
    executar_com_indice(Caso::Confirmar, true);
}

fn executar_com_indice(caso: Caso, aquecer: bool) {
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
    let escopo = if aquecer { "&infra_sistema=100000100&infra_unidade_atual=110000001" } else { "" };
    let controle = pasta.privado(
        "url",
        &format!("{base}/controlador.php?acao=procedimento_controlar{escopo}&infra_hash={HASH}"),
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
    let rodar = |args: &[&str]| {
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
            .env("IES_INDICE_FILE", pasta.0.join("indice").join("ies.sqlite3"))
            .env("IES_SEM_INDICE", if aquecer { "0" } else { "1" })
            .output()
            .unwrap()
    };
    if aquecer {
        let listagem = rodar(&["--json", "--unidade", unidade, "bloco", "listar", "--tipo", "assinatura"]);
        assert!(listagem.status.success(), "{}", String::from_utf8_lossy(&listagem.stderr));
        let valor: Value = serde_json::from_slice(&listagem.stdout).unwrap();
        assert_eq!(valor["requisicoes"], 2);
    }
    let saida = rodar(&args);
    parar.store(true, Ordering::SeqCst);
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
    if matches!(caso, Caso::Novo | Caso::Confirmar) {
        conferir_orcamento(caso, aquecer, &eventos);
    }
}

fn conferir_orcamento(caso: Caso, aquecer: bool, eventos: &[String]) {
    const CONTROLE: &str = "GET /sei/controlador.php acao=procedimento_controlar";
    const LISTA: &str = "GET /sei/controlador.php acao=bloco_assinatura_listar";
    const CADASTRO: &str = "GET /sei/controlador.php acao=bloco_assinatura_alterar";
    const DETALHE: &str = "GET /sei/controlador.php acao=rel_bloco_protocolo_listar";
    const CONSULTA: &str = "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras";
    const ALTERAR: &str = "POST /sei/controlador.php acao=bloco_assinatura_alterar";
    if aquecer {
        assert_eq!(eventos[..2], [CONTROLE, LISTA]);
    }
    let eventos = &eventos[if aquecer { 2 } else { 0 }..];
    let esperados: &[&str] = match (caso, aquecer) {
        (Caso::Novo, false) => &[CONTROLE, LISTA, CADASTRO, CONSULTA],
        (Caso::Novo, true) => &[LISTA, CADASTRO, CONSULTA],
        (Caso::Confirmar, false) => &[CONTROLE, LISTA, CADASTRO, CONSULTA, DETALHE, ALTERAR, CONTROLE, LISTA, CADASTRO, DETALHE],
        (Caso::Confirmar, true) => &[LISTA, CADASTRO, CONSULTA, DETALHE, ALTERAR, LISTA, CADASTRO, DETALHE],
        _ => unreachable!(),
    };
    assert_eq!(eventos, esperados);
}
