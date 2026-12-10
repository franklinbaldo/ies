//! Retomada de `documento comentarios` depois de expiração sintética.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::comentarios::{self, Comentario, Observacao, Visao};
use iesei::documentos_simulados::{self, Processo, Tipo};
use iesei::instalacao::Instalacao;
use iesei::observacao::{FaixaObservada, TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-documento-comentarios-relogin";
const NUP: &str = "00001.000001/2026-01";
const DOC: &str = "1000001";
const LOGIN: &[u8] = b"<!doctype html><html><head><script>document.getElementById('hdnAcao').value = acao;</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input name='txtUsuario'><input name='pwdSenha'><select name='selOrgao'><option value='TESTE'>TESTE</option></select><input type='hidden' name='hdnAcao' value='1'><button type='submit' name='Acessar'>Acessar</button></form></body></html>";

fn requisicao(canal: &mut impl Read) -> Vec<u8> {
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

fn responder(canal: &mut impl Write, status: &str, cab: &[&str], corpo: &[u8]) {
    write!(canal, "HTTP/1.1 {status}\r\n").unwrap();
    for linha in cab {
        write!(canal, "{linha}\r\n").unwrap();
    }
    write!(
        canal,
        "Content-Length: {}\r\nConnection: close\r\n\r\n",
        corpo.len()
    )
    .unwrap();
    canal.write_all(corpo).unwrap();
    canal.flush().unwrap();
}

fn banco() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let inst = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: inst.clone(),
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
        &mut db,
        &inst,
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
    documentos_simulados::registrar_processo(
        &db,
        &inst,
        CENARIO,
        &Processo {
            id: "10".into(),
            nup: NUP.into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
    documentos_simulados::registrar_tipo(
        &db,
        &inst,
        CENARIO,
        "10",
        &Tipo {
            id: "7".into(),
            nome: "Despacho".into(),
        },
    )
    .unwrap();
    assert_eq!(
        documentos_simulados::criar(&db, &inst, CENARIO, "10", "7", "alvo")
            .unwrap()
            .numero_sei,
        DOC
    );
    comentarios::guardar(
        &mut db,
        &inst,
        CENARIO,
        "10",
        &Observacao {
            visao: Visao::Todos,
            total_declarado: 1,
            itens: vec![Comentario {
                id: "42".into(),
                data_hora: "10/11/2026 08:00".into(),
                unidade: "TESTE".into(),
                usuario: "operador".into(),
                texto: "Comentário sintético".into(),
                protocolo: Some(DOC.into()),
                tipo: Some("Despacho".into()),
            }],
        },
    )
    .unwrap();
    (db, inst)
}

#[test]
fn comentarios_documentais_refaz_leitura_com_sessao_nova_e_conta_tentativa() {
    medir_relogin_comentarios(false, true);
}

#[test]
fn comentarios_documentais_reusa_oferta_do_relogin_com_sqlite() {
    medir_relogin_comentarios(true, true);
}

#[test]
fn comentarios_documentais_reusa_oferta_do_relogin_sem_sqlite() {
    medir_relogin_comentarios(true, false);
}

fn medir_relogin_comentarios(com_oferta: bool, com_sqlite: bool) {
    let pasta = fixture_tls::Pasta::nova();
    let (cert, identidade) = fixture_tls::identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado("url", &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}", "a".repeat(64)));
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let credenciais = pasta.privado(
        "credenciais",
        "usuario=teste\nsenha=sintetica\norgao=TESTE\n",
    );
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_backend = Arc::clone(&parar);
    let backend_thread = thread::spawn(move || {
        let (db, inst) = banco();
        while !parar_backend.load(Ordering::Relaxed) {
            match backend.accept() {
                Ok((mut tcp, _)) => atender_http(&mut tcp, Some((&db, &inst, CENARIO))).unwrap(),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("backend: {e}"),
            }
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let port = proxy.local_addr().unwrap().port();
    let proxy_thread = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut eventos = Vec::new();
        let mut fase = 0u8;
        let mut assinatura_a_pos_login = false;
        let mut trabalho_com_escopo = false;
        let mut trabalho_da_oferta_login = false;
        let mut child = Command::new(env!("CARGO_BIN_EXE_ies"));
        child
            .args([
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                DOC,
            ])
            .env("IES_URL_CONTROLE_FILE", &url)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_CREDENCIAIS_FILE", &credenciais)
            .env("https_proxy", format!("http://127.0.0.1:{port}"))
            .env("SSL_CERT_FILE", cert)
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if com_sqlite {
            child.env(
                "IES_INDICE_FILE",
                pasta.0.join("indice").join("ies.sqlite3"),
            );
        } else {
            child
                .env("IES_SEM_INDICE", "1")
                .env_remove("IES_INDICE_FILE");
        }
        let mut child = child.spawn().unwrap();
        loop {
            match proxy.accept() {
                Ok((mut tcp, _)) => {
                    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    assert!(requisicao(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1"));
                    tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                        .unwrap();
                    let mut canal = tls.accept(tcp).unwrap();
                    let wire = requisicao(&mut canal);
                    let fim = wire.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
                    let cab = std::str::from_utf8(&wire[..fim]).unwrap();
                    let linha = cab.lines().next().unwrap();
                    let path = linha.split_whitespace().nth(1).unwrap();
                    if fase >= 4 && path.contains(&"a".repeat(64)) {
                        assinatura_a_pos_login = true;
                    }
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
                    let cookie_b = cab.lines().any(|h| {
                        h.to_ascii_lowercase().starts_with("cookie:") && h.contains("COOKIE_B")
                    });
                    if acao == "procedimento_trabalhar" && cookie_b {
                        trabalho_com_escopo = path.contains("id_procedimento=10")
                            && path.contains("infra_sistema=100000100")
                            && path.contains("infra_unidade_atual=110000001");
                        trabalho_da_oferta_login =
                            path.contains(&format!("infra_hash={}", "c".repeat(64)));
                    }
                    eventos.push(format!(
                        "{} {acao} {}",
                        linha.split_whitespace().next().unwrap(),
                        if cookie_b { "B" } else { "A" }
                    ));
                    match fase {
                        0 => {
                            responder(
                                &mut canal,
                                "200 OK",
                                &["Content-Type: text/html; charset=UTF-8"],
                                LOGIN,
                            );
                            fase = 1;
                        }
                        1 if path == "/" => responder(
                            &mut canal,
                            "200 OK",
                            &["Content-Type: text/html; charset=UTF-8"],
                            LOGIN,
                        ),
                        1 if path.starts_with("/sip/login.php") => {
                            responder(
                                &mut canal,
                                "302 Found",
                                &[
                                    "Location: /sei/inicializar.php",
                                    "Set-Cookie: PHPSESSID=COOKIE_B; Path=/",
                                ],
                                b"",
                            );
                            fase = 2;
                        }
                        2 if path.starts_with("/sei/inicializar.php") => {
                            responder(
                                &mut canal,
                                "302 Found",
                                &[
                                    "Location: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                                ],
                                b"",
                            );
                            fase = 3;
                        }
                        3 if path.contains("acao=procedimento_controlar") => {
                            let corpo = if com_oferta {
                                format!(
                                    "<html><body><a id='lnkInfraUnidade' href='#'>TESTE</a><table id='tblProcessosRecebidos'><caption>1 registros:</caption><tr id='P10'><td><a class='processoNaoVisualizado' href='controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_controlar&amp;acao_retorno=procedimento_controlar&amp;id_procedimento=10&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'>00001.000001/2026-01</a></td></tr></table><table id='tblProcessosGerados'><caption>0 registros:</caption></table></body></html>",
                                    "c".repeat(64)
                                )
                            } else {
                                "<html><body><a id='lnkInfraUnidade'>TESTE</a><table id='tblProcessosRecebidos'><caption>1 registro:</caption></table><table id='tblProcessosGerados'><caption>0 registros:</caption></table></body></html>".to_owned()
                            };
                            responder(
                                &mut canal,
                                "200 OK",
                                &["Content-Type: text/html"],
                                corpo.as_bytes(),
                            );
                            fase = 4;
                        }
                        _ => {
                            let mut destino = TcpStream::connect(backend_addr).unwrap();
                            destino.write_all(&wire).unwrap();
                            destino.shutdown(Shutdown::Write).unwrap();
                            let mut resposta = Vec::new();
                            destino.read_to_end(&mut resposta).unwrap();
                            canal.write_all(&resposta).unwrap();
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if child.try_wait().unwrap().is_some() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(e) => panic!("proxy: {e}"),
            }
        }
        (
            child.wait_with_output().unwrap(),
            eventos,
            assinatura_a_pos_login,
            trabalho_com_escopo,
            trabalho_da_oferta_login,
        )
    });
    let (saida, eventos, assinatura_a_pos_login, trabalho_com_escopo, trabalho_da_oferta_login) =
        proxy_thread.join().unwrap();
    parar.store(true, Ordering::Relaxed);
    backend_thread.join().unwrap();
    println!(
        "Trilha da leitura com relogin (oferta={com_oferta}, SQLite={com_sqlite}): {eventos:?}"
    );
    assert!(
        saida.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["numero"], DOC);
    assert_eq!(json["processo"]["nup"], NUP);
    assert_eq!(json["processo"]["id"], "10");
    assert_eq!(json["comentarios"][0]["id"], "42");
    assert_eq!(json["relogin"], true);
    assert_eq!(json["requisicoes"], eventos.len());
    let esperados = if com_oferta && com_sqlite {
        [
            "GET procedimento_controlar A",
            "GET raiz A",
            "POST login A",
            "GET inicializar B",
            "GET procedimento_controlar B",
            "GET procedimento_trabalhar B",
            "GET procedimento_visualizar B",
            "GET comentario_listar B",
        ]
        .as_slice()
    } else {
        [
            "GET procedimento_controlar A",
            "GET raiz A",
            "POST login A",
            "GET inicializar B",
            "GET procedimento_controlar B",
            "GET procedimento_controlar B",
            "GET procedimento_trabalhar B",
            "GET procedimento_visualizar B",
            "GET comentario_listar B",
        ]
        .as_slice()
    };
    assert_eq!(json["requisicoes"], esperados.len());
    assert_eq!(
        eventos.iter().map(String::as_str).collect::<Vec<_>>(),
        esperados
    );
    assert!(
        eventos
            .first()
            .is_some_and(|e| e.starts_with("GET procedimento_controlar A"))
    );
    assert!(eventos.iter().any(|e| e.starts_with("POST login")));
    let controle_b = eventos
        .iter()
        .position(|e| e.starts_with("GET procedimento_controlar B"))
        .unwrap();
    assert!(eventos[controle_b..].iter().all(|e| e.ends_with(" B")));
    assert!(
        eventos
            .iter()
            .any(|e| e.starts_with("GET comentario_listar B"))
    );
    assert!(
        !assinatura_a_pos_login,
        "URL assinada A reutilizada após o relogin: {eventos:?}"
    );
    assert!(trabalho_com_escopo);
    assert_eq!(trabalho_da_oferta_login, com_oferta && com_sqlite);
}
