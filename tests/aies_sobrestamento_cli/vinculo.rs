use super::*;

#[test]
fn bdd_269_04_sobrestar_vinculado_e_retomar_com_releitura() {
    const NUP_DEST: &str = "00001.000002/2026-02";
    let pasta = Pasta::nova();
    let (cert, tls_id) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let hash_chave = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{hash_chave}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta_proxy = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (mut banco, instalacao) = estado(false);
        processos::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &ProcessoSimulado {
                id: "20".into(),
                numero: NUP_DEST.into(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec!["TESTE".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        while let Some(mut cliente) = aceitar(&backend, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        (
            sobrestamentos::consultar(&banco, &instalacao, CENARIO, "10").unwrap(),
            sobrestamentos::consultar_vinculo(&banco, &instalacao, CENARIO, "10").unwrap(),
        )
    });
    let trilha = Arc::new(Mutex::new(Vec::<String>::new()));
    let pedidos = Arc::clone(&trilha);
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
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
    let arquivos = [
        controle.as_path(),
        cookie.as_path(),
        origem.as_path(),
        cert.as_path(),
    ];
    let previa = executar_cli(
        &pasta,
        arquivos,
        porta_proxy,
        &[
            "--json",
            "processo",
            "sobrestar",
            NUP,
            "--unidade",
            "TESTE",
            "--motivo",
            "Aguardando vinculado",
            "--vincular",
            NUP_DEST,
        ],
        IndiceDeTeste::Desligado,
    );
    assert!(
        previa.status.success(),
        "previa stderr={}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let v_prev: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(v_prev["confirmado"], false);
    assert_eq!(v_prev["vinculado"]["id_procedimento"], "20");
    assert_eq!(v_prev["vinculado"]["nup"], NUP_DEST);

    let conf = executar_cli(
        &pasta,
        arquivos,
        porta_proxy,
        &[
            "--json",
            "processo",
            "sobrestar",
            NUP,
            "--unidade",
            "TESTE",
            "--motivo",
            "Aguardando vinculado",
            "--vincular",
            NUP_DEST,
            "--confirmar",
        ],
        IndiceDeTeste::Desligado,
    );
    assert!(
        conf.status.success(),
        "conf stderr={}",
        String::from_utf8_lossy(&conf.stderr)
    );
    let v_conf: serde_json::Value = serde_json::from_slice(&conf.stdout).unwrap();
    assert_eq!(v_conf["confirmado"], true);
    assert_eq!(v_conf["vinculado"]["id_procedimento"], "20");

    let lista = executar_cli(
        &pasta,
        arquivos,
        porta_proxy,
        &["--json", "--unidade", "TESTE", "unidade", "sobrestados"],
        IndiceDeTeste::Desligado,
    );
    assert!(
        lista.status.success(),
        "sobrestados stderr={}",
        String::from_utf8_lossy(&lista.stderr)
    );
    let v_lista: serde_json::Value = serde_json::from_slice(&lista.stdout).unwrap();
    assert_eq!(v_lista["sobrestados"][0]["id"], "10");
    assert_eq!(v_lista["sobrestados"][0]["vinculacao"]["id"], "20");
    assert_eq!(v_lista["sobrestados"][0]["vinculacao"]["numero"], NUP_DEST);

    let retomado = executar_cli(
        &pasta,
        arquivos,
        porta_proxy,
        &[
            "--json",
            "processo",
            "retomar",
            NUP,
            "--unidade",
            "TESTE",
            "--confirmar",
        ],
        IndiceDeTeste::Desligado,
    );
    assert!(
        retomado.status.success(),
        "retomar stderr={}",
        String::from_utf8_lossy(&retomado.stderr)
    );

    parar.store(true, Ordering::SeqCst);
    let (sob_final, vinc_final) = servidor.join().unwrap();
    tunel.join().unwrap();
    assert_eq!(sob_final, None);
    assert_eq!(vinc_final, None);
    let pedidos = trilha.lock().unwrap();
    assert!(
        pedidos
            .iter()
            .any(|p| p == "GET procedimento_sobrestado_listar")
    );
}
