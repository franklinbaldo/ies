use super::bancada;
use super::fixture_tls::{Pasta, identidade};
use native_tls::TlsAcceptor;
use serde_json::Value;
use std::io::Write;
use std::net::TcpListener;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const ORIGEM: &str = "https://sei.test/sei";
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

fn menu() -> String {
    format!(
        "controlador.php?acao=grupo_contato_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}",
        "c".repeat(64)
    )
}

fn controle(oferece_menu: bool) -> String {
    let menu = oferece_menu
        .then(|| format!("<a href='{}'>Grupos de Contatos</a>", menu()))
        .unwrap_or_default();
    format!(
        "<a id='lnkInfraUnidade'>TESTE</a><input id='hdnTipoVisualizacao' value='R'><table id='tblProcessosRecebidos'><caption>0 registros:</caption></table><table id='tblProcessosGerados'><caption>0 registros:</caption></table>{menu}"
    )
}

fn lista() -> String {
    format!(
        "<a id='lnkInfraUnidade'>TESTE</a><div id='divInfraBarraLocalizacao'>Grupos de Contatos</div><form id='frmGrupoContatoLista' action='{}'><input type='hidden' id='hdnInfraNroItens' value='1'><div id='divInfraAreaTabela'><table summary='Tabela de Grupos de Contatos.'><caption>Lista de Grupos de Contatos (1 registro):</caption><tr><th></th><th>Nome</th><th>Ações</th></tr><tr><td><input type='checkbox' value='007'></td><td>Grupo sintético</td><td><a href='controlador.php?acao=grupo_contato_consultar&amp;id_grupo_contato=007&amp;infra_hash={}'>Consultar</a></td></tr></table></div></form>",
        menu(),
        "d".repeat(64)
    )
}

fn executar(
    sem_indice: bool,
    oferece_menu: bool,
    lista_recusada: bool,
) -> (std::process::Output, Vec<String>, bool) {
    let pasta = Pasta::nova();
    let (cert, tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=COOKIE_A");
    let credenciais = pasta.privado(
        "credenciais",
        "usuario=sintetico\nsenha=ficticia\norgao=TESTE\n",
    );
    let indice = pasta.0.join("indice").join("ies.sqlite3");
    let indice_servidor = indice.clone();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls).unwrap();
        let mut fase = 0;
        let mut eventos = Vec::new();
        listener.set_nonblocking(true).unwrap();
        while !parar_servidor.load(Ordering::Relaxed) {
            let mut tcp = match listener.accept() {
                Ok((tcp, _)) => {
                    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    tcp
                }
                Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(erro) => panic!("proxy: {erro}"),
            };
            assert!(bancada::pedido(&mut tcp).1 == "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            let linha = std::str::from_utf8(&pedido)
                .unwrap()
                .lines()
                .next()
                .unwrap();
            let path = linha.split_whitespace().nth(1).unwrap();
            let rotulo = if path.contains("login.php") {
                "login"
            } else if path.contains("inicializar.php") {
                "inicializar"
            } else if acao == "desconhecida" {
                "raiz"
            } else {
                &acao
            };
            eventos.push(format!("{metodo} {rotulo}"));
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
                _ if acao == "procedimento_controlar" => responder(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle(oferece_menu),
                ),
                _ if acao == "grupo_contato_listar" => {
                    let corpo = if lista_recusada {
                        String::new()
                    } else {
                        lista()
                    };
                    responder(
                        &mut canal,
                        if lista_recusada {
                            "404 Not Found"
                        } else {
                            "200 OK"
                        },
                        &["Content-Type: text/html; charset=UTF-8"],
                        &corpo,
                    );
                }
                _ => panic!("requisição inesperada: {metodo} {acao}"),
            }
            canal.flush().unwrap();
            fase += 1;
        }
        (eventos, indice_servidor.exists())
    });
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args([
            "--json",
            "--unidade",
            "TESTE",
            "unidade",
            "listar-grupos-contatos",
        ])
        .env("IES_URL_CONTROLE_FILE", &url)
        .env("IES_COOKIE_FILE", &cookie)
        .env("IES_ORIGEM_FILE", &origem)
        .env("IES_CREDENCIAIS_FILE", &credenciais)
        .env("IES_INDICE_FILE", &indice)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("SSL_CERT_FILE", &cert)
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if sem_indice {
        comando.env("IES_SEM_INDICE", "1");
    } else {
        comando.env_remove("IES_SEM_INDICE");
    }
    let saida = comando.output().unwrap();
    parar.store(true, Ordering::Relaxed);
    let (eventos, indice_criado) = servidor.join().unwrap();
    (saida, eventos, indice_criado)
}

#[test]
fn relogin_reusa_controle_publicado_na_lista_de_grupos() {
    for sem_indice in [false, true] {
        let (saida, eventos, indice_criado) = executar(sem_indice, true, false);
        assert!(
            saida.status.success(),
            "{}; {eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let saida: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(saida["unidade"], "TESTE");
        assert_eq!(saida["relogin"], true);
        assert_eq!(saida["total_observado"], 1);
        assert_eq!(saida["grupos"][0]["id"], "007");
        assert_eq!(saida["requisicoes"], if sem_indice { 7 } else { 6 });
        let mut esperado = vec![
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
        ];
        if sem_indice {
            esperado.push("GET procedimento_controlar");
        }
        esperado.push("GET grupo_contato_listar");
        assert_eq!(eventos, esperado);
        assert_eq!(indice_criado, !sem_indice);
    }
}

#[test]
fn relogin_reconsulta_controle_quando_menu_nao_e_oferecido() {
    let (saida, eventos, indice_criado) = executar(true, false, false);
    assert!(!saida.status.success());
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("MenuNaoOferecido"),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
            "GET procedimento_controlar"
        ]
    );
    assert!(!indice_criado);
}

#[test]
fn oferta_recusada_apos_relogin_exige_controle_fresco_antes_do_fallback() {
    let (saida, eventos, indice_criado) = executar(false, true, true);
    assert!(!saida.status.success());
    assert!(indice_criado);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
            "GET grupo_contato_listar",
            "GET procedimento_controlar",
            "GET grupo_contato_listar"
        ]
    );
}
