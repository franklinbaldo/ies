#![cfg(unix)]

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

use bancada::pedido;
use fixture_tls::{Pasta, identidade};
use native_tls::TlsAcceptor;
use serde_json::Value;
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const HOST: &str = "sei.test";
const ORIGEM: &str = "https://sei.test/sei";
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

struct PaginaFixture<'a> {
    idx: usize,
    linhas: &'a [(usize, &'a str)],
    total: usize,
    inicio: usize,
    fim: usize,
}

fn html_controle(rec: &PaginaFixture<'_>, ger: &PaginaFixture<'_>) -> String {
    let rec_rows: String = rec
        .linhas
        .iter()
        .map(|(id, nup)| {
            format!("<tr id='P{id}'><td><a class='processoVisualizado'>{nup}</a></td></tr>")
        })
        .collect();
    let ger_rows: String = ger
        .linhas
        .iter()
        .map(|(id, nup)| {
            format!("<tr id='P{id}'><td><a class='processoVisualizado'>{nup}</a></td></tr>")
        })
        .collect();
    let link_sob = format!(
        "<a href='controlador.php?acao=procedimento_sobrestado_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>Sobrestados</a>"
    );
    format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>{link_sob}\
         <form id='frmProcedimentoControlar' method='post' action='controlador.php?acao=procedimento_controlar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
         <input type='hidden' id='hdnTipoVisualizacao' name='hdnTipoVisualizacao' value='R'>\
         <input type='hidden' id='hdnRecebidosPaginaAtual' name='hdnRecebidosPaginaAtual' value='{}'>\
         <input type='hidden' id='hdnGeradosPaginaAtual' name='hdnGeradosPaginaAtual' value='{}'>\
         <input type='hidden' id='hdnRecebidosHashCriterios' name='hdnRecebidosHashCriterios' value='rec-hash'>\
         <input type='hidden' id='hdnGeradosHashCriterios' name='hdnGeradosHashCriterios' value='ger-hash'>\
         <input type='text' id='txtBloco' name='txtBloco' value=''>\
         <a id='lnkRecebidosProximaPaginaSuperior'>»</a>\
         <a id='lnkGeradosProximaPaginaSuperior'>»</a>\
         <table id='tblProcessosRecebidos' class='tabelaControle'>\
         <caption>Processos Recebidos ({} registros - {} a {}):</caption>{rec_rows}</table>\
         <table id='tblProcessosGerados' class='tabelaControle'>\
         <caption>Processos Gerados ({} registros - {} a {}):</caption>{ger_rows}</table>\
         </form></body></html>",
        rec.idx, ger.idx, rec.total, rec.inicio, rec.fim, ger.total, ger.inicio, ger.fim,
    )
}

fn html_sobrestados(
    pagina_idx: usize,
    linhas: &[(usize, &str)],
    total: usize,
    inicio: usize,
    fim: usize,
) -> String {
    let cols = [
        "",
        "Processo",
        "Usuário",
        "Data de Sobrestamento",
        "Motivo",
        "Vinculação",
        "Ações",
    ]
    .map(|c| format!("<th>{c}</th>"))
    .join("");
    let rows: String = linhas
        .iter()
        .map(|(id, nup)| {
            format!(
                "<tr><td><input type='checkbox' value='{id}'></td>\
                 <td><a onclick=\"abrirProcesso('controlador.php?acao=procedimento_trabalhar&amp;acao_origem=procedimento_sobrestado_listar&amp;id_procedimento={id}');\">{nup}</a></td>\
                 <td>usr</td><td>01/12/2026 10:00:00</td><td>Motivo {id}</td><td>&nbsp;</td><td></td></tr>"
            )
        })
        .collect();
    let paginador = format!(
        "<select id='selInfraPaginacaoSuperior' onchange=\"infraAcaoPaginar('=',this.value,'Infra',null);\">\
         <option value='0'{}>1</option><option value='1'{}>2</option></select>\
         <a id='lnkInfraProximaPaginaSuperior' onclick=\"infraAcaoPaginar('+',0,'Infra',null);\">»</a>",
        if pagina_idx == 0 {
            " selected='selected'"
        } else {
            ""
        },
        if pagina_idx == 1 {
            " selected='selected'"
        } else {
            ""
        },
    );
    format!(
        "<html><body><a id='lnkInfraUnidade'>TESTE</a>\
         <div id='divInfraBarraLocalizacao'><h1>Processos Sobrestados</h1></div>\
         <form id='frmProcedimentoSobrestar' method='post' action='controlador.php?acao=procedimento_sobrestado_listar&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={HASH}'>\
         <input type='hidden' id='hdnInfraPaginaAtual' name='hdnInfraPaginaAtual' value='{pagina_idx}'>\
         <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{}'>\
         <div id='divInfraAreaPaginacaoSuperior'>{paginador}</div>\
         <div id='divInfraAreaTabela'><table summary='Tabela de Processos.'>\
         <caption>Lista de Processos ({total} registros - {inicio} a {fim}):</caption>\
         <tr>{cols}</tr>{rows}</table></div>\
         <div id='divInfraAreaPaginacaoInferior'></div></form></body></html>",
        linhas.len(),
    )
}

fn responder_http(canal: &mut impl Write, corpo: &str) {
    let bytes = corpo.as_bytes();
    let cab = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    canal.write_all(cab.as_bytes()).unwrap();
    canal.write_all(bytes).unwrap();
    canal.flush().unwrap();
}

#[test]
fn recebidos_gerados_e_sobrestados_todas_percorrem_todas_as_paginas_e_recusam_duplicado() {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, HOST);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH}"
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=TODAS");

    let g1 = PaginaFixture {
        idx: 0,
        linhas: &[(201, "G-1")],
        total: 1,
        inicio: 1,
        fim: 1,
    };
    let r1 = PaginaFixture {
        idx: 0,
        linhas: &[(101, "N-1")],
        total: 1,
        inicio: 1,
        fim: 1,
    };
    let respostas = vec![
        // 1. recebidos --todas: inicial na pag 2 -> volta p/ 1 -> pag 2 -> pag 3
        html_controle(
            &PaginaFixture {
                idx: 1,
                linhas: &[(103, "N-3"), (104, "N-4")],
                total: 5,
                inicio: 3,
                fim: 4,
            },
            &g1,
        ),
        html_controle(
            &PaginaFixture {
                idx: 0,
                linhas: &[(101, "N-1"), (102, "N-2")],
                total: 5,
                inicio: 1,
                fim: 2,
            },
            &g1,
        ),
        html_controle(
            &PaginaFixture {
                idx: 1,
                linhas: &[(103, "N-3"), (104, "N-4")],
                total: 5,
                inicio: 3,
                fim: 4,
            },
            &g1,
        ),
        html_controle(
            &PaginaFixture {
                idx: 2,
                linhas: &[(105, "N-5")],
                total: 5,
                inicio: 5,
                fim: 5,
            },
            &g1,
        ),
        // 2. gerados --todas: 2 paginas + --saida
        html_controle(
            &r1,
            &PaginaFixture {
                idx: 0,
                linhas: &[(201, "G-1"), (202, "G-2")],
                total: 3,
                inicio: 1,
                fim: 2,
            },
        ),
        html_controle(
            &r1,
            &PaginaFixture {
                idx: 1,
                linhas: &[(203, "G-3")],
                total: 3,
                inicio: 3,
                fim: 3,
            },
        ),
        // 3. sobrestados --todas: Controle GET + Sobrestados GET (p1) + POST (p2)
        html_controle(&r1, &g1),
        html_sobrestados(0, &[(301, "S-1"), (302, "S-2")], 3, 1, 2),
        html_sobrestados(1, &[(303, "S-3")], 3, 3, 3),
        // 4. recebidos --todas com duplicado entre paginas -> erro
        html_controle(
            &PaginaFixture {
                idx: 0,
                linhas: &[(101, "N-1"), (102, "N-2")],
                total: 3,
                inicio: 1,
                fim: 2,
            },
            &g1,
        ),
        html_controle(
            &PaginaFixture {
                idx: 1,
                linhas: &[(102, "N-2")],
                total: 3,
                inicio: 3,
                fim: 3,
            },
            &g1,
        ),
    ];

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);

    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut idx = 0usize;
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let _ = pedido(&mut canal);
            let corpo = respostas.get(idx).expect("requisição além do esperado");
            idx += 1;
            responder_http(&mut canal, corpo);
        }
        assert_eq!(
            idx,
            respostas.len(),
            "nem todas as respostas foram consumidas"
        );
    });

    let run = |args: &[&str]| rodar(&pasta, &cert, &controle, &origem, &cookie, porta, args);

    let rec_out = run(&["--json", "unidade", "recebidos", "--todas"]);
    assert!(
        rec_out.status.success(),
        "{}",
        String::from_utf8_lossy(&rec_out.stderr)
    );
    let rec: Value = serde_json::from_slice(&rec_out.stdout).unwrap();
    assert_eq!(rec["total_declarado"], 5);
    assert_eq!(rec["faixa_observada"]["inicio"], 1);
    assert_eq!(rec["faixa_observada"]["fim"], 5);
    assert_eq!(rec["processos"].as_array().unwrap().len(), 5);

    let saida_path = pasta.0.join("gerados-todas.json");
    let ger_out = run(&[
        "--json",
        "unidade",
        "gerados",
        "--todas",
        "--saida",
        saida_path.to_str().unwrap(),
    ]);
    assert!(
        ger_out.status.success(),
        "{}",
        String::from_utf8_lossy(&ger_out.stderr)
    );
    let ger: Value = serde_json::from_slice(&ger_out.stdout).unwrap();
    assert_eq!(ger["total_declarado"], 3);
    assert_eq!(ger["faixa_observada"]["fim"], 3);
    assert_eq!(ger["processos"].as_array().unwrap().len(), 3);
    assert!(saida_path.exists());

    let sob_out = run(&["--json", "unidade", "sobrestados", "--todas"]);
    assert!(
        sob_out.status.success(),
        "{}",
        String::from_utf8_lossy(&sob_out.stderr)
    );
    let sob: Value = serde_json::from_slice(&sob_out.stdout).unwrap();
    assert_eq!(sob["total_declarado"], 3);
    assert_eq!(sob["faixa_observada"]["fim"], 3);
    assert_eq!(sob["sobrestados"].as_array().unwrap().len(), 3);

    let dup_out = run(&["--json", "unidade", "recebidos", "--todas"]);
    assert!(!dup_out.status.success());
    assert!(String::from_utf8_lossy(&dup_out.stderr).contains("repetido"));

    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
}
