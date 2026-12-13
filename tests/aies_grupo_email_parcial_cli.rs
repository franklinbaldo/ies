#![cfg(unix)]

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

use anti_ies::atender_http;
use bancada::pedido;
use fixture_tls::{Pasta, identidade};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const HOST: &str = "sei.test";
const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "grupo-email-parcial";
const HASH: &str = "4444444444444444444444444444444444444444444444444444444444444444";

fn aceitar(escuta: &TcpListener, parar: &AtomicBool) -> Option<TcpStream> {
    loop {
        match escuta.accept() {
            Ok((conexao, peer)) => {
                assert!(peer.ip().is_loopback());
                conexao
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                conexao
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(conexao);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::SeqCst) {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}

fn rodar(
    pasta: &Pasta,
    cert: &Path,
    controle: &Path,
    origem: &Path,
    cookie: &Path,
    porta: u16,
    args: &[&str],
) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("HTTPS_PROXY", format!("http://127.0.0.1:{porta}"))
        .env("SSL_CERT_FILE", cert)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
        .output()
        .unwrap()
}

fn json_ok(saida: &Output) -> Value {
    assert!(
        saida.status.success(),
        "falha inesperada: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn alteracao_parcial_preserva_campos_e_recusa_no_op_antes_do_post() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, HOST);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=PARCIAL");

    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let destino = escuta.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);

    let servidor = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        banco_cassettes::guardar(
            &mut banco,
            CENARIO,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        banco
            .execute(
                "INSERT INTO sim_grupo_email_catalogo (origem, cenario, unidade, proximo_id) VALUES (?1, ?2, ?3, 1)",
                rusqlite::params![instalacao.url_base(), CENARIO, "TESTE"],
            )
            .unwrap();
        while let Some(mut cliente) = aceitar(&escuta, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let sinal_proxy = Arc::clone(&parar);
    let trilha = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
    let registro = Arc::clone(&trilha);

    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &sinal_proxy) {
            let (connect, _, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, acao) = pedido(&mut canal);
            registro.lock().unwrap().push((metodo, acao.clone()));
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            if acao == "procedimento_controlar" {
                let texto = String::from_utf8(resposta).unwrap();
                let (cab, corpo) = texto.split_once("\r\n\r\n").unwrap();
                let link = format!(
                    "<a href='controlador.php?acao=grupo_email_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>Grupos de E-mail</a>"
                );
                let novo_corpo = corpo.replacen("</body>", &format!("{link}</body>"), 1);
                let mut novo_cab = Vec::new();
                for linha in cab.split("\r\n") {
                    if linha.to_ascii_lowercase().starts_with("content-length:") {
                        novo_cab.push(format!("Content-Length: {}", novo_corpo.len()));
                    } else {
                        novo_cab.push(linha.to_owned());
                    }
                }
                let completo = format!("{}\r\n\r\n{novo_corpo}", novo_cab.join("\r\n"));
                canal.write_all(completo.as_bytes()).unwrap();
            } else {
                canal.write_all(&resposta).unwrap();
            }
            canal.flush().unwrap();
        }
    });

    let run = |args: &[&str]| rodar(&pasta, &cert, &controle, &origem, &cookie, porta, args);

    let criado = json_ok(&run(&[
        "--json",
        "grupo-email",
        "criar",
        "--nome",
        "Equipe Base",
        "--descricao",
        "Desc Base",
        "--membro",
        "um@example.test=Um",
        "--membro",
        "dois@example.test=Dois",
        "--confirmar",
    ]));
    let id = criado["id"].as_str().unwrap().to_owned();

    // 1. Alterar somente --nome preserva descrição e membros.
    let alt_nome = json_ok(&run(&[
        "--json",
        "grupo-email",
        "alterar",
        &id,
        "--nome",
        "Equipe Nova",
        "--confirmar",
    ]));
    assert_eq!(alt_nome["nome"], "Equipe Nova");
    assert_eq!(alt_nome["descricao"], "Desc Base");
    assert_eq!(alt_nome["membros"], 2);

    // 2. Alterar somente --descricao preserva nome e membros.
    let alt_desc = json_ok(&run(&[
        "--json",
        "grupo-email",
        "alterar",
        &id,
        "--descricao",
        "Desc Nova",
        "--confirmar",
    ]));
    assert_eq!(alt_desc["nome"], "Equipe Nova");
    assert_eq!(alt_desc["descricao"], "Desc Nova");
    assert_eq!(alt_desc["membros"], 2);

    // 3. --adicionar preserva membros existentes.
    let alt_add = json_ok(&run(&[
        "--json",
        "grupo-email",
        "alterar",
        &id,
        "--adicionar",
        "tres@example.test=Três",
        "--confirmar",
    ]));
    assert_eq!(alt_add["membros"], 3);

    // 4. --remover e --adicionar combinados.
    let alt_comb = json_ok(&run(&[
        "--json",
        "grupo-email",
        "alterar",
        &id,
        "--remover",
        "um@example.test",
        "--adicionar",
        "quatro@example.test=Quatro",
        "--confirmar",
    ]));
    assert_eq!(alt_comb["membros"], 3);

    let obtido = json_ok(&run(&["--json", "grupo-email", "obter", &id]));
    let emails: Vec<_> = obtido["emails"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            (
                e["email"].as_str().unwrap().to_owned(),
                e["descricao"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        emails,
        vec![
            ("dois@example.test".to_owned(), "Dois".to_owned()),
            ("tres@example.test".to_owned(), "Três".to_owned()),
            ("quatro@example.test".to_owned(), "Quatro".to_owned()),
        ]
    );

    // 5. No-op e erros de --adicionar/--remover não disparam POST.
    let posts_antes = trilha
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, _)| m == "POST")
        .count();

    let noop = run(&[
        "grupo-email",
        "alterar",
        &id,
        "--nome",
        "Equipe Nova",
        "--confirmar",
    ]);
    assert!(!noop.status.success());
    assert!(String::from_utf8_lossy(&noop.stderr).contains("Nenhuma alteração efetiva"));

    let ausente = run(&[
        "grupo-email",
        "alterar",
        &id,
        "--remover",
        "nao@example.test",
        "--confirmar",
    ]);
    assert!(!ausente.status.success());

    let duplicado = run(&[
        "grupo-email",
        "alterar",
        &id,
        "--adicionar",
        "DOIS@example.test=Dup",
        "--confirmar",
    ]);
    assert!(!duplicado.status.success());

    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    servidor.join().unwrap();

    let posts_depois = trilha
        .lock()
        .unwrap()
        .iter()
        .filter(|(m, _)| m == "POST")
        .count();
    assert_eq!(
        posts_antes, posts_depois,
        "nenhum POST pode ocorrer nos erros"
    );
}
