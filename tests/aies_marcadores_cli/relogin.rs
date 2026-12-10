//! A sessão expira antes da lista; o Controle obtido no relogin publica a oferta.
use super::*;
use std::process::Stdio;

const LOGIN: &str = "<!doctype html><html><head><script>document.getElementById('hdnAcao').value = acao;</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input name='txtUsuario'><input name='pwdSenha'><select name='selOrgao'><option value='TESTE'>TESTE</option></select><input type='hidden' name='hdnAcao' value='1'><button type='submit' name='Acessar'>Acessar</button></form></body></html>";

fn responder(canal: &mut impl Write, status: &str, cabecalhos: &[&str], corpo: &str) {
    write!(canal, "HTTP/1.1 {status}\r\n").unwrap();
    for cabecalho in cabecalhos {
        write!(canal, "{cabecalho}\r\n").unwrap();
    }
    write!(
        canal,
        "Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
    .unwrap();
}

fn controle() -> String {
    catalogo_unidade::controle()
}

fn catalogo() -> String {
    let filtro = "<form id='frmMarcadorLista'><input type='hidden' id='hdnMarcadoresFiltro' name='hdnMarcadoresFiltro' value='S'></form>";
    catalogo_unidade::catalogo(Some("TESTE"), "1 registro")
        .replace("<html><body>", &format!("<html><body>{filtro}"))
}

fn executar(sem_indice: bool, recusar_oferta: bool) -> (Output, Vec<String>, bool) {
    let (pasta, cert, tls_id, origem, url, cookie) = preparar_sessao();
    let credenciais = pasta.privado(
        "credenciais",
        "usuario=teste\nsenha=sintetica\norgao=TESTE\n",
    );
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let indice = pasta.0.join("indice").join("ies.sqlite3");
    let indice_sqlite = indice.clone();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut eventos = Vec::new();
        let pedidos_esperados = if recusar_oferta { 8 } else { 6 };
        for fase in 0..pedidos_esperados {
            let mut tcp = aceitar(&proxy, &sinal).expect("pedido HTTPS esperado");
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, _) = pedido_http(&mut canal);
            let linha = String::from_utf8_lossy(&pedido)
                .lines()
                .next()
                .unwrap()
                .to_owned();
            let path = linha.split_whitespace().nth(1).unwrap();
            let metodo = linha.split_whitespace().next().unwrap();
            let acao = if path.contains("login.php") {
                "login"
            } else if path.contains("inicializar.php") {
                "inicializar"
            } else {
                path.split("acao=")
                    .nth(1)
                    .and_then(|s| s.split('&').next())
                    .unwrap_or("raiz")
            };
            let evento = format!("{metodo} {acao}");
            eventos.push(evento.clone());
            match fase {
                0 | 1 => responder(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    LOGIN,
                ),
                2 => responder(
                    &mut canal,
                    "302 Found",
                    &[
                        "Location: /sei/inicializar.php",
                        "Set-Cookie: PHPSESSID=COOKIE_B; Path=/",
                    ],
                    "",
                ),
                3 => responder(
                    &mut canal,
                    "302 Found",
                    &[&format!(
                        "Location: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
                        "b".repeat(64)
                    )],
                    "",
                ),
                _ if path.contains("acao=procedimento_controlar") => responder(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle(),
                ),
                _ if recusar_oferta && fase == 5 && path.contains("acao=marcador_listar") => {
                    responder(&mut canal, "404 Not Found", &[], "")
                }
                _ if path.contains("acao=marcador_listar") => responder(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &catalogo(),
                ),
                _ => panic!("ação inesperada na fase {fase}: {evento}"),
            }
            canal.flush().unwrap();
        }
        let link_colhido = if sem_indice {
            false
        } else {
            let banco = Connection::open(indice_sqlite).unwrap();
            banco
                .query_row(
                    "SELECT COUNT(*) FROM link_assinado WHERE acao = 'marcador_listar'",
                    [],
                    |linha| linha.get::<_, i64>(0),
                )
                .unwrap()
                == 1
        };
        eventos.push(format!("link_colhido={link_colhido}"));
        eventos
    });
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(["--json", "--unidade", "TESTE", "marcador", "listar"])
        .env("IES_URL_CONTROLE_FILE", &url)
        .env("IES_COOKIE_FILE", &cookie)
        .env("IES_ORIGEM_FILE", &origem)
        .env("IES_CREDENCIAIS_FILE", &credenciais)
        .env("IES_INDICE_FILE", &indice)
        .env("IES_SEM_INDICE", if sem_indice { "1" } else { "0" })
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("SSL_CERT_FILE", &cert)
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if sem_indice {
        comando.env_remove("IES_INDICE_FILE");
    }
    let saida = comando.output().unwrap();
    parar.store(true, Ordering::Relaxed);
    (saida, tunel.join().unwrap(), indice.exists())
}

#[test]
fn relogin_reusa_oferta_de_marcador_com_indice_e_controle_em_memoria_sem_indice() {
    let (com_indice, trilha_indice, indice_criado) = executar(false, false);
    let (sem_indice, trilha_sem_indice, indice_desligado) = executar(true, false);
    let (oferta_recusada, trilha_recusada, indice_com_fallback) = executar(false, true);
    for saida in [&com_indice, &sem_indice] {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["unidade"], "TESTE");
        assert_eq!(valor["relogin"], true);
        assert_eq!(valor["estado"], "ativo");
        assert_eq!(valor["itens"][0]["id"], "501");
        assert_eq!(valor["requisicoes"], 6);
    }
    let eventos = [
        "GET procedimento_controlar",
        "GET raiz",
        "POST login",
        "GET inicializar",
        "GET procedimento_controlar",
        "GET marcador_listar",
    ];
    assert_eq!(&trilha_indice[..6], eventos);
    assert_eq!(&trilha_sem_indice[..6], eventos);
    assert_eq!(trilha_indice[6], "link_colhido=true");
    assert_eq!(trilha_sem_indice[6], "link_colhido=false");
    assert!(indice_criado);
    assert!(!indice_desligado);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&com_indice.stdout).unwrap()["itens"],
        serde_json::from_slice::<serde_json::Value>(&sem_indice.stdout).unwrap()["itens"]
    );
    assert!(
        oferta_recusada.status.success(),
        "{}",
        String::from_utf8_lossy(&oferta_recusada.stderr)
    );
    let recusada: serde_json::Value = serde_json::from_slice(&oferta_recusada.stdout).unwrap();
    assert_eq!(recusada["unidade"], "TESTE");
    assert_eq!(recusada["relogin"], true);
    assert_eq!(recusada["itens"][0]["id"], "501");
    assert_eq!(recusada["requisicoes"], 8);
    assert_eq!(
        &trilha_recusada[..8],
        [
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
            "GET marcador_listar",
            "GET procedimento_controlar",
            "GET marcador_listar",
        ]
    );
    assert_eq!(trilha_recusada[8], "link_colhido=true");
    assert!(indice_com_fallback);
}
