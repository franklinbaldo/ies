use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const LOGIN: &[u8] = b"<!doctype html><html><head><meta charset='iso-8859-1'><script>function acaoLogin(acao){document.getElementById('hdnAcao').value = acao; return true;}</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input id='txtUsuario' name='txtUsuario'><input type='password' id='pwdSenha' name='pwdSenha'><select id='selOrgao' name='selOrgao'><option value='TESTE' selected>TESTE</option></select><input type='hidden' id='hdnAcao' name='hdnAcao' value='1'><button type='submit' id='Acessar' name='Acessar'>Acessar</button></form></body></html>";

fn request(canal: &mut impl Read) -> Vec<u8> {
    let mut cab = Vec::new();
    let mut byte = [0];
    while !cab.ends_with(b"\r\n\r\n") {
        assert!(cab.len() < 16_384);
        canal.read_exact(&mut byte).unwrap();
        cab.push(byte[0]);
    }
    let tamanho = std::str::from_utf8(&cab)
        .unwrap()
        .lines()
        .find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave
                .eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    [cab, corpo].concat()
}

fn respond(canal: &mut impl Write, status: &str, headers: &[&str], body: &[u8]) {
    write!(canal, "HTTP/1.1 {status}\r\n").unwrap();
    for header in headers {
        write!(canal, "{header}\r\n").unwrap();
    }
    write!(
        canal,
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .unwrap();
    canal.write_all(body).unwrap();
    canal.flush().unwrap();
}

struct PedidoDeComando<'a> {
    pasta: &'a Pasta,
    cert: &'a Path,
    controle: &'a Path,
    cookie: &'a Path,
    origem: &'a Path,
    port: u16,
    cred: Option<&'a Path>,
    sem_indice: bool,
}

fn comando(pedido: PedidoDeComando<'_>) -> Output {
    let PedidoDeComando {
        pasta,
        cert,
        controle,
        cookie,
        origem,
        port,
        cred,
        sem_indice,
    } = pedido;
    let mut child = Command::new(env!("CARGO_BIN_EXE_ies"));
    child
        .args(["--json", "unidade", "retornos", "--mes", "2026-10"])
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_INDICE_FILE", pasta.0.join("indice.sqlite3"))
        .env("https_proxy", format!("http://127.0.0.1:{port}"))
        .env("SSL_CERT_FILE", cert)
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE");
    if let Some(cred) = cred {
        child.env("IES_CREDENCIAIS_FILE", cred);
    } else {
        child.env_remove("IES_CREDENCIAIS_FILE");
    }
    if sem_indice {
        child.env("IES_SEM_INDICE", "1");
    } else {
        child.env_remove("IES_SEM_INDICE");
    }
    child.output().expect("CLI ies")
}

fn rodar(sem_indice: bool) -> (Option<Value>, Output, Vec<String>, usize) {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url_a = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "a".repeat(64)
    );
    let controle = pasta.privado("url", &url_a);
    let cookie = pasta.privado("cookie", "PHPSESSID=COOKIE_A");
    let cred = pasta.privado(
        "credenciais",
        "usuario=teste\nsenha=sintetica\norgao=TESTE\n",
    );
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let backend_count = if sem_indice { 2 } else { 5 };
    let stop_backend = Arc::new(AtomicBool::new(false));
    let stop_backend_thread = Arc::clone(&stop_backend);
    let backend_thread = thread::spawn(move || {
        let mut db = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&db).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        banco_cassettes::guardar(
            &mut db,
            CENARIO,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        for numero in [10, 11] {
            retornos_cassettes::guardar(&mut db, CENARIO, &mes(&instalacao, numero)).unwrap();
        }
        backend.set_nonblocking(true).unwrap();
        let mut feitos = 0;
        while feitos < backend_count && !stop_backend_thread.load(Ordering::Relaxed) {
            match backend.accept() {
                Ok((mut tcp, _)) => {
                    atender_http(&mut tcp, Some((&db, &instalacao, CENARIO))).unwrap();
                    feitos += 1;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("backend: {e}"),
            }
        }
        feitos
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let port = proxy.local_addr().unwrap().port();
    let events = Arc::new(Mutex::new(Vec::new()));
    let events_proxy = Arc::clone(&events);
    let stop_proxy = Arc::new(AtomicBool::new(false));
    let stop_proxy_thread = Arc::clone(&stop_proxy);
    let expected = if sem_indice { 7 } else { 10 };
    let proxy_thread = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut fase_login = false;
        let mut fase = 0usize;
        while fase < expected && !stop_proxy_thread.load(Ordering::Relaxed) {
            match proxy.accept() {
                Ok((mut tcp, _)) => {
                    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    assert!(request(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1"));
                    tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                        .unwrap();
                    let mut canal = tls.accept(tcp).unwrap();
                    let wire = request(&mut canal);
                    let sep = wire.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
                    let headers = std::str::from_utf8(&wire[..sep]).unwrap();
                    let line = headers.lines().next().unwrap();
                    let path = line.split_whitespace().nth(1).unwrap();
                    let method = line.split_whitespace().next().unwrap();
                    let cookie_b = headers.lines().any(|h| {
                        h.to_ascii_lowercase().starts_with("cookie:") && h.contains("COOKIE_B")
                    });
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
                    events_proxy.lock().unwrap().push(format!(
                        "{method} {acao} {}",
                        if cookie_b { "B" } else { "A" }
                    ));
                    let expira = if sem_indice { fase == 0 } else { fase == 3 };
                    if expira {
                        respond(
                            &mut canal,
                            "200 OK",
                            &["Content-Type: text/html; charset=iso-8859-1"],
                            LOGIN,
                        );
                        fase_login = true;
                    } else if fase_login && path == "/" {
                        respond(
                            &mut canal,
                            "200 OK",
                            &["Content-Type: text/html; charset=iso-8859-1"],
                            LOGIN,
                        );
                    } else if fase_login && path.starts_with("/sip/login.php") {
                        respond(
                            &mut canal,
                            "302 Found",
                            &[
                                "Location: /sei/inicializar.php",
                                "Set-Cookie: PHPSESSID=COOKIE_B; Path=/",
                            ],
                            b"",
                        );
                    } else if fase_login && path.starts_with("/sei/inicializar.php") {
                        respond(
                            &mut canal,
                            "302 Found",
                            &[
                                "Location: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                            ],
                            b"",
                        );
                    } else if fase_login && path.contains("acao=procedimento_controlar") {
                        respond(&mut canal, "200 OK", &["Content-Type: text/html"], b"<html><body><a id='lnkInfraUnidade'>TESTE</a><table id='tblProcessosRecebidos'><caption>0 registros:</caption></table><table id='tblProcessosGerados'><caption>0 registros:</caption></table><a href='controlador.php?acao=retorno_programado_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb'>Retornos</a></body></html>");
                    } else {
                        let mut destino = TcpStream::connect(backend_addr).unwrap();
                        destino.write_all(&wire).unwrap();
                        destino.shutdown(Shutdown::Write).unwrap();
                        let mut resposta = Vec::new();
                        destino.read_to_end(&mut resposta).unwrap();
                        canal.write_all(&resposta).unwrap();
                    }
                    fase += 1;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("proxy: {e}"),
            }
        }
    });
    let mut aquecimento = None;
    if !sem_indice {
        aquecimento = Some(comando(PedidoDeComando {
            pasta: &pasta,
            cert: &cert,
            controle: &controle,
            cookie: &cookie,
            origem: &origem,
            port,
            cred: None,
            sem_indice: false,
        }));
    }
    let saida = comando(PedidoDeComando {
        pasta: &pasta,
        cert: &cert,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
        port,
        cred: Some(&cred),
        sem_indice,
    });
    stop_proxy.store(true, Ordering::Relaxed);
    stop_backend.store(true, Ordering::Relaxed);
    proxy_thread.join().unwrap();
    let servidos = backend_thread.join().unwrap();
    (
        aquecimento.map(|o| json(&o)),
        saida,
        events.lock().unwrap().clone(),
        servidos,
    )
}

#[test]
fn retornos_reutiliza_controle_autenticado_apos_relogin() {
    let mut observados = Vec::new();
    for sem_indice in [false, true] {
        let (aquecimento, saida, eventos, servidos) = rodar(sem_indice);
        if let Some(valor) = aquecimento {
            assert_eq!(valor["requisicoes"], 3);
            assert_eq!(valor["retornos"][0]["numero"], "001/2026");
        }
        assert!(
            saida.status.success(),
            "{:?}: {}; eventos: {eventos:?}; GETs anti-IES: {servidos}",
            saida.status,
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(
            servidos,
            if sem_indice { 2 } else { 5 },
            "eventos: {eventos:?}"
        );
        let valor = json(&saida);
        assert_eq!(valor["unidade"], "TESTE");
        assert_eq!(valor["mes"], "2026-10");
        assert_eq!(valor["relogin"], true);
        assert_eq!(valor["requisicoes"], 7);
        assert_eq!(valor["retornos"][0]["numero"], "001/2026");
        assert_eq!(
            eventos
                .iter()
                .filter(|e| e.as_str() == "GET procedimento_controlar B")
                .count(),
            1
        );
        assert!(eventos.iter().any(|e| e == "POST login A"));
        assert!(
            eventos
                .iter()
                .filter(|e| e.ends_with(" B"))
                .all(|e| !e.contains("acao=procedimento_controlar")
                    || *e == "GET procedimento_controlar B")
        );
        observados.push((sem_indice, eventos.len()));
    }
    assert_eq!(observados, [(false, 10), (true, 7)]);
}
