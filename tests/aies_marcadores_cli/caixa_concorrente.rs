//! A trava persiste durante a aplicação do filtro e sua restauração.
use super::*;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::Instant;

#[test]
fn consulta_concorrente_recusa_sem_pedido_e_primeira_restaura_filtro() {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let mut nome_lock = controle.as_os_str().to_owned();
    nome_lock.push(".lock");
    let arquivo_lock = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(nome_lock)
        .unwrap();

    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta_proxy = proxy.local_addr().unwrap().port();
    let sonda = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    sonda.set_nonblocking(true).unwrap();
    let porta_sonda = sonda.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let (aplicado, aguardar_aplicacao) = mpsc::channel();
    let (continuar, aguardar_continuacao) = mpsc::channel();
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));

    let parar_backend = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (mut banco, instalacao) = estado(false, false);
        preparar_caixa(&mut banco, &instalacao, "");
        while let Some(mut cliente) = aceitar(&backend, &parar_backend) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        banco
            .query_row(
                "SELECT id_marcador FROM sim_filtro_caixa_marcador
                 WHERE origem=?1 AND cenario=?2 AND unidade='TESTE'",
                [ORIGEM, CENARIO],
                |linha| linha.get::<_, String>(0),
            )
            .unwrap()
    });

    let parar_tunel = Arc::clone(&parar);
    let eventos_tunel = Arc::clone(&eventos);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut filtro_aplicado = false;
        while let Some(mut tcp) = aceitar(&proxy, &parar_tunel) {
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
            eventos_tunel.lock().unwrap().push(evento.clone());
            if evento == "POST procedimento_controlar" && !filtro_aplicado {
                // O anti-IES já aplicou o filtro; a CLI ainda não recebeu
                // a resposta e mantém a trava antes de iniciar a restauração.
                filtro_aplicado = true;
                aplicado.send(()).unwrap();
                aguardar_continuacao
                    .recv_timeout(Duration::from_secs(10))
                    .unwrap();
            }
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });

    let comando = |porta: u16, args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env("IES_SEM_INDICE", "1")
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        comando
    };

    let primeira = comando(
        porta_proxy,
        &["--json", "marcador", "listar-processos", "--id", "501"],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    aguardar_aplicacao
        .recv_timeout(Duration::from_secs(10))
        .unwrap();

    let mut segunda = comando(porta_sonda, &["unidade", "recebidos", "--pagina", "2"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let limite = Instant::now() + Duration::from_secs(5);
    let mut conectou = false;
    loop {
        if sonda.accept().is_ok() {
            conectou = true;
            break;
        }
        if segunda.try_wait().unwrap().is_some() || Instant::now() >= limite {
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    if conectou || Instant::now() >= limite {
        let _ = segunda.kill();
    }
    let segunda = segunda.wait_with_output().unwrap();
    continuar.send(()).unwrap();
    let primeira = primeira.wait_with_output().unwrap();
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let filtro_final = servidor.join().unwrap();
    drop(arquivo_lock);

    assert!(!conectou, "segunda consulta abriu uma conexão HTTP");
    assert_eq!(segunda.status.code(), Some(1));
    assert!(segunda.stdout.is_empty());
    assert!(String::from_utf8_lossy(&segunda.stderr).contains("ControleEmUsoPorOutroComando"));
    assert!(
        primeira.status.success(),
        "{}",
        String::from_utf8_lossy(&primeira.stderr)
    );
    let resultado: serde_json::Value = serde_json::from_slice(&primeira.stdout).unwrap();
    assert_eq!(resultado["marcador"]["id"], "501");
    assert_eq!(resultado["filtro_restaurado"], true);
    assert_eq!(filtro_final, "");
    assert_eq!(
        *eventos.lock().unwrap(),
        [
            "GET procedimento_controlar",
            "GET procedimento_controlar",
            "POST procedimento_controlar",
            "POST procedimento_controlar",
            "GET procedimento_controlar",
        ]
    );
}
