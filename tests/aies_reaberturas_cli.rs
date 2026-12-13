#![cfg(unix)]
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::conclusoes::{self, ReaberturaProgramada};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

#[path = "aies_acompanhamento_cli/rede.rs"]
mod rede;
use rede::{aceitar, ler_pedido};

const ORIGEM: &str = "https://sei.treinamento.unb.br/sei";
const CENARIO: &str = "reaberturas-cli";

fn banco_com_reaberturas(qtd: usize) -> (Connection, Instalacao, Vec<String>) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    let mut nups = Vec::new();
    for i in 1..=qtd {
        let id = i.to_string();
        let nup = format!("00001.{i:06}/2026-01");
        processos::guardar(
            &mut db,
            &origem,
            CENARIO,
            &ProcessoSimulado {
                id: id.clone(),
                numero: nup.clone(),
                unidade_origem: "TESTE".into(),
                aberto_em: vec![],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        conclusoes::registrar_reabertura(
            &db,
            &origem,
            CENARIO,
            &id,
            "TESTE",
            "concluir",
            &ReaberturaProgramada::Dias {
                dias: 5,
                uteis: false,
            },
        )
        .unwrap();
        nups.push(nup);
    }
    (db, origem, nups)
}

fn executar(
    db: Connection,
    origem: Instalacao,
    comandos: &[&[&str]],
) -> (
    Vec<Output>,
    Vec<String>,
    Vec<conclusoes::ReaberturaProgramadaNaUnidade>,
) {
    let pasta = Pasta::nova();
    let (p_cert, pkcs) = identidade(&pasta.0, "sei.treinamento.unb.br");
    let p_orig = pasta.privado("origem", ORIGEM);
    let p_cookie = pasta.privado("cookie", "PHPSESSID=teste");
    let p_ctrl = pasta.privado(
        "controle",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let p_indice = pasta.0.join("indice/ies.sqlite3");

    let escuta = TcpListener::bind("127.0.0.1:0").unwrap();
    escuta.set_nonblocking(true).unwrap();
    let endereco = escuta.local_addr().unwrap();

    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();

    let parar = Arc::new(AtomicBool::new(false));
    let parar_srv = Arc::clone(&parar);
    let orig_srv = origem.clone();
    let srv = thread::spawn(move || {
        while let Some(mut canal) = aceitar(&escuta, &parar_srv) {
            atender_http(&mut canal, Some((&db, &orig_srv, CENARIO))).unwrap();
        }
        conclusoes::listar_reaberturas_unidade(&db, &orig_srv, CENARIO, "TESTE").unwrap()
    });

    let eventos = Arc::new(Mutex::new(Vec::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(pkcs).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            let (connect, _) = ler_pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.treinamento.unb.br:443"));
            tcp.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                .unwrap();
            let Ok(mut canal) = tls.accept(tcp) else {
                continue;
            };
            let (bytes, evento) = ler_pedido(&mut canal);
            eventos_proxy.lock().unwrap().push(evento);
            let mut backend = TcpStream::connect(endereco).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
            let _: Result<(), _> = canal.get_mut().shutdown(Shutdown::Both);
        }
    });

    let mut saidas = Vec::new();
    for args in comandos {
        let out = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(*args)
            .env("HTTPS_PROXY", format!("http://127.0.0.1:{porta}"))
            .env("SSL_CERT_FILE", &p_cert)
            .env("IES_ORIGEM_FILE", &p_orig)
            .env("IES_COOKIE_FILE", &p_cookie)
            .env("IES_URL_CONTROLE_FILE", &p_ctrl)
            .env("IES_INDICE_FILE", &p_indice)
            .output()
            .unwrap();
        saidas.push(out);
    }

    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    let restantes = srv.join().unwrap();
    let trilha = eventos.lock().unwrap().clone();
    (saidas, trilha, restantes)
}

#[test]
fn listar_reaberturas_vazia_e_efetivadas() {
    let (db, origem, _) = banco_com_reaberturas(0);
    let (saidas, trilha, _) = executar(
        db,
        origem,
        &[
            &["unidade", "listar-reaberturas", "--json"],
            &["unidade", "listar-reaberturas", "--efetivadas", "--json"],
        ],
    );
    assert!(
        saidas[0].status.success(),
        "{}",
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    assert!(
        saidas[1].status.success(),
        "{}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    let j0: serde_json::Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(j0["total_declarado"], 0);
    assert_eq!(j0["efetivadas"], false);
    assert_eq!(j0["itens"], serde_json::json!([]));
    let j1: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(j1["total_declarado"], 0);
    assert_eq!(j1["efetivadas"], true);
    assert!(
        trilha
            .iter()
            .any(|e| e == "POST reabertura_programada_listar")
    );
}

#[test]
fn previa_confirmacao_e_releitura_de_cancelar_reabertura() {
    let (db, origem, nups) = banco_com_reaberturas(2);
    let nup0 = nups[0].as_str();
    let (saidas, trilha, restantes) = executar(
        db,
        origem,
        &[
            &["unidade", "listar-reaberturas", "--json"],
            &["processo", "cancelar-reabertura", nup0, "--json"],
            &[
                "processo",
                "cancelar-reabertura",
                nup0,
                "--confirmar",
                "--json",
            ],
            &[
                "processo",
                "cancelar-reabertura",
                nup0,
                "--confirmar",
                "--json",
            ],
            &["unidade", "listar-reaberturas", "--json"],
        ],
    );
    for (i, s) in saidas.iter().enumerate() {
        assert!(
            s.status.success(),
            "cmd {i} stderr: {}",
            String::from_utf8_lossy(&s.stderr)
        );
    }
    let lista0: serde_json::Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(lista0["total_declarado"], 2);
    let previa: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(previa["encontrada"], true);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    let conf: serde_json::Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    assert_eq!(conf["encontrada"], true);
    assert_eq!(conf["confirmado"], true);
    assert_eq!(conf["alterado"], true);
    let noop: serde_json::Value = serde_json::from_slice(&saidas[3].stdout).unwrap();
    assert_eq!(noop["encontrada"], false);
    assert_eq!(noop["ja_estava"], true);
    assert_eq!(noop["alterado"], false);
    let lista1: serde_json::Value = serde_json::from_slice(&saidas[4].stdout).unwrap();
    assert_eq!(lista1["total_declarado"], 1);
    assert_eq!(lista1["itens"][0]["processo"], nups[1]);
    let posts_excl = trilha
        .iter()
        .filter(|e| *e == "POST reabertura_programada_excluir")
        .count();
    assert_eq!(posts_excl, 1);
    assert_eq!(restantes.len(), 1);
    assert_eq!(restantes[0].nup, nups[1]);
}

#[test]
fn paginacao_e_cancelamento_na_pagina_2_de_reaberturas() {
    let (db, origem, nups) = banco_com_reaberturas(55);
    let nup55 = nups[54].as_str();
    let (saidas, _, restantes) = executar(
        db,
        origem,
        &[
            &["unidade", "listar-reaberturas", "--pagina", "2", "--json"],
            &["unidade", "listar-reaberturas", "--todas", "--json"],
            &[
                "processo",
                "cancelar-reabertura",
                nup55,
                "--confirmar",
                "--json",
            ],
            &["unidade", "listar-reaberturas", "--todas", "--json"],
        ],
    );
    for (i, s) in saidas.iter().enumerate() {
        assert!(
            s.status.success(),
            "cmd {i} stderr: {}",
            String::from_utf8_lossy(&s.stderr)
        );
    }
    let p2: serde_json::Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(p2["pagina_atual"], 2);
    assert_eq!(p2["itens"].as_array().unwrap().len(), 5);
    let todas: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(todas["total_declarado"], 55);
    assert_eq!(todas["itens"].as_array().unwrap().len(), 55);
    let conf: serde_json::Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    assert_eq!(conf["alterado"], true);
    let todas_pos: serde_json::Value = serde_json::from_slice(&saidas[3].stdout).unwrap();
    assert_eq!(todas_pos["total_declarado"], 54);
    assert_eq!(restantes.len(), 54);
}
