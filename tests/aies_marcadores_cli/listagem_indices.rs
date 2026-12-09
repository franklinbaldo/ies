//! Cold, warm e fallback da listagem de marcadores pela CLI real.
use super::*;
use std::path::Path;

fn catalogo_com_unidade(unidade: &str) -> String {
    let filtro = "<form id='frmMarcadorLista'>\
        <input type='hidden' id='hdnMarcadoresFiltro' name='hdnMarcadoresFiltro' value='S'>\
        </form>";
    catalogo_unidade::catalogo(Some(unidade), "1 registro")
        .replace("<html><body>", &format!("<html><body>{filtro}"))
}

fn executar_com_indice(
    pasta: &Pasta,
    arquivos: [&Path; 4],
    porta_proxy: u16,
    argumentos: &[&str],
    indice: &Path,
    sem_indice: bool,
) -> Output {
    let [controle, cookie, origem, cert] = arquivos;
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(argumentos)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_INDICE_FILE", indice)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta_proxy}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE");
    if sem_indice {
        comando.env("IES_SEM_INDICE", "1");
    } else {
        comando.env_remove("IES_SEM_INDICE");
    }
    comando.output().unwrap()
}

#[test]
fn cli_marcadores_conta_frio_quente_e_fallback_sem_perder_unidade() {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut pedidos = Vec::new();
        let mut leituras_de_marcadores = 0;
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (_, evento) = pedido_http(&mut canal);
            let html = match evento.as_str() {
                "GET procedimento_controlar" => catalogo_unidade::controle(),
                "GET marcador_listar" => {
                    leituras_de_marcadores += 1;
                    if leituras_de_marcadores == 3 {
                        catalogo_com_unidade("OUTRA")
                    } else {
                        catalogo_com_unidade("TESTE")
                    }
                }
                _ => panic!("pedido inesperado: {evento}"),
            };
            pedidos.push(evento);
            write!(
                canal,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}",
                html.len()
            )
            .unwrap();
            canal.flush().unwrap();
        }
        pedidos
    });
    let arquivos = [
        controle.as_path(),
        cookie.as_path(),
        origem.as_path(),
        cert.as_path(),
    ];
    let caminho_indice = pasta.0.join("indice").join("marcadores.sqlite3");
    let frio = executar_com_indice(
        &pasta,
        arquivos,
        porta,
        &["--json", "--unidade", "TESTE", "marcador", "listar"],
        &caminho_indice,
        false,
    );
    let banco = Connection::open(&caminho_indice).unwrap();
    let links_marcador: i64 = banco
        .query_row(
            "SELECT COUNT(*) FROM link_assinado WHERE acao = ?1 AND unidade = ?2 AND objeto = ?3",
            ["marcador_listar", "110000001", "TESTE"],
            |linha| linha.get(0),
        )
        .unwrap();
    let unidades_observadas: i64 = banco
        .query_row(
            "SELECT COUNT(*) FROM controle_unidade WHERE unidade_exibida = ?1",
            ["TESTE"],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(
        (links_marcador, unidades_observadas),
        (1, 1),
        "o Controle frio precisa semear a oferta e a unidade no SQLite privado"
    );
    drop(banco);

    let quente = executar_com_indice(
        &pasta,
        arquivos,
        porta,
        &["--json", "--unidade", "TESTE", "marcador", "listar"],
        &caminho_indice,
        false,
    );
    let fallback = executar_com_indice(
        &pasta,
        arquivos,
        porta,
        &["--json", "--unidade", "TESTE", "marcador", "listar"],
        &caminho_indice,
        false,
    );
    parar.store(true, Ordering::SeqCst);
    let pedidos = tunel.join().unwrap();

    assert_eq!(frio.status.code(), Some(0), "{:?}", frio.stderr);
    assert_eq!(quente.status.code(), Some(0), "{:?}", quente.stderr);
    assert_eq!(
        fallback.status.code(),
        Some(0),
        "stderr={:?}; requests={pedidos:?}",
        fallback.stderr
    );
    let frio: serde_json::Value = serde_json::from_slice(&frio.stdout).unwrap();
    let quente: serde_json::Value = serde_json::from_slice(&quente.stdout).unwrap();
    let fallback: serde_json::Value = serde_json::from_slice(&fallback.stdout).unwrap();
    assert_eq!(frio["requisicoes"], 2);
    assert_eq!(quente["requisicoes"], 1);
    assert_eq!(fallback["requisicoes"], 3);
    for chave in [
        "unidade",
        "estado",
        "itens",
        "total_declarado",
        "total_observado",
        "escopo_total",
        "faixa_observada",
    ] {
        assert_eq!(frio[&chave], quente[&chave], "frio/quente: {chave}");
        assert_eq!(frio[&chave], fallback[&chave], "frio/fallback: {chave}");
    }
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET marcador_listar",
            "GET marcador_listar",
            "GET marcador_listar",
            "GET procedimento_controlar",
            "GET marcador_listar",
        ]
    );
}
