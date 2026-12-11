use super::*;

pub(super) fn executar_comando_na_pasta_com_indice(
    pasta: &Pasta,
    comando: Comando,
    estado: EstadoInicial,
    confirmar: bool,
    resposta_na_releitura: RespostaDeReleitura,
    modo_humano: bool,
    indice_ligado: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    let (certificado, identidade_tls) = identidade(&pasta.0, "sei.treinamento.unb.br");
    let _origem = pasta.privado("origem", ORIGEM);
    let hash_chave = ["infra", "hash"].join("_");
    let indice_grupos = comando.args.first() == Some(&"__indice_grupos");
    let contexto_da_unidade =
        if indice_grupos || comando.args == ["unidade", "listar-acompanhamentos"] {
            "&infra_sistema=100000100&infra_unidade_atual=110000001"
        } else {
            ""
        };
    let _url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{contexto_da_unidade}&{hash_chave}={}",
            "a".repeat(64)
        ),
    );
    let _cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let endereco = escuta.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (db, origem) = banco(estado);
        while let Some(mut canal) = aceitar(&escuta, &parar_servidor) {
            atender_http(&mut canal, Some((&db, &origem, CENARIO))).unwrap();
        }
        acompanhamentos::ler(&db, &origem, CENARIO, "10", "TESTE").unwrap()
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut post_recebido = false;
        let mut leitura_interceptada = false;
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            let (connect, _) = ler_pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.treinamento.unb.br:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, evento) = ler_pedido(&mut canal);
            let releitura_grupo_criado = comando.post == "POST grupo_acompanhamento_cadastrar"
                && evento == "GET grupo_acompanhamento_listar";
            let interceptar = resposta_na_releitura != RespostaDeReleitura::Normal
                && resposta_na_releitura != RespostaDeReleitura::Post503DepoisDoEfeito
                && !leitura_interceptada
                && ((post_recebido
                    && (evento == "GET acompanhamento_gerenciar" || releitura_grupo_criado))
                    || (comando.post.is_empty() && evento == "GET grupo_acompanhamento_listar")
                    || (comando.args == ["unidade", "listar-acompanhamentos"]
                        && evento == "GET acompanhamento_listar"));
            if interceptar {
                leitura_interceptada = true;
                eventos_proxy.lock().unwrap().push(evento);
                canal
                    .write_all(resposta_injetada(resposta_na_releitura))
                    .unwrap();
                canal.flush().unwrap();
                continue;
            }
            if evento == comando.post {
                post_recebido = true;
            }
            let mut backend = TcpStream::connect(endereco).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            if evento == comando.post
                && resposta_na_releitura == RespostaDeReleitura::Post503DepoisDoEfeito
            {
                canal
                    .write_all(resposta_injetada(resposta_na_releitura))
                    .unwrap();
            } else {
                canal.write_all(&resposta).unwrap();
            }
            eventos_proxy.lock().unwrap().push(evento);
            canal.flush().unwrap();
        }
    });
    let mut args = vec!["--json"];
    args.extend(
        comando
            .args
            .iter()
            .skip(usize::from(indice_grupos))
            .copied(),
    );
    if confirmar {
        args.push("--confirmar");
    }
    if modo_humano {
        args.remove(0); // --json: exercitar a saída humana do mesmo BDD.
    }
    let saida = executar_cli_com_indice(pasta, porta, &certificado, &args, indice_ligado);
    let verificacao = confirmar.then(|| {
        executar_cli_com_indice(
            pasta,
            porta,
            &certificado,
            &args[..args.len() - 1],
            indice_ligado,
        )
    });
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let resultado = servidor.join().unwrap();
    (
        saida,
        eventos.lock().unwrap().clone(),
        resultado,
        verificacao,
    )
}

pub(super) fn executar_cli_com_indice(
    pasta: &Pasta,
    porta: u16,
    cert: &std::path::Path,
    args: &[&str],
    indice_ligado: bool,
) -> Output {
    let origem = pasta.0.join("origem");
    let url = pasta.0.join("url");
    let cookie = pasta.0.join("cookie");
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(args)
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env(
            "IES_INDICE_FILE",
            pasta.0.join("perfil-indice").join("ies.sqlite3"),
        )
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_SEM_INDICE");
    if !indice_ligado {
        comando.env("IES_SEM_INDICE", "1");
    }
    comando.output().unwrap()
}
