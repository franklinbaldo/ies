//! CLI real com a vista S/N persistente do anti-IES.
use super::*;

struct Passo {
    evento: String,
    filtro_postado: Option<String>,
    vista: Option<&'static str>,
    aviso_zero: bool,
    tabela: bool,
}

fn observar(evento: String, pedido: &[u8], resposta: &[u8]) -> Passo {
    assert!(resposta.starts_with(b"HTTP/1.1 200 "));
    let filtro_postado = if evento == "POST marcador_listar" {
        let inicio = pedido.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
        form_urlencoded::parse(&pedido[inicio..])
            .find_map(|(nome, valor)| (nome == "hdnMarcadoresFiltro").then(|| valor.into_owned()))
    } else {
        None
    };
    let html = String::from_utf8_lossy(resposta);
    let vista = ["S", "N"]
        .into_iter()
        .find(|filtro| html.contains(&format!("name='hdnMarcadoresFiltro' value='{filtro}'")));
    Passo {
        evento,
        filtro_postado,
        vista,
        aviso_zero: html.contains(
            "<label class='infraLabelTabelaNenhumRegistro'>Nenhum registro encontrado.</label>",
        ),
        tabela: html.contains("<table summary='Tabela de Marcadores"),
    }
}

#[test]
fn troca_para_inativos_vazios_usa_zero_do_post_e_restaura_ativos() {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = estado(false, true);
        semear(&banco);
        banco
            .execute(
                "INSERT INTO marcador_catalogo_vista VALUES (?1,?2,'TESTE','S')",
                [ORIGEM, CENARIO],
            )
            .unwrap();
        let anterior = foto(&banco);
        while let Some(mut cliente) = aceitar(&backend, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        assert_eq!(foto(&banco), anterior);
        let vista: String = banco
            .query_row(
                "SELECT filtro FROM marcador_catalogo_vista WHERE origem=?1 AND cenario=?2 AND unidade='TESTE'",
                [ORIGEM, CENARIO],
                |linha| linha.get(0),
            )
            .unwrap();
        assert_eq!(vista, "S");
    });
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut passos = Vec::new();
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, evento) = pedido_http(&mut canal);
            let mut destino = TcpStream::connect(endereco).unwrap();
            destino.write_all(&pedido).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            passos.push(observar(evento, &pedido, &resposta));
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        passos
    });
    let saida = executar_cli(
        &pasta,
        [&controle, &cookie, &origem, &cert],
        porta,
        &["--json", "marcador", "listar", "--inativos"],
    );
    parar.store(true, Ordering::SeqCst);
    let passos = tunel.join().unwrap();
    servidor.join().unwrap();

    let observado: Vec<_> = passos
        .iter()
        .map(|p| {
            (
                p.evento.as_str(),
                p.filtro_postado.as_deref(),
                p.vista,
                p.aviso_zero,
                p.tabela,
            )
        })
        .collect();
    assert_eq!(
        observado,
        [
            ("GET procedimento_controlar", None, None, false, false),
            ("GET marcador_listar", None, Some("S"), false, true),
            ("POST marcador_listar", Some("N"), Some("N"), true, false),
            ("GET marcador_listar", None, Some("N"), false, false),
            ("POST marcador_listar", Some("S"), Some("S"), false, true),
            ("GET marcador_listar", None, Some("S"), false, true),
        ]
    );
    assert_eq!(saida.status.code(), Some(0), "{:?}", saida.stderr);
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["requisicoes"], 6);
    assert_eq!(json["estado"], "inativo");
    assert_eq!(json["escopo_total"], "vista_filtrada");
    assert_eq!(json["total_declarado"], 0);
    assert_eq!(json["total_observado"], 0);
    assert_eq!(json["itens"], serde_json::json!([]));
    assert!(json.get("faixa_observada").is_none());
}
