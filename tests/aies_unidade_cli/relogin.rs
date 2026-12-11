use super::*;
use native_tls::TlsAcceptor;
use std::io::Read;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const LOGIN: &str = "<!doctype html><html><head><script>document.getElementById('hdnAcao').value = acao;</script></head><body><form id='frmLogin' name='frmLogin' action='/sip/login.php' method='post' onsubmit='return acaoLogin(2);'><input name='txtUsuario'><input name='pwdSenha'><select name='selOrgao'><option value='TESTE'>TESTE</option></select><input type='hidden' name='hdnAcao' value='1'><button type='submit' name='Acessar'>Acessar</button></form></body></html>";
const CABECALHO_D: &str = "<tr><th class='infraTh'><a id='lnkInfraCheck'><img title='Selecionar Tudo' class='infraImg'></a></th><th class='infraTh'>&nbsp;</th><th class='infraTh'><div class='infraDivOrdenacao'><div class='infraDivRotuloOrdenacao'>Processo</div><div class='infraDivSetaOrdenacao'><a><img title='Ordenar Processo' class='infraImgOrdenacao'></a></div></div></th><th class='infraTh'><div class='infraDivOrdenacao'><div class='infraDivRotuloOrdenacao'>Atribuição</div></div></th><th class='infraTh'><div class='infraDivOrdenacao'><div class='infraDivRotuloOrdenacao'>Tipo</div></div></th><th class='infraTh'>Interessados</th><th class='infraTh'><div class='infraDivOrdenacao'><div class='infraDivRotuloOrdenacao'><img aria-label='Controle de Prazo' onmouseover=\"return infraTooltipMostrar('Controle de Prazo');\" class='infraImg'></div></div></th><th class='infraTh'><div class='infraDivOrdenacao'><div class='infraDivRotuloOrdenacao'>Última&nbsp;Mov.</div></div></th><th class='infraTh'>Marcadores</th><th class='infraTh'>&nbsp;</th></tr>";

const NIVEL_DE_DETALHE: &str = "<form id='frmAcessoExternoCancelar' action='controlador.php?acao=procedimento_configurar_detalhe'><input type='checkbox' name='chkSinInteressados' id='chkSinInteressados' checked><label for='chkSinInteressados'>Interessados</label></form>";

const SOBRESTADOS_VAZIOS: &str = "<a id='lnkInfraUnidade'>TESTE</a>
<div id='divInfraBarraLocalizacao'><h1>Processos Sobrestados</h1></div>
<form id='frmProcedimentoSobrestar'>
<input id='hdnInfraPaginaAtual' value='0'>
<input id='hdnInfraNroItens' value='0'>
<div id='divInfraAreaPaginacaoSuperior'></div>
<div id='divInfraAreaTabela'><label>Nenhum registro encontrado.</label></div>
<div id='divInfraAreaPaginacaoInferior'></div></form>";

fn responder_tls(canal: &mut impl Write, status: &str, cabecalhos: &[&str], corpo: &str) {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IndiceNoRelogin {
    Ativo,
    Desligado,
    OfertaRecusada,
}

fn executar_unidade(
    categoria: &str,
    detalhada: bool,
    cenario: IndiceNoRelogin,
) -> (Output, Vec<String>, bool) {
    let pasta = Pasta::com_modo(0o700);
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado("url", &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}", "a".repeat(64)));
    if matches!(
        categoria,
        "listar-processos" | "colunas" | "recebidos" | "gerados"
    ) {
        // Prova que as operações do Controle também fazem relogin quando o
        // arquivo de trava já existe, sem transformar a leitura em escrita.
        pasta.privado("url.lock", "");
    }
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let credenciais = pasta.privado(
        "credenciais",
        "usuario=teste\nsenha=sintetica\norgao=TESTE\n",
    );
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let indice = pasta.0.join("indice").join("ies.sqlite3");
    let indice_ausente = indice.parent().unwrap().to_owned();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_proxy = Arc::clone(&parar);
    let abre_visao_detalhada = matches!(
        categoria,
        "listar-processos" | "colunas" | "recebidos" | "gerados"
    );
    let sobrestados = categoria == "sobrestados";
    let sem_indice = cenario == IndiceNoRelogin::Desligado;
    let proxy_thread = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut eventos = Vec::new();
        let mut fase = 0;
        let mut oferta_recusada = false;
        proxy.set_nonblocking(true).unwrap();
        while !parar_proxy.load(Ordering::Relaxed) {
            let mut tcp = match proxy.accept() {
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
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let cab = cabecalho(&mut canal);
            let texto = std::str::from_utf8(&cab).unwrap();
            let linha = texto.lines().next().unwrap();
            let path = linha.split_whitespace().nth(1).unwrap();
            let metodo = linha.split_whitespace().next().unwrap();
            if metodo == "POST" {
                let tamanho = texto
                    .lines()
                    .find_map(|h| {
                        let (nome, valor) = h.split_once(':')?;
                        nome.eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                let mut corpo = vec![0; tamanho];
                canal.read_exact(&mut corpo).unwrap();
                if fase >= 4 && abre_visao_detalhada {
                    let corpo = std::str::from_utf8(&corpo).unwrap();
                    assert!(
                        corpo
                            .split('&')
                            .any(|campo| campo == "hdnTipoVisualizacao=D")
                    );
                }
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
            eventos.push(format!("{metodo} {acao}"));
            match fase {
                0 | 1 => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    LOGIN,
                ),
                2 => responder_tls(
                    &mut canal,
                    "302 Found",
                    &[
                        "Location: /sei/inicializar.php",
                        "Set-Cookie: PHPSESSID=COOKIE_B; Path=/",
                    ],
                    "",
                ),
                3 => responder_tls(
                    &mut canal,
                    "302 Found",
                    &[&format!(
                        "Location: /sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
                        "b".repeat(64)
                    )],
                    "",
                ),
                _ if acao == "procedimento_sobrestado_listar"
                    && cenario == IndiceNoRelogin::OfertaRecusada
                    && !oferta_recusada =>
                {
                    assert!(path.ends_with(&"c".repeat(64)));
                    oferta_recusada = true;
                    responder_tls(&mut canal, "404 Not Found", &[], "");
                }
                _ if acao == "procedimento_sobrestado_listar" => {
                    let esperado = if oferta_recusada { "d" } else { "c" };
                    assert!(path.ends_with(&esperado.repeat(64)));
                    responder_tls(
                        &mut canal,
                        "200 OK",
                        &["Content-Type: text/html; charset=UTF-8"],
                        SOBRESTADOS_VAZIOS,
                    );
                }
                _ if sobrestados => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle_com_sobrestados(oferta_recusada),
                ),
                _ if acao == "procedimento_configurar_detalhe" => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    NIVEL_DE_DETALHE,
                ),
                _ if abre_visao_detalhada && metodo == "POST" => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle_detalhado(),
                ),
                _ if detalhada && metodo == "GET" => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle_detalhado(),
                ),
                _ => responder_tls(
                    &mut canal,
                    "200 OK",
                    &["Content-Type: text/html; charset=UTF-8"],
                    &controle_resumido(),
                ),
            }
            canal.flush().unwrap();
            fase += 1;
        }
        (eventos, indice_ausente)
    });
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["--json", "--unidade", "TESTE", "unidade", categoria])
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_CREDENCIAIS_FILE", credenciais)
        .env("IES_INDICE_FILE", indice)
        .env("IES_SEM_INDICE", if sem_indice { "1" } else { "0" })
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("SSL_CERT_FILE", cert)
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    parar.store(true, Ordering::Relaxed);
    let (eventos, pasta_indice) = proxy_thread.join().unwrap();
    (saida, eventos, pasta_indice.join("ies.sqlite3").exists())
}

fn controle_detalhado() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a><form id='frmProcedimentoControlar' method='post' action='controlador.php?acao=procedimento_controlar&amp;acao_origem=procedimento_controlar&amp;infra_hash={0}'><input type='hidden' id='hdnTipoVisualizacao' name='hdnTipoVisualizacao' value='D'><input type='hidden' id='hdnDetalhadoPaginaAtual' name='hdnDetalhadoPaginaAtual' value='0'><input type='hidden' id='hdnDetalhadoHashCriterios' name='hdnDetalhadoHashCriterios' value='criterio'><input type='text' id='txtBloco' name='txtBloco' value=''><a id='ancNivelDetalhe' onclick=\"acaoConfigurarDetalhe('controlador.php?acao=procedimento_configurar_detalhe&amp;infra_hash={0}')\"></a><table id='tblProcessosDetalhado' class='infraTableResponsiva infraTable tabelaControle'><caption class='infraCaption'>Processos (0 registros):</caption>{CABECALHO_D}</table></form></body></html>",
        "b".repeat(64)
    )
}

fn controle_resumido() -> String {
    format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a><form id='frmProcedimentoControlar' method='post' action='controlador.php?acao=procedimento_controlar&amp;acao_origem=procedimento_controlar&amp;infra_hash={}'><input type='hidden' id='hdnTipoVisualizacao' name='hdnTipoVisualizacao' value='R'><table id='tblProcessosRecebidos' class='tabelaControle'><caption>0 registros:</caption></table><table id='tblProcessosGerados' class='tabelaControle'><caption>0 registros:</caption></table></form></body></html>",
        "b".repeat(64)
    )
}

#[test]
fn relogin_com_lock_existente_reutiliza_controle_e_preserva_post_r_para_d() {
    let (saida, eventos, indice_criado) =
        executar_unidade("listar-processos", false, IndiceNoRelogin::Ativo);
    assert!(
        saida.status.success(),
        "{}; trilha {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor[0]["unidade"], "TESTE");
    assert_eq!(valor[0]["requisicoes"], 6);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
            "POST procedimento_controlar"
        ]
    );
    assert!(indice_criado);
}

#[test]
fn relogin_reutiliza_controle_para_recebidos_e_gerados() {
    for categoria in ["recebidos", "gerados"] {
        for detalhada in [false, true] {
            let (saida, eventos, indice_criado) =
                executar_unidade(categoria, detalhada, IndiceNoRelogin::Ativo);
            assert!(
                saida.status.success(),
                "{}; trilha {eventos:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(valor["categoria"], categoria);
            assert_eq!(valor["unidade"], "TESTE");
            assert_eq!(valor["requisicoes"], if detalhada { 6 } else { 5 });
            let mut esperado = vec![
                "GET procedimento_controlar",
                "GET raiz",
                "POST login",
                "GET inicializar",
                "GET procedimento_controlar",
            ];
            if detalhada {
                esperado.push("POST procedimento_controlar");
            }
            assert_eq!(eventos, esperado);
            assert!(indice_criado);
        }
    }
}

#[test]
fn relogin_com_lock_existente_reutiliza_controle_para_colunas() {
    for detalhada in [true, false] {
        let (saida, eventos, _) = executar_unidade("colunas", detalhada, IndiceNoRelogin::Ativo);
        assert!(
            saida.status.success(),
            "{}; trilha {eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["unidade"], "TESTE");
        assert_eq!(valor["relogin"], true);
        assert_eq!(valor["requisicoes"], if detalhada { 6 } else { 7 });
        let opcoes = valor["opcoes"].as_array().unwrap();
        assert_eq!(opcoes.len(), 12);
        let interessados = opcoes
            .iter()
            .find(|opcao| opcao["campo"] == "chkSinInteressados")
            .unwrap();
        assert_eq!(interessados["disponivel"], true);
        assert_eq!(interessados["marcada"], true);
        let mut esperado = vec![
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
        ];
        if !detalhada {
            esperado.push("POST procedimento_controlar");
        }
        esperado.push("GET procedimento_configurar_detalhe");
        assert_eq!(eventos, esperado);
    }
}

fn controle_com_sobrestados(oferta_recusada: bool) -> String {
    let link = format!(
        "<a href='controlador.php?acao=procedimento_sobrestado_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={}'>Processos Sobrestados</a></body>",
        (if oferta_recusada { "d" } else { "c" }).repeat(64)
    );
    controle_resumido().replace("</body>", &link)
}

#[test]
fn relogin_consulta_sobrestados_com_e_sem_indice() {
    for cenario in [
        IndiceNoRelogin::Ativo,
        IndiceNoRelogin::Desligado,
        IndiceNoRelogin::OfertaRecusada,
    ] {
        let (saida, eventos, indice_criado) = executar_unidade("sobrestados", false, cenario);
        assert!(
            saida.status.success(),
            "{}; {cenario:?}; trilha {eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["unidade"], "TESTE");
        assert_eq!(valor["relogin"], true);
        assert_eq!(valor["total_observado"], 0);
        assert_eq!(valor["sobrestados"], serde_json::json!([]));
        let mut esperado = vec![
            "GET procedimento_controlar",
            "GET raiz",
            "POST login",
            "GET inicializar",
            "GET procedimento_controlar",
        ];
        if cenario == IndiceNoRelogin::OfertaRecusada {
            esperado.extend([
                "GET procedimento_sobrestado_listar",
                "GET procedimento_controlar",
            ]);
        }
        esperado.push("GET procedimento_sobrestado_listar");
        assert_eq!(valor["requisicoes"], esperado.len(), "{cenario:?}");
        assert_eq!(eventos, esperado, "{cenario:?}");
        assert_eq!(indice_criado, cenario != IndiceNoRelogin::Desligado);
    }
}
