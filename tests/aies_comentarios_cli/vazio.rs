use super::*;

fn subir_banco_vazio(backend: TcpListener, stop: Arc<AtomicBool>) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        banco_cassettes::guardar(
            &mut banco,
            CENARIO,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: TabelaObservada::<Linha>::nova(
                    Some(1),
                    FaixaObservada::nova(1, 1),
                    vec![Linha {
                        id: "10".into(),
                        numero: NUP.into(),
                        visualizado: false,
                        sigiloso: false,
                    }],
                )
                .unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        processos::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &ProcessoSimulado {
                id: "10".into(),
                numero: NUP.into(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec!["TESTE".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        comentarios::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            "10",
            &Observacao {
                visao: Visao::Processo,
                total_declarado: 0,
                itens: vec![],
            },
        )
        .unwrap();
        while let Some(mut cliente) = aceitar(&backend, &stop) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    })
}

fn json_ok(
    pasta: &Pasta,
    cert: &std::path::Path,
    proxy_port: u16,
    args: &[&str],
) -> serde_json::Value {
    let controle = pasta.0.join("url");
    let cookie = pasta.0.join("cookie");
    let origem = pasta.0.join("origem");
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", &controle)
        .env("IES_COOKIE_FILE", &cookie)
        .env("IES_ORIGEM_FILE", &origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{proxy_port}"))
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
    assert_eq!(saida.status.code(), Some(0), "{:?}", saida.stderr);
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn primeiro_comentario_em_processo_vazio_e_leitura_antes_e_depois() {
    let pasta = Pasta::nova();
    let (cert, tls_id) = identidade(&pasta.0, "sei.test");
    pasta.privado("origem", ORIGEM);
    pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let proxy_port = proxy.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let servidor = subir_banco_vazio(backend, Arc::clone(&stop));
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let vistos = Arc::clone(&eventos);
    let stopped = Arc::clone(&stop);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut estado = TunelEstado {
            post_realizado: false,
            leitura_interrompida: false,
        };
        while let Some(tcp) = aceitar(&proxy, &stopped) {
            atender_conexao_tunel(
                tcp,
                &tls,
                backend_addr,
                &vistos,
                Modo::Confirmar,
                &mut estado,
            );
        }
    });
    let j_vazia = json_ok(
        &pasta,
        &cert,
        proxy_port,
        &["--json", "processo", "comentarios", NUP],
    );
    let j_previa = json_ok(
        &pasta,
        &cert,
        proxy_port,
        &[
            "--json",
            "processo",
            "comentar",
            NUP,
            "--texto",
            "Primeiro comentário",
        ],
    );
    let j_conf = json_ok(
        &pasta,
        &cert,
        proxy_port,
        &[
            "--json",
            "processo",
            "comentar",
            NUP,
            "--texto",
            "Primeiro comentário",
            "--confirmar",
        ],
    );
    let j_depois = json_ok(
        &pasta,
        &cert,
        proxy_port,
        &["--json", "processo", "comentarios", NUP],
    );
    stop.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    servidor.join().unwrap();

    assert_eq!(j_vazia["total"], 0);
    assert_eq!(j_vazia["comentarios"], serde_json::json!([]));
    assert_eq!(j_vazia["lista_completa"], true);
    assert_eq!(j_previa["confirmado"], false);
    assert_eq!(j_previa["alterado"], false);
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["alterado"], true);
    assert_eq!(j_depois["total"], 1);
    assert_eq!(j_depois["comentarios"][0]["texto"], "Primeiro comentário");

    let eventos = eventos.lock().unwrap();
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "POST comentario_cadastrar")
            .count(),
        1,
        "exatamente um POST mutador: {eventos:?}"
    );
}
