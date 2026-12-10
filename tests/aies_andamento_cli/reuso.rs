//! A/B real da CLI: índice frio, link de trabalho aquecido e releitura direta.
use super::*;

struct CenarioCli<'a> {
    pasta: &'a Pasta,
    porta: u16,
    cert: &'a std::path::Path,
    controle: &'a std::path::Path,
    cookie: &'a std::path::Path,
    origem: &'a std::path::Path,
    indice: &'a std::path::Path,
}

fn cli(cenario: &CenarioCli<'_>, confirmar: bool) -> Output {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args([
            "--json",
            "--unidade",
            "TESTE",
            "processo",
            "andamento",
            NUP,
            "--texto",
            TEXTO,
        ])
        .env("IES_URL_CONTROLE_FILE", cenario.controle)
        .env("IES_COOKIE_FILE", cenario.cookie)
        .env("IES_ORIGEM_FILE", cenario.origem)
        .env("IES_INDICE_FILE", cenario.indice)
        .env("SSL_CERT_FILE", cenario.cert)
        .env("https_proxy", format!("http://127.0.0.1:{}", cenario.porta))
        .env("HOME", &cenario.pasta.0)
        .env_remove("IES_SEM_INDICE")
        .env("IES_TEST_ANDAMENTO_CACHE_DIAGNOSTICO", "1")
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE");
    if confirmar {
        comando.arg("--confirmar");
    }
    comando.output().unwrap()
}

fn json(saida: &Output) -> serde_json::Value {
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn cli_reusa_trabalho_e_link_do_historico_apos_post() {
    let pasta = Pasta::nova();
    let (cert, tls_id) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let indice = pasta.0.join("indice/ies.sqlite3");

    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal_backend = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = estado();
        while let Some(mut cliente) = aceitar(&backend, &sinal_backend) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        andamentos::ler(&banco, &instalacao, CENARIO, "10")
            .unwrap()
            .unwrap()
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let pedidos = Arc::clone(&eventos);
    let sinal_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        servir_tunel(
            &proxy,
            endereco,
            tls_id,
            &sinal_proxy,
            &pedidos,
            &AtomicBool::new(false),
            false,
        );
    });

    let cenario = CenarioCli {
        pasta: &pasta,
        porta,
        cert: &cert,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
        indice: &indice,
    };
    let fria = cli(&cenario, false);
    let apos_fria = eventos.lock().unwrap().len();
    let conexao = Connection::open(&indice).unwrap();
    let contagens: Vec<_> = [
        "procedimento_trabalhar",
        "procedimento_visualizar",
        "procedimento_consultar_historico",
        "procedimento_atualizar_andamento",
    ]
    .map(|acao| {
        (
            acao,
            conexao
                .query_row(
                    "SELECT COUNT(*) FROM link_assinado WHERE acao = ?1",
                    [acao],
                    |linha| linha.get::<_, i64>(0),
                )
                .unwrap(),
        )
    })
    .into();
    let json_fria = json(&fria);
    assert_eq!(
        contagens[3].1,
        1,
        "ofertas guardadas={contagens:?}; avisos de índice={:?}; diagnóstico={}",
        json_fria.get("avisos"),
        String::from_utf8_lossy(&fria.stderr)
    );
    let previa_aquecida = cli(&cenario, false);
    let apos_previa_aquecida = eventos.lock().unwrap().len();
    let confirmacao = cli(&cenario, true);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let persistido = servidor.join().unwrap();
    let eventos = eventos.lock().unwrap().clone();

    let frio = json_fria;
    let previa_quente = json(&previa_aquecida);
    let confirmado = json(&confirmacao);
    assert_eq!(frio["requisicoes"], 5);
    assert_eq!(
        previa_quente["requisicoes"],
        3,
        "trilha aquecida={:?}",
        &eventos[apos_fria..apos_previa_aquecida]
    );
    assert_eq!(confirmado["requisicoes"], 5);
    assert_eq!(confirmado["total_antes"], 1);
    assert_eq!(confirmado["total_depois"], 2);
    assert_eq!(confirmado["alterado"], true);
    assert_eq!(persistido.total_declarado, 2);
    assert_eq!(persistido.linhas[0].descricao, TEXTO);
    assert_eq!(persistido.linhas[1].descricao, "Andamento anterior");

    let segmento_frio = &eventos[..apos_fria];
    let segmento_previa = &eventos[apos_fria..apos_previa_aquecida];
    let segmento_confirmacao = &eventos[apos_previa_aquecida..];
    assert!(segmento_frio.contains(&"GET procedimento_controlar".into()));
    assert!(segmento_previa.contains(&"GET procedimento_trabalhar".into()));
    assert!(!segmento_previa.contains(&"GET procedimento_visualizar".into()));
    assert_eq!(
        segmento_previa
            .iter()
            .filter(|evento| *evento == "GET procedimento_consultar_historico")
            .count(),
        1
    );
    assert!(!segmento_previa.contains(&"GET procedimento_controlar".into()));
    assert!(!segmento_previa.contains(&"POST protocolo_pesquisa_rapida".into()));
    assert!(segmento_confirmacao.contains(&"GET procedimento_trabalhar".into()));
    assert!(!segmento_confirmacao.contains(&"GET procedimento_visualizar".into()));
    assert_eq!(
        segmento_confirmacao
            .iter()
            .filter(|evento| *evento == "GET procedimento_consultar_historico")
            .count(),
        2
    );
    let post = segmento_confirmacao
        .iter()
        .position(|evento| evento == "POST procedimento_atualizar_andamento")
        .expect("um POST mutador");
    assert_eq!(
        segmento_confirmacao
            .iter()
            .filter(|evento| *evento == "POST procedimento_atualizar_andamento")
            .count(),
        1
    );
    assert_eq!(
        segmento_confirmacao.get(post + 1).map(String::as_str),
        Some("GET procedimento_consultar_historico")
    );
    assert!(!segmento_confirmacao[post + 1..].contains(&"GET procedimento_trabalhar".into()));
}
