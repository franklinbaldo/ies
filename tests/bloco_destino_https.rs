//! #876: candidato E2E sintético, CLI real e HTTPS loopback.
//! Não é replay PEN3/UnB nem implementação anti-IES.
#![cfg(unix)]
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fmt::Write as _;
use std::io::Write;
use std::net::TcpListener;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

const ORIGEM: &str = "https://sei.test/sei";
const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
type Linha = (i64, String, String, String);

fn snapshot(db: &Connection) -> Vec<Linha> {
    db.prepare("SELECT pos,bloco,id,nome FROM destinos ORDER BY bloco,pos")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

fn banco() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE destinos(pos INTEGER, bloco TEXT, id TEXT, nome TEXT);
        INSERT INTO destinos VALUES(1,'2195','007','Anterior'),(2,'2195','9','Outra'),
        (1,'9999','7','Isolada');",
    )
    .unwrap();
    db
}

#[derive(Clone, Copy, Debug)]
enum Caso {
    Novo,
    Noop,
    SemLink,
    OutroBloco,
    SemDeclaracao,
    Ausente,
    Ambiguo,
    OrigemErrada,
    SemPara,
    Confirmar,
}

fn controle() -> String {
    format!(
        "<html><a id='lnkInfraUnidade'>ORIGEM</a><input id='hdnTipoVisualizacao' value='R'>\
        <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
        <table id='tblProcessosGerados'><caption>0 registros:</caption></table>\
        <a href='controlador.php?acao=bloco_assinatura_listar&amp;infra_hash={HASH}'>Blocos</a></html>"
    )
}
fn lista(caso: Caso) -> String {
    let alterar = if matches!(caso, Caso::SemLink) {
        String::new()
    } else {
        format!(
            "<a href='controlador.php?acao=bloco_assinatura_alterar&amp;id_bloco=2195&amp;infra_hash={HASH}'>Alterar</a>"
        )
    };
    format!(
        "<form id='frmBlocoLista'><table id='tblBlocos'><caption>Lista (1 registros):</caption>\
        <tr><th></th><th>Número</th><th>Estado</th><th>Descrição</th></tr>\
        <tr><td>{alterar}</td><td><a href='controlador.php?acao=rel_bloco_protocolo_listar&amp;id_bloco=2195&amp;infra_hash={HASH}'>2195</a></td>\
        <td>Gerado</td><td>Treinamento</td></tr></table></form>"
    )
}
fn cadastro(db: &Connection, caso: Caso) -> String {
    let mut opcoes = String::new();
    for (_, bloco, id, nome) in snapshot(db) {
        if bloco == "2195" {
            write!(opcoes, "<option value='{id}'>{nome}</option>").unwrap();
        }
    }
    let id = if matches!(caso, Caso::OutroBloco) {
        "9999"
    } else {
        "2195"
    };
    let script = if matches!(caso, Caso::SemDeclaracao) {
        String::new()
    } else {
        format!(
            "<script>objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','controlador_ajax.php?acao_ajax=unidade_auto_completar_outras&infra_hash={HASH}');</script>"
        )
    };
    format!(
        "<html><body><form id='frmBlocoCadastro' method='post'>\
        <input type='hidden' name='hdnIdBloco' value='{id}'>\
        <input type='text' name='txtUnidade' id='txtUnidade'>\
        <input type='hidden' name='hdnIdUnidade' id='hdnIdUnidade'>\
        <select name='selUnidades'>{opcoes}</select></form>{script}</body></html>"
    )
}
fn xml(caso: Caso) -> String {
    let itens = match caso {
        Caso::Noop => r#"<item id="007" descricao="DESTINO - Nome novo"/>"#,
        Caso::Ausente => r#"<item id="7" descricao="DESTINOS - Outro"/>"#,
        Caso::Ambiguo => {
            r#"<item id="7" descricao="DESTINO - Um"/><item id="8" descricao="DESTINO - Dois"/>"#
        }
        _ => r#"<item id="7" descricao="DESTINO - Área &amp; B"/>"#,
    };
    format!("<itens>{itens}</itens>")
}

fn despachar(
    db: &Connection,
    caso: Caso,
    metodo: &str,
    path: &str,
    acoes: &[(&str, &str)],
    query: &str,
    corpo: &str,
) -> (&'static str, &'static str, String) {
    match (metodo, path, acoes) {
        ("GET", "/sei/controlador.php", [("acao", "procedimento_controlar")])
            if corpo.is_empty() =>
        {
            ("200 OK", "text/html", controle())
        }
        ("GET", "/sei/controlador.php", [("acao", "bloco_assinatura_listar")])
            if corpo.is_empty() =>
        {
            ("200 OK", "text/html", lista(caso))
        }
        ("GET", "/sei/controlador.php", [("acao", "bloco_assinatura_alterar")])
            if corpo.is_empty()
                && query
                    .split('&')
                    .filter(|p| p.starts_with("id_bloco="))
                    .eq(["id_bloco=2195"]) =>
        {
            ("200 OK", "text/html", cadastro(db, caso))
        }
        (
            "POST",
            "/sei/controlador_ajax.php",
            [("acao_ajax", "unidade_auto_completar_outras")],
        ) if corpo == "palavras_pesquisa=DESTINO" => ("200 OK", "text/xml", xml(caso)),
        _ => {
            // Sentinela do simulador, não semântica SEI: qualquer requisição
            // inesperada altera estado independente e fica também na trilha.
            db.execute(
                "INSERT INTO destinos VALUES(99,'2195','MUTACAO','Inesperada')",
                [],
            )
            .unwrap();
            (
                "400 Bad Request",
                "text/html",
                "Unexpected request".to_owned(),
            )
        }
    }
}

fn servir(
    escuta: &TcpListener,
    parar: &AtomicBool,
    tls: &TlsAcceptor,
    caso: Caso,
) -> (Vec<String>, Vec<Linha>, Vec<Linha>) {
    let db = banco();
    let antes = snapshot(&db);
    let mut eventos = Vec::new();
    loop {
        let mut tcp = match escuta.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
                continue;
            }
            Err(e) => panic!("accept: {e}"),
        };
        tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
        let (connect, _, _) = bancada::pedido(&mut tcp);
        assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
        tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .unwrap();
        let mut canal = tls.accept(tcp).unwrap();
        let (bytes, metodo, _) = bancada::pedido(&mut canal);
        let (cabecalho, corpo) = std::str::from_utf8(&bytes)
            .unwrap()
            .split_once("\r\n\r\n")
            .unwrap();
        let alvo = cabecalho
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
        let (path, query) = alvo.split_once('?').unwrap_or((alvo, ""));
        let acoes: Vec<_> = query
            .split('&')
            .filter_map(|p| {
                let (k, v) = p.split_once('=')?;
                matches!(k, "acao" | "acao_ajax").then_some((k, v))
            })
            .collect();
        // Registra método e namespace ANTES de despachar; não grava URL/hash.
        let evento = match acoes.as_slice() {
            [(k, v)] => format!("{metodo} {path} {k}={v}"),
            _ => format!("{metodo} acao_invalida"),
        };
        eventos.push(evento.clone());
        let (status, mime, resposta) =
            despachar(&db, caso, &metodo, path, &acoes, query, corpo);
        let (charset, corpo_resposta) = if matches!(caso, Caso::Novo) && mime == "text/xml" {
            (
                "iso-8859-1",
                resposta
                    .chars()
                    .map(|c| u8::try_from(u32::from(c)).unwrap())
                    .collect::<Vec<_>>(),
            )
        } else {
            ("utf-8", resposta.into_bytes())
        };
        write!(
            canal,
            "HTTP/1.1 {status}\r\nContent-Type: {mime}; charset={charset}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            corpo_resposta.len()
        )
        .unwrap();
        canal.write_all(&corpo_resposta).unwrap();
        canal.flush().unwrap();
    }
    (eventos, antes, snapshot(&db))
}

fn conferir_trilha_e_estado(caso: Caso, eventos: &[String], antes: &[Linha], depois: &[Linha]) {
    assert_eq!(antes.len(), 3);
    assert_eq!(antes, depois, "{caso:?}: estado SQLite independente");
    let permitido = [
        "GET /sei/controlador.php acao=procedimento_controlar",
        "GET /sei/controlador.php acao=bloco_assinatura_listar",
        "GET /sei/controlador.php acao=bloco_assinatura_alterar",
        "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras",
    ];
    assert!(
        eventos.iter().all(|e| permitido.contains(&e.as_str())),
        "{caso:?}: {eventos:?}"
    );
    let consulta = eventos.iter().filter(|e| e.starts_with("POST ")).count();
    let esperada = matches!(
        caso,
        Caso::Novo | Caso::Noop | Caso::Ausente | Caso::Ambiguo
    );
    assert_eq!(consulta, usize::from(esperada), "{caso:?}");
    // Cada cenário distingue as etapas alcançadas, sem fixar ordem ou
    // multiplicidade dos GETs. A allowlist e o POST único seguem separados.
    let etapas_esperadas = match caso {
        Caso::SemPara | Caso::Confirmar => [false, false, false],
        Caso::OrigemErrada => [true, false, false],
        Caso::SemLink => [true, true, false],
        _ => [true, true, true],
    };
    for (etapa, esperada) in permitido[..3].iter().zip(etapas_esperadas) {
        assert_eq!(
            eventos.iter().any(|e| e.as_str() == *etapa),
            esperada,
            "{caso:?}: etapa {etapa}"
        );
    }
    if matches!(caso, Caso::SemPara | Caso::Confirmar) {
        assert_eq!(eventos, &[] as &[String]);
    }
}

fn conferir_saida(caso: Caso, saida: &std::process::Output) {
    if matches!(caso, Caso::SemPara | Caso::Confirmar) {
        assert_eq!(saida.status.code(), Some(2));
    } else if matches!(caso, Caso::Novo | Caso::Noop) {
        assert!(
            saida.status.success(),
            "{caso:?}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
        let noop = matches!(caso, Caso::Noop);
        assert_eq!(
            valor,
            json!({
                "bloco":"2195", "unidade":"ORIGEM",
                "destino": if noop { json!({"id":"007","nome":"Anterior"}) } else { json!({"id":"7","nome":"DESTINO - Área & B"}) },
                "atuais":[{"id":"007","nome":"Anterior"},{"id":"9","nome":"Outra"}],
                "ja_associada":noop,"mudaria":!noop,"alterado":false
            })
        );
    } else {
        assert_eq!(saida.status.code(), Some(1), "{caso:?}");
        assert_eq!(saida.stdout, Vec::<u8>::new());
        let erro = match caso {
            Caso::SemLink => "LinkDeBlocosAusente",
            Caso::OutroBloco => "Identidade",
            Caso::SemDeclaracao => "AutocompleteNaoDeclarado",
            Caso::Ausente => "DestinoNaoOferecido",
            Caso::Ambiguo => "DestinoAmbiguo",
            Caso::OrigemErrada => "UnidadeInesperada",
            _ => unreachable!(),
        };
        assert!(
            String::from_utf8_lossy(&saida.stderr).contains(erro),
            "{caso:?}"
        );
    }
}

#[test]
fn previa_destino_binario_trilha_e_estado_independentes() {
    for caso in [
        Caso::Novo,
        Caso::Noop,
        Caso::SemLink,
        Caso::OutroBloco,
        Caso::SemDeclaracao,
        Caso::Ausente,
        Caso::Ambiguo,
        Caso::OrigemErrada,
        Caso::SemPara,
        Caso::Confirmar,
    ] {
        let pasta = Pasta::nova();
        let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
        let origem = pasta.privado("origem", ORIGEM);
        let controle = pasta.privado(
            "url",
            &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
        );
        let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
        let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        escuta.set_nonblocking(true).unwrap();
        let porta = escuta.local_addr().unwrap().port();
        let parar = Arc::new(AtomicBool::new(false));
        let sinal = Arc::clone(&parar);
        let servidor = thread::spawn(move || {
            servir(
                &escuta,
                &sinal,
                &TlsAcceptor::new(identidade_tls).unwrap(),
                caso,
            )
        });
        let unidade = if matches!(caso, Caso::OrigemErrada) {
            "ERRADA"
        } else {
            "ORIGEM"
        };
        let mut args = vec!["--json", "--unidade", unidade, "bloco", "alterar", "2195"];
        if !matches!(caso, Caso::SemPara) {
            args.extend(["--para", "DESTINO"]);
        }
        if matches!(caso, Caso::Confirmar) {
            args.push("--confirmar");
        }
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env("IES_URL_CONTROLE_FILE", controle)
            .env("IES_COOKIE_FILE", cookie)
            .env("IES_ORIGEM_FILE", origem)
            .env("SSL_CERT_FILE", cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output();
        parar.store(true, Ordering::SeqCst);
        let (eventos, antes, depois) = servidor.join().unwrap();
        let saida = saida.unwrap();
        conferir_trilha_e_estado(caso, &eventos, &antes, &depois);
        conferir_saida(caso, &saida);
    }
}
