use super::*;

#[path = "relogin_abertura.rs"]
mod relogin_abertura;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[path = "relogin_continuacao.rs"]
mod relogin_continuacao;
#[path = "relogin_ofertas_controle.rs"]
mod relogin_ofertas_controle;

const LOGIN: &str = "<!doctype html><html><head><script>document.getElementById('hdnAcao').value = acao;</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input name='txtUsuario'><input name='pwdSenha'><select name='selOrgao'><option value='TESTE'>TESTE</option></select><input type='hidden' name='hdnAcao' value='1'><button type='submit' name='Acessar'>Acessar</button></form></body></html>";

#[derive(Debug, Default)]
struct Trilha {
    a_pos_login: bool,
    cookies_apos_login: Vec<char>,
    acoes: Vec<String>,
    relogin_completado: bool,
    unidade_b_conferida: bool,
    pedidos_por_etapa: [usize; 3],
}

fn campo<'a>(cabecalho: &'a [u8], nome: &str) -> Option<&'a str> {
    std::str::from_utf8(cabecalho)
        .ok()?
        .lines()
        .find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave.eq_ignore_ascii_case(nome).then_some(valor.trim())
        })
}

fn requisicao(canal: &mut impl Read) -> Vec<u8> {
    let cab = cabecalho(canal);
    let texto = std::str::from_utf8(&cab).unwrap();
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave
                .eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000);
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    [cab, corpo].concat()
}

fn resposta(canal: &mut impl Write, status: &str, cabecalhos: &[&str], corpo: &[u8]) {
    write!(canal, "HTTP/1.1 {status}\r\n").unwrap();
    for linha in cabecalhos {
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

fn comando_com_relogin(
    pasta: &Pasta,
    args: &[&str],
    estado: EstadoDeBusca,
    sem_indice: bool,
) -> (Output, Trilha) {
    comando_com_relogin_com_oferta(
        pasta,
        args,
        estado,
        sem_indice,
        args.contains(&"listar-versoes") && args.contains(&"--unidade"),
    )
}

fn comando_com_relogin_com_oferta(
    pasta: &Pasta,
    args: &[&str],
    estado: EstadoDeBusca,
    sem_indice: bool,
    publica_pesquisa_rapida_no_controle: bool,
) -> (Output, Trilha) {
    let url_arquivo = pasta.0.join("url");
    let cookie_arquivo = pasta.0.join("cookie");
    // O caminho da origem faz parte do escopo do cursor. Reutilize o mesmo
    // arquivo da bancada comum para permitir uma pesquisa anterior no perfil.
    let origem_arquivo = pasta.privado("origem", ORIGEM);
    let credenciais = pasta.privado(
        "credenciais",
        "usuario=usuario.teste\nsenha=senha-sintetica\norgao=TESTE\n",
    );
    let url_a = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "a".repeat(64)
    );
    fs::write(&url_arquivo, &url_a).unwrap();
    fs::write(&cookie_arquivo, "PHPSESSID=FICTICIO").unwrap();
    fs::set_permissions(&url_arquivo, fs::Permissions::from_mode(0o600)).unwrap();
    fs::set_permissions(&cookie_arquivo, fs::Permissions::from_mode(0o600)).unwrap();

    let (cert, identity) = certificado(&pasta.0);
    let diretorio = pasta.0.clone();
    let oferece_pesquisa = args.contains(&"buscar");
    let retoma_pesquisa = args.contains(&"--continuar");
    let le_documento = args
        .windows(2)
        .any(|dupla| dupla == ["documento", TERMO_EXATO]);
    let le_historico = args.contains(&"listar-versoes") && args.contains(&"--unidade");
    let oferece_pesquisa_rapida = publica_pesquisa_rapida_no_controle
        || le_documento
        || le_historico
        || (args.contains(&"processo") && !oferece_pesquisa);
    let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    let indice = pasta.0.join("perfil-indice").join("ies.sqlite3");
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let parar_backend = Arc::new(AtomicBool::new(false));
    let parar = Arc::clone(&parar_backend);
    let backend_thread = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        preparar_estado(&mut banco, &instalacao, estado);
        if le_documento || le_historico {
            relogin_abertura::registrar_processo_do_documento(&banco, &instalacao);
        }
        while !parar.load(Ordering::Relaxed) {
            match backend.accept() {
                Ok((mut tcp, _)) => {
                    atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap()
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("backend: {e}"),
            }
        }
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let proxy_port = proxy.local_addr().unwrap().port();
    let proxy_thread = thread::spawn(move || {
        let tls = TlsAcceptor::new(identity).unwrap();
        let mut trilha = Trilha::default();
        let mut fase = 0u8;
        let mut child = Command::new(env!("CARGO_BIN_EXE_ies"));
        child
            .current_dir(&diretorio)
            .args(&args)
            .env("IES_URL_CONTROLE_FILE", &url_arquivo)
            .env("IES_COOKIE_FILE", &cookie_arquivo)
            .env("IES_ORIGEM_FILE", &origem_arquivo)
            .env("IES_INDICE_FILE", &indice)
            .env("IES_CREDENCIAIS_FILE", &credenciais)
            .env("https_proxy", format!("http://127.0.0.1:{proxy_port}"))
            .env("SSL_CERT_FILE", cert)
            .env("HOME", &diretorio)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env("IES_SEM_INDICE", if sem_indice { "1" } else { "0" })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = child.spawn().unwrap();
        loop {
            match proxy.accept() {
                Ok((mut tcp, peer)) => {
                    assert!(peer.ip().is_loopback());
                    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                    tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                    assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
                    tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                        .unwrap();
                    let mut tls_stream = tls.accept(tcp).unwrap();
                    let wire = requisicao(&mut tls_stream);
                    let cab_fim = wire
                        .windows(4)
                        .position(|janela| janela == b"\r\n\r\n")
                        .expect("separador HTTP");
                    let cab = &wire[..cab_fim];
                    let req = std::str::from_utf8(cab).unwrap();
                    let linha = req.lines().next().unwrap_or_default();
                    let path = linha.split_whitespace().nth(1).unwrap_or_default();
                    let acao = path
                        .split(['?', '&'])
                        .find_map(|s| {
                            s.strip_prefix("acao=")
                                .or_else(|| s.strip_prefix("acao_ajax="))
                        })
                        .unwrap_or("raiz");
                    trilha.acoes.push(acao.to_owned());
                    let sessao_vencida = fase == 0
                        || (retoma_pesquisa
                            && fase == 1
                            && path != "/"
                            && !path.starts_with("/sip/login.php"));
                    let etapa = if sessao_vencida {
                        0
                    } else if fase < 4 {
                        1
                    } else {
                        2
                    };
                    trilha.pedidos_por_etapa[etapa] += 1;
                    let cookie = campo(cab, "cookie").unwrap_or_default();
                    trilha
                        .cookies_apos_login
                        .push(if cookie.contains("COOKIE_B") {
                            'B'
                        } else {
                            'A'
                        });
                    if fase > 0 && path.contains(&"a".repeat(64)) {
                        trilha.a_pos_login = true;
                    }
                    match fase {
                        _ if sessao_vencida => {
                            // A sessão A expirou entre comandos: a tela de login é reconhecida
                            // pelo transporte e dispara o fluxo real de relogin da CLI.
                            resposta(
                                &mut tls_stream,
                                "200 OK",
                                &["Content-Type: text/html; charset=UTF-8"],
                                LOGIN.as_bytes(),
                            );
                            fase = 1;
                        }
                        1 if path == "/" => resposta(
                            &mut tls_stream,
                            "200 OK",
                            &["Content-Type: text/html; charset=UTF-8"],
                            LOGIN.as_bytes(),
                        ),
                        1 if path.starts_with("/sip/login.php") => {
                            resposta(
                                &mut tls_stream,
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
                            resposta(
                                &mut tls_stream,
                                "302 Found",
                                &[
                                    "Location: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                                ],
                                b"",
                            );
                            fase = 3;
                        }
                        3 if path
                            .starts_with("/sei/controlador.php?acao=procedimento_controlar") =>
                        {
                            let html = b"<html><body><a id='lnkInfraUnidade' href='#'>TESTE</a><table id='tblProcessosRecebidos'><caption>0 registros:</caption></table><table id='tblProcessosGerados'><caption>0 registros:</caption></table>";
                            let menu = if oferece_pesquisa {
                                format!(
                                    "<a href='controlador.php?acao=protocolo_pesquisar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'>Pesquisa</a>",
                                    "4".repeat(64)
                                )
                            } else if oferece_pesquisa_rapida {
                                format!(
                                    "<form id='frmProtocoloPesquisaRapida' method='post' action='controlador.php?acao=protocolo_pesquisa_rapida&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'><input name='txtPesquisaRapida'></form>",
                                    "4".repeat(64)
                                )
                            } else {
                                String::new()
                            };
                            let html =
                                [html.as_slice(), menu.as_bytes(), b"</body></html>"].concat();
                            resposta(
                                &mut tls_stream,
                                "200 OK",
                                &["Content-Type: text/html; charset=UTF-8"],
                                &html,
                            );
                            fase = 4;
                            trilha.relogin_completado = true;
                            trilha.unidade_b_conferida =
                                path.contains("infra_unidade_atual=110000001");
                        }
                        _ => {
                            if fase == 4 && !cookie.contains("COOKIE_B") {
                                trilha.cookies_apos_login.push('A');
                            }
                            let mut destino = TcpStream::connect(backend_addr).unwrap();
                            destino.write_all(&wire).unwrap();
                            destino.shutdown(Shutdown::Write).unwrap();
                            let mut body = Vec::new();
                            destino.read_to_end(&mut body).unwrap();
                            tls_stream.write_all(&body).unwrap();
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
        let output = child.wait_with_output().unwrap();
        (output, trilha)
    });
    let resultado = proxy_thread.join().unwrap();
    parar_backend.store(true, Ordering::Relaxed);
    backend_thread.join().unwrap();
    resultado
}

#[test]
fn oferta_de_um_comando_nao_sobrevive_ao_relogin_do_proximo() {
    let pasta_ativa = Pasta::nova_com_indice();
    let modo_ativo = Abertura::OfertaDocumental { indice: true };
    let busca_ativa = executar_requisicoes(
        &pasta_ativa,
        &["--json", "documento", "buscar", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
        3,
        modo_ativo,
    );
    let busca_ativa = json_da_busca(&busca_ativa, 3);
    assert_eq!(busca_ativa["unidade"], "TESTE");
    let leitura_ativa = executar_requisicoes(
        &pasta_ativa,
        &["--json", "documento", "listar-versoes", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
        3,
        modo_ativo,
    );
    let leitura_ativa = json_da_busca(&leitura_ativa, 3);
    assert_eq!(leitura_ativa["numero"], TERMO_EXATO);
    assert_eq!(leitura_ativa["processo"], "00001.000001/2026-01");
    assert_eq!(leitura_ativa["versao_atual"], 1);

    let pasta = Pasta::nova_com_indice();
    let modo = Abertura::OfertaDocumental { indice: true };
    let primeira = executar_requisicoes(
        &pasta,
        &["--json", "documento", "buscar", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
        3,
        modo,
    );
    let primeira = json_da_busca(&primeira, 3);
    assert_eq!(primeira["resultado"], "documento_unico");
    assert_eq!(primeira["unidade"], "TESTE");

    let (saida, trilha) = comando_com_relogin(
        &pasta,
        &["--json", "documento", "listar-versoes", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr),
    );
    let leitura: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(leitura["numero"], TERMO_EXATO);
    assert_eq!(leitura["processo"], "00001.000001/2026-01");
    assert_eq!(leitura["versao_atual"], 1);
    assert_eq!(leitura["relogin"], true);
    assert_eq!(leitura["requisicoes"], 10);
    assert!(
        trilha.relogin_completado,
        "a CLI não completou o relogin sintético"
    );
    assert!(
        trilha.unidade_b_conferida,
        "o Controle da sessão B não preservou o ID da unidade"
    );
    assert_eq!(trilha.pedidos_por_etapa, [1, 4, 5]);
    assert!(
        !trilha.a_pos_login,
        "a URL assinada da sessão anterior foi solicitada após o relogin"
    );
    assert!(
        trilha
            .cookies_apos_login
            .iter()
            .filter(|c| **c == 'B')
            .count()
            >= 2
    );
    assert_eq!(trilha.cookies_apos_login.first(), Some(&'A'));
    assert!(trilha.acoes.iter().any(|a| a == "procedimento_trabalhar"));
    assert_eq!(
        leitura["requisicoes"].as_u64().unwrap(),
        trilha.acoes.len() as u64
    );
}

#[test]
fn unidade_atual_aproveita_o_controle_do_proprio_relogin() {
    let pasta = Pasta::nova_com_indice();
    let (saida, trilha) = comando_com_relogin(
        &pasta,
        &["--json", "--unidade", "TESTE", "unidade", "atual"],
        EstadoDeBusca::DocumentoExato,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr),
    );
    let resultado: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resultado["unidade_exibida"], "TESTE");
    assert_eq!(resultado["relogin"], true);
    assert_eq!(resultado["requisicoes"], 5);
    assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
    assert_eq!(trilha.pedidos_por_etapa, [1, 4, 0]);
    assert!(!trilha.a_pos_login);
}

#[test]
fn relogin_reusa_controle_para_busca_documental_e_processual() {
    for (dominio, termo, tipo, estado) in [
        (
            "documento",
            TERMO_EXATO,
            "documento_unico",
            EstadoDeBusca::DocumentoExato,
        ),
        (
            "processo",
            "00002.000001/2026-00",
            "processo_unico",
            EstadoDeBusca::PaginasProcessuais,
        ),
    ] {
        for sem_indice in [false, true] {
            let pasta = Pasta::nova_com_indice();
            let (saida, trilha) = comando_com_relogin(
                &pasta,
                &["--json", "--unidade", "TESTE", dominio, "buscar", termo],
                estado,
                sem_indice,
            );
            assert!(
                saida.status.success(),
                "{}; trilha={trilha:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let resultado: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(resultado["unidade"], "TESTE");
            assert_eq!(resultado["resultado"], tipo);
            assert_eq!(resultado["relogin"], true);
            assert_eq!(
                resultado["requisicoes"], 7,
                "{dominio}; sem índice {sem_indice}"
            );
            assert_eq!(trilha.pedidos_por_etapa, [1, 4, 2]);
            assert_eq!(
                &trilha.acoes[5..],
                ["protocolo_pesquisar", "protocolo_pesquisar"]
            );
            assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
            assert!(!trilha.a_pos_login);
        }
    }
}
