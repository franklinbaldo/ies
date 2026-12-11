//! Troca de unidade e abertura por NUP em dois subprocessos sobre a mesma sessão.
use super::*;
use native_tls::TlsAcceptor;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const ID_A: &str = "110000001";
const ID_B: &str = "110000002";
const NUP: &str = "00001.000001/2026-01";
const PROCESSO: &str = "7";
const UNIDADE_B: &str = "NOVA";

fn hash(byte: char, tamanho: usize) -> String {
    byte.to_string().repeat(tamanho)
}

fn unidade_html(sigla: &str, id: &str) -> String {
    let link = format!(
        "controlador.php?acao=infra_trocar_unidade&infra_sistema=100000100&infra_unidade_atual={id}&infra_hash={}",
        hash('a', 64)
    );
    format!(
        "<div id='divInfraBarraSistemaMovel'><a id='lnkInfraUnidade' href='#' onclick=\"window.location.href='{link}';\">{sigla}</a></div>\
         <div id='divInfraBarraSistemaPadrao'><a id='lnkInfraUnidade' href='#' onclick=\"window.location.href='{link}';\">{sigla}</a></div>"
    )
}

fn controle(sigla: &str, id: &str, processo: bool) -> String {
    let linha = if processo {
        format!(
            "<tr id='P{PROCESSO}'><td><a class='processoVisualizado' href='controlador.php?acao=procedimento_trabalhar&acao_origem=procedimento_controlar&acao_retorno=procedimento_controlar&id_procedimento={PROCESSO}&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}'>{NUP}</a></td></tr>",
            hash('b', 64)
        )
    } else {
        String::new()
    };
    let legenda = if processo {
        "Processos recebidos (1 registros - 1 a 1):"
    } else {
        "0 registros:"
    };
    format!(
        "<html><body>{}<table id='tblProcessosRecebidos'><caption>{legenda}</caption>{linha}</table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table></body></html>",
        unidade_html(sigla, id)
    )
}

fn tela_de_troca() -> String {
    let barra = unidade_html("ANTIGA", ID_A);
    let hash_form = hash('c', 64);
    let hash_itens = hash('d', 64);
    let linha = |sigla: &str, id: &str, marcada: bool| {
        let checked = if marcada { "checked='checked'" } else { "" };
        format!(
            "<tr><td><input {checked} name='chkInfraItem' type='radio' title='{sigla}' value='{id}' onclick=\"infraSelecionarItens(this,'Infra'); selecionarUnidade({id})\"></td><td>{sigla}</td><td>Unidade {sigla}</td><td>ORG</td></tr>"
        )
    };
    format!(
        "<html><head><script>function selecionarUnidade(idUnidade){{\
         var frm = document.getElementById('frmInfraSelecaoUnidade');\
         var input = document.createElement('input');\
         input.type = 'hidden';\
         input.name = 'selInfraUnidades';\
         input.value = idUnidade;\
         frm.appendChild(input);\
         frm.submit();\
         }}</script></head><body>{barra}\
         <form id='frmInfraSelecaoUnidade' method='post' action='controlador.php?acao=infra_trocar_unidade&acao_origem=infra_trocar_unidade&infra_sistema=100000100&infra_unidade_atual={ID_A}&infra_hash={hash_form}'>\
         <input type='hidden' id='hdnInfraTipoPagina' name='hdnInfraTipoPagina' value='1'>\
         <input id='txtInfraSiglaUnidade' name='txtInfraSiglaUnidade' value=''>\
         <input id='txtInfraDescricaoUnidade' name='txtInfraDescricaoUnidade' value=''>\
         <select id='selInfraOrgaoUnidade' name='selInfraOrgaoUnidade'><option value=''>Todos</option></select>\
         <table class='infraTable' summary='Tabela de Unidades com Permissão.'>\
         <caption>Lista de Unidades com Permissão (2 registros):</caption>{linha_a}{linha_b}</table>\
         <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='2'>\
         <input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>\
         <input type='hidden' id='hdnInfraItens' name='hdnInfraItens' value='{ID_A},{ID_B}'>\
         <input type='hidden' id='hdnInfraItensHash' name='hdnInfraItensHash' value='{hash_itens}'>\
         <input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value='{ID_A}'>\
         <input type='hidden' id='hdnInfraSelecoes' name='hdnInfraSelecoes' value='Infra'>\
         <input type='hidden' id='hdnInfraPaginaSelecao' name='hdnInfraPaginaSelecao' value='Sim'></form></body></html>",
        linha_a = linha("ANTIGA", ID_A, true),
        linha_b = linha(UNIDADE_B, ID_B, false),
    )
}

fn trabalho() -> String {
    let arvore = format!(
        "controlador.php?acao=procedimento_visualizar&acao_origem=procedimento_trabalhar&acao_retorno=principal&id_procedimento={PROCESSO}&id_documento=&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}",
        hash('e', 64)
    );
    format!(
        "<html><body><a id='lnkInfraUnidade'>{UNIDADE_B}</a><iframe id='ifrArvore' name='ifrArvore' src='{arvore}'></iframe></body></html>"
    )
}

fn arvore() -> String {
    format!(
        "<html><head><script>\nvar Nos = new Array();\n\
         Nos[0] = new infraArvoreNo(\"PROCESSO\",\"{PROCESSO}\",null,\"controlador.php?acao=arvore_visualizar&id_procedimento={PROCESSO}\",\"ifrVisualizacao\",\"{NUP}\",\"Tipo Sintetico\",\"svg/processo.svg\",\"svg/processo.svg\",\"svg/processo.svg\",true,true,\"noVisitado\",null,\"noVisitado\",\"{NUP}\");\n\
         Nos[0].acoes = '';\nNos[0].src = '';\nNos[0].html = 'Processo aberto somente na unidade <a alt=\"Unidade NOVA\" title=\"Unidade NOVA\" class=\"ancoraSigla\">NOVA</a>.<br />';\n\
         if (Nos.length){{\nNos[0].processar = function (){{}};\n}}\n</script></head>\n\
         <body><div id='divArvore'></div><form id='frmArvore'></form></body></html>"
    )
}

fn resposta(canal: &mut impl Write, status: &str, location: Option<&str>, body: &str) {
    write!(
        canal,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=UTF-8\r\n"
    )
    .unwrap();
    if let Some(location) = location {
        write!(canal, "Location: {location}\r\n").unwrap();
    }
    write!(
        canal,
        "Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
}

fn action(path: &str) -> &str {
    path.split_once("acao=")
        .and_then(|(_, query)| query.split('&').next())
        .unwrap_or("raiz")
}

fn executar(indice_ativo: bool) -> (Value, Value, Vec<String>, String, String) {
    let pasta = Pasta::com_modo(0o700);
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url_texto = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual={ID_A}&infra_hash={}",
        hash('0', 64)
    );
    let url_file = pasta.privado("url", &url_texto);
    let cookie_file = pasta.privado("cookie", "PHPSESSID=SINTETICO");
    let indice_file = pasta.0.join("indice").join("ies.sqlite3");
    assert!(!indice_file.exists(), "ambos os braços começam sem banco");
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let eventos = Arc::new(Mutex::new(Vec::new()));
    let eventos_servidor = Arc::clone(&eventos);
    let servidor = std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut fase = 0;
        while !parar_servidor.load(Ordering::Relaxed) {
            let mut tcp = match listener.accept() {
                Ok((tcp, _)) => tcp,
                Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                Err(erro) => panic!("loopback: {erro}"),
            };
            tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("TLS loopback");
            let cab = cabecalho(&mut canal);
            let texto = std::str::from_utf8(&cab).unwrap();
            let primeira = texto.lines().next().unwrap();
            let metodo = primeira.split_whitespace().next().unwrap();
            let path = primeira.split_whitespace().nth(1).unwrap();
            assert!(
                texto
                    .lines()
                    .any(|linha| linha.eq_ignore_ascii_case("cookie: PHPSESSID=SINTETICO")),
                "cookie da mesma sessão ausente"
            );
            let tamanho = texto
                .lines()
                .find_map(|linha| {
                    let (nome, valor) = linha.split_once(':')?;
                    nome.eq_ignore_ascii_case("content-length")
                        .then(|| valor.trim().parse::<usize>().unwrap())
                })
                .unwrap_or(0);
            let mut corpo = vec![0; tamanho];
            canal.read_exact(&mut corpo).unwrap();
            let nome_acao = action(path);
            let unidade_b = path.contains(&format!("infra_unidade_atual={ID_B}"));
            let evento = format!(
                "{metodo} {nome_acao}{}",
                if unidade_b { " B" } else { " A" }
            );
            eventos_servidor.lock().unwrap().push(evento);
            match (fase, metodo, nome_acao) {
                (0, "GET", "procedimento_controlar") => {
                    resposta(&mut canal, "200 OK", None, &controle("ANTIGA", ID_A, false));
                }
                (1, "GET", "infra_trocar_unidade") => {
                    resposta(&mut canal, "200 OK", None, &tela_de_troca());
                }
                (2, "POST", "infra_trocar_unidade") => {
                    let corpo = String::from_utf8(corpo).unwrap();
                    assert!(corpo.contains(&format!("selInfraUnidades={ID_B}")));
                    resposta(
                        &mut canal,
                        "302 Found",
                        Some(&format!(
                            "https://sei.test/sei/controlador.php?acao=procedimento_controlar&msg=Detectada troca de unidade NOVA.&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}",
                            hash('f', 192)
                        )),
                        "",
                    );
                }
                (3, "GET", "procedimento_controlar") if path.contains("msg=") => {
                    resposta(
                        &mut canal,
                        "302 Found",
                        Some(&format!(
                            "https://sei.test/sei/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}",
                            hash('9', 192)
                        )),
                        "",
                    );
                }
                (4, "GET", "procedimento_controlar") => {
                    resposta(&mut canal, "200 OK", None, &controle(UNIDADE_B, ID_B, true));
                }
                (_, "GET", "procedimento_controlar") => {
                    resposta(&mut canal, "200 OK", None, &controle(UNIDADE_B, ID_B, true));
                }
                (_, "GET", "procedimento_trabalhar") => {
                    assert!(unidade_b, "link de trabalho fora da unidade nova");
                    resposta(&mut canal, "200 OK", None, &trabalho());
                }
                (_, "GET", "procedimento_visualizar") => {
                    assert!(unidade_b, "árvore fora da unidade nova");
                    resposta(&mut canal, "200 OK", None, &arvore());
                }
                _ => panic!("requisição inesperada: {metodo} {}", action(path)),
            }
            canal.flush().unwrap();
            fase += 1;
        }
    });
    let comando = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.env("IES_URL_CONTROLE_FILE", &url_file)
            .env("IES_COOKIE_FILE", &cookie_file)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_INDICE_FILE", &indice_file)
            .env("IES_SEM_INDICE", if indice_ativo { "0" } else { "1" })
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{port}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        cmd
    };
    let troca = comando()
        .args(["--json", "unidade", "trocar", UNIDADE_B, "--confirmar"])
        .output()
        .expect("CLI de troca");
    assert_eq!(
        troca.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&troca.stderr)
    );
    let resultado_troca: Value = serde_json::from_slice(&troca.stdout).unwrap();
    assert_eq!(resultado_troca["requisicoes"], 5);
    assert!(
        std::fs::read_to_string(&url_file)
            .unwrap()
            .contains(&format!("infra_unidade_atual={ID_B}"))
    );
    assert_eq!(
        std::fs::read_to_string(&cookie_file).unwrap(),
        "PHPSESSID=SINTETICO"
    );
    if indice_ativo {
        let banco = rusqlite::Connection::open(&indice_file).unwrap();
        let url: String = banco.query_row(
            "SELECT url FROM link_assinado WHERE unidade=?1 AND acao='procedimento_trabalhar' AND objeto=?2",
            [ID_B, PROCESSO],
            |linha| linha.get(0),
        ).unwrap();
        assert!(url.contains(&format!("infra_unidade_atual={ID_B}")));
    } else {
        assert!(!indice_file.exists());
    }
    let abertura = comando()
        .args([
            "--json",
            "--unidade",
            UNIDADE_B,
            "processo",
            NUP,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ])
        .output()
        .expect("CLI de abertura");
    assert_eq!(
        abertura.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&abertura.stderr)
    );
    let resultado_abertura: Value = serde_json::from_slice(&abertura.stdout).unwrap();
    assert_eq!(resultado_abertura["numero"], NUP);
    assert_eq!(resultado_abertura["unidade"], UNIDADE_B);
    assert_eq!(
        resultado_abertura["requisicoes"],
        if indice_ativo { 2 } else { 3 }
    );
    parar.store(true, Ordering::Relaxed);
    servidor.join().unwrap();
    let eventos = eventos.lock().unwrap().clone();
    (
        resultado_troca,
        resultado_abertura,
        eventos,
        std::fs::read_to_string(url_file).unwrap(),
        std::fs::read_to_string(cookie_file).unwrap(),
    )
}

#[test]
fn troca_e_abertura_compostas_comparam_indice_desligado_e_vazio() {
    for indice_ativo in [false, true] {
        let (troca, abertura, eventos, url, cookie) = executar(indice_ativo);
        assert_eq!(troca["depois"], UNIDADE_B);
        assert_eq!(abertura["unidade"], UNIDADE_B);
        assert!(url.contains(&format!("infra_unidade_atual={ID_B}")));
        assert_eq!(cookie, "PHPSESSID=SINTETICO");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| evento.starts_with("POST infra_trocar_unidade"))
                .count(),
            1
        );
        assert_eq!(
            eventos[5..].contains(&"GET procedimento_controlar B".to_owned()),
            !indice_ativo
        );
        assert!(
            eventos
                .iter()
                .filter(|evento| evento.starts_with("GET procedimento_trabalhar B"))
                .count()
                == 1
        );
        assert!(
            eventos
                .iter()
                .filter(|evento| evento.starts_with("GET procedimento_visualizar B"))
                .count()
                == 1
        );
        assert_eq!(
            troca["requisicoes"].as_u64().unwrap() + abertura["requisicoes"].as_u64().unwrap(),
            if indice_ativo { 7 } else { 8 }
        );
    }
}

#[path = "troca_e_abertura_concorrente.rs"]
mod concorrente;
