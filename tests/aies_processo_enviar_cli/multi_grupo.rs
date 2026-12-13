//! Envio com múltiplos grupos (--grupo repetível) contra o anti-IES.
use super::*;

fn encaminhar_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    pedido: Vec<u8>,
) -> Vec<u8> {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut cliente = TcpStream::connect(escuta.local_addr().unwrap()).unwrap();
    let (mut servidor, _) = escuta.accept().unwrap();
    cliente
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    servidor
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    thread::scope(|escopo| {
        let coleta = escopo.spawn(move || {
            cliente.write_all(&pedido).unwrap();
            cliente.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            cliente.read_to_end(&mut resposta).unwrap();
            resposta
        });
        atender_http(&mut servidor, Some((banco, instalacao, CENARIO))).unwrap();
        drop(servidor);
        coleta.join().unwrap()
    })
}

#[test]
fn multiplos_grupos_unem_e_deduplicam_membros_em_um_unico_post() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=SINTETICO");
    let origem = pasta.privado("origem", ORIGEM);
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let trilha = Arc::clone(&pedidos);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = preparar_banco(None);
        let escopo = iesei::grupos_envio::Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: "ORIGEM",
        };
        let m2 = iesei::grupos_envio::Membro {
            id: "2".into(),
            nome: "DESTINO - Unidade de teste".into(),
        };
        let m3 = iesei::grupos_envio::Membro {
            id: "3".into(),
            nome: "ARQUIVO - Unidade de teste".into(),
        };
        iesei::grupos_envio::semear(&banco, escopo, &[m2.clone(), m3.clone()]).unwrap();
        let g1 = iesei::grupos_envio::criar(&banco, escopo, "G1", "", &[m2.clone()]).unwrap();
        let g2 = iesei::grupos_envio::criar(&banco, escopo, "G2", "", &[m2, m3]).unwrap();
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&escuta, &sinal) {
            let connect = cabecalho(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, acao) = pedido(&mut canal);
            trilha.lock().unwrap().push(format!("{metodo} {acao}"));
            let resposta = encaminhar_grupo(&banco, &instalacao, bytes);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        (
            g1,
            g2,
            processos::ler(&banco, &instalacao, CENARIO, "10")
                .unwrap()
                .unwrap(),
        )
    });

    let cli = BancadaCli {
        pasta: &pasta,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
        cert: &cert,
        porta,
        ensaio_local: false,
    };
    let previa = cli.executar(
        &[
            "--json",
            "processo",
            "enviar",
            NUP,
            "--grupo",
            "1",
            "--grupo",
            "2",
        ],
        false,
    );
    assert!(
        previa.status.success(),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let pv = json(&previa);
    assert_eq!(pv["confirmado"], false);
    assert_eq!(pv["grupo_ids"], serde_json::json!(["1", "2"]));
    assert!(pv.get("grupo_id").is_none());
    assert_eq!(
        pv["depois_esperado"],
        serde_json::json!(["DESTINO", "ARQUIVO"])
    );

    let confirmacao = cli.executar(
        &[
            "--json",
            "processo",
            "enviar",
            NUP,
            "--grupo",
            "1",
            "--grupo",
            "2",
            "--manter-aberto",
            "--confirmar",
        ],
        false,
    );
    parar.store(true, Ordering::SeqCst);
    let (g1_id, g2_id, depois) = servidor.join().unwrap();
    assert!(
        confirmacao.status.success(),
        "{}",
        String::from_utf8_lossy(&confirmacao.stderr)
    );
    let cv = json(&confirmacao);
    assert_eq!(cv["confirmado"], true);
    assert_eq!(cv["alterado"], true);
    assert_eq!(cv["grupo_ids"], serde_json::json!([g1_id, g2_id]));
    assert_eq!(
        cv["depois"],
        serde_json::json!(["ORIGEM", "DESTINO", "ARQUIVO"])
    );
    assert_eq!(depois.aberto_em, ["ORIGEM", "DESTINO", "ARQUIVO"]);
    let trilha = pedidos.lock().unwrap();
    assert_eq!(
        trilha
            .iter()
            .filter(|p| *p == "POST procedimento_enviar")
            .count(),
        1,
        "{trilha:?}"
    );
}
