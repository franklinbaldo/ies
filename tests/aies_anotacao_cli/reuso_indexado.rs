use super::*;
use serde_json::Value;
use std::net::Shutdown;

fn executar_jornada(
    sem_indice: bool,
) -> (
    Value,
    Option<Value>,
    Value,
    Vec<String>,
    Option<String>,
    Option<Pasta>,
) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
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
    let sinal_backend = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = estado("");
        while let Some(mut cliente) = aceitar(&backend, &sinal_backend) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        processos::ler(&banco, &instalacao, CENARIO, "10")
            .unwrap()
            .unwrap()
            .anotacao_origem
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let sinal_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &sinal_proxy) {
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
            eventos_proxy.lock().unwrap().push(evento);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });

    let comando = |confirmar| {
        let mut args = vec![
            "--json",
            "processo",
            "anotar",
            NUP,
            "--texto",
            "Revisar minuta",
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .current_dir(&pasta.0)
            .args(args)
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
            .env_remove("IES_INDICE_FILE")
            .env_remove("IES_SEM_INDICE");
        if sem_indice {
            comando.env("IES_SEM_INDICE", "1");
        } else {
            comando.env(
                "IES_INDICE_FILE",
                pasta.0.join("indice").join("ies.sqlite3"),
            );
        }
        comando.output().unwrap()
    };
    let previa = comando(false);
    let previa_quente = (!sem_indice).then(|| comando(false));
    let confirmacao = comando(true);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let anotacao_final = servidor.join().unwrap();
    let eventos = eventos.lock().unwrap().clone();
    assert_eq!(
        previa.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    assert_eq!(
        confirmacao.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&confirmacao.stderr)
    );
    if let Some(quente) = &previa_quente {
        assert_eq!(
            quente.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&quente.stderr)
        );
    }
    let previa: Value = serde_json::from_slice(&previa.stdout).unwrap();
    let previa_quente =
        previa_quente.map(|saida| serde_json::from_slice(&saida.stdout).unwrap());
    let confirmacao: Value = serde_json::from_slice(&confirmacao.stdout).unwrap();
    (
        previa,
        previa_quente,
        confirmacao,
        eventos,
        anotacao_final,
        if sem_indice { None } else { Some(pasta) },
    )
}

fn validar_resultados(previa: &Value, confirmacao: &Value, anotacao: Option<&str>) {
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    assert_eq!(previa["unidade"], "TESTE");
    assert_eq!(confirmacao["confirmado"], true);
    assert_eq!(confirmacao["alterado"], true);
    assert_eq!(confirmacao["unidade"], "TESTE");
    assert_eq!(anotacao, Some("Revisar minuta"));
}

#[test]
fn bdd_anot_custo_compara_sem_indice_e_link_de_trabalho_aquecido() {
    let (
        previa_fria,
        previa_quente_sem_indice,
        confirmar_sem_indice,
        eventos_sem_indice,
        anotacao_sem_indice,
        _,
    ) = executar_jornada(true);
    assert!(previa_quente_sem_indice.is_none());
    validar_resultados(
        &previa_fria,
        &confirmar_sem_indice,
        anotacao_sem_indice.as_deref(),
    );
    let num_prev = previa_fria["requisicoes"].as_u64().unwrap() as usize;
    let num_confirmar = confirmar_sem_indice["requisicoes"].as_u64().unwrap() as usize;
    assert_eq!((num_prev, num_confirmar), (4, 6));
    assert_eq!(eventos_sem_indice.len(), num_prev + num_confirmar);
    assert_eq!(
        eventos_sem_indice[..num_prev],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET anotacao_registrar",
        ]
    );
    assert_eq!(
        eventos_sem_indice[num_prev..],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET anotacao_registrar",
            "POST anotacao_registrar",
            "GET anotacao_registrar",
        ]
    );

    let (
        previa_indexada,
        previa_quente_indexada,
        confirmar_indexado,
        eventos_indexados,
        anotacao_indexada,
        pasta,
    ) = executar_jornada(false);
    let previa_quente_indexada = previa_quente_indexada.unwrap();
    assert_eq!(previa_quente_indexada["confirmado"], false);
    assert_eq!(previa_quente_indexada["alterado"], false);
    assert_eq!(previa_quente_indexada["unidade"], "TESTE");
    validar_resultados(
        &previa_indexada,
        &confirmar_indexado,
        anotacao_indexada.as_deref(),
    );
    for campo in [
        "nup",
        "id_procedimento",
        "unidade",
        "texto",
        "anotacao_antes",
    ] {
        assert_eq!(
            previa_fria[campo], previa_indexada[campo],
            "prévia fria: {campo}"
        );
        assert_eq!(
            previa_indexada[campo], previa_quente_indexada[campo],
            "prévia quente: {campo}"
        );
        assert_eq!(
            confirmar_sem_indice[campo], confirmar_indexado[campo],
            "confirmação: {campo}"
        );
    }
    assert_eq!(
        (
            previa_indexada["requisicoes"].as_u64(),
            previa_quente_indexada["requisicoes"].as_u64(),
            confirmar_indexado["requisicoes"].as_u64()
        ),
        (Some(4), Some(3), Some(5))
    );
    assert_eq!(eventos_indexados.len(), 12);
    assert_eq!(
        eventos_indexados[..4],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET anotacao_registrar",
        ]
    );
    assert_eq!(
        eventos_indexados[4..7],
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET anotacao_registrar",
        ]
    );
    assert_eq!(
        eventos_indexados[7..],
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET anotacao_registrar",
            "POST anotacao_registrar",
            "GET anotacao_registrar",
        ]
    );

    let pasta = pasta.unwrap();
    let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
    let trabalho: i64 = banco
        .query_row(
            "SELECT count(*) FROM link_assinado WHERE origem=?1 AND unidade='110000001' \
             AND acao='procedimento_trabalhar' AND objeto='10'",
            [ORIGEM],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(trabalho, 1, "link de trabalho precisa estar guardado");
}
