//! Testes E2E de `ies unidade desempenho` com `--orgao`, `--tipo`, `--detalhar` e paginação.
#![cfg(unix)]

use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::desempenho::{self, ItemComDetalhe, LinhaDetalhe, Orgao, Periodo, TipoCatalogo};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
#[path = "aies_acompanhamento_cli/rede.rs"]
mod rede;

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "unidade-desempenho-filtros";
const ACAO: &str = "gerar_estatisticas_desempenho_processos";
const DETALHAR: &str = "estatisticas_detalhar_desempenho";

fn banco() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("PPI").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    desempenho::registrar_orgaos(
        &mut db,
        &origem,
        CENARIO,
        "PPI",
        &[
            Orgao {
                valor: "0".into(),
                sigla: "ORGAO1".into(),
            },
            Orgao {
                valor: "1".into(),
                sigla: "TESTE".into(),
            },
        ],
    )
    .unwrap();
    desempenho::registrar_tipos_catalogo(
        &mut db,
        &origem,
        CENARIO,
        &[
            TipoCatalogo {
                id_tipo: "100000381".into(),
                descricao: "Acesso à Informação: Demanda do e-SIC".into(),
            },
            TipoCatalogo {
                id_tipo: "100000299".into(),
                descricao: "Segurança Institucional: Controle de Acesso/Garagem".into(),
            },
        ],
    )
    .unwrap();
    let tipos_hdn = "100000381±Acesso à Informação: Demanda do e-SIC¥100000299±Segurança Institucional: Controle de Acesso/Garagem";
    desempenho::registrar_filtrado(
        &mut db,
        &origem,
        CENARIO,
        "PPI",
        Periodo {
            de: "01/01/2026",
            ate: "31/12/2026",
            concluidos: false,
        },
        "0",
        tipos_hdn,
        &[ItemComDetalhe {
            tipo: "Acesso à Informação: Demanda do e-SIC".into(),
            quantidade: 65,
            tempo_medio: "1d 4h".into(),
            id_estatisticas: Some("535".into()),
            id_tipo_procedimento: Some("100000381".into()),
        }],
    )
    .unwrap();
    let linhas: Vec<_> = (1..=65)
        .map(|i| LinhaDetalhe {
            processo: format!("98190.{i:06}/2026-14"),
            id_procedimento: format!("{}", 11000 + i),
            abertura: "02/01/2026 10:00:00".into(),
            conclusao: "03/01/2026 14:00:00".into(),
            tempo: "1d 4h".into(),
        })
        .collect();
    desempenho::registrar_detalhes(&mut db, &origem, CENARIO, "535", "100000381", &linhas).unwrap();
    (db, origem)
}

fn escuta() -> TcpListener {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    escuta
}

fn rodar(args_lista: &[&[&str]]) -> (Vec<Output>, Vec<String>) {
    let pasta = fixture_tls::Pasta::nova();
    let (cert, identidade_tls) = fixture_tls::identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let indice = pasta.0.join("indice/desempenho.sqlite3");
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = escuta();
    let endereco = servidor.local_addr().unwrap();
    let proxy = escuta();
    let porta = proxy.local_addr().unwrap().port();
    let parar = AtomicBool::new(false);
    thread::scope(|escopo| {
        let backend = escopo.spawn(|| {
            let (db, instalacao) = banco();
            while let Some(mut canal) = rede::aceitar(&servidor, &parar) {
                anti_ies::atender_http(&mut canal, Some((&db, &instalacao, CENARIO))).unwrap();
            }
        });
        let identidade_tls = &identidade_tls;
        let ponte = escopo.spawn(|| {
            let tls = TlsAcceptor::new(identidade_tls.clone()).unwrap();
            let mut eventos = Vec::new();
            while let Some(mut tcp) = rede::aceitar(&proxy, &parar) {
                let (connect, _) = rede::ler_pedido(&mut tcp);
                assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
                tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                    .unwrap();
                let mut canal = tls.accept(tcp).unwrap();
                let (bytes, evento) = rede::ler_pedido(&mut canal);
                eventos.push(evento);
                let mut destino = TcpStream::connect(endereco).unwrap();
                destino.write_all(&bytes).unwrap();
                destino.shutdown(Shutdown::Write).unwrap();
                let mut resposta = Vec::new();
                destino.read_to_end(&mut resposta).unwrap();
                canal.write_all(&resposta).unwrap();
                canal.flush().unwrap();
            }
            eventos
        });
        let saidas: Vec<_> = args_lista
            .iter()
            .map(|args| {
                Command::new(env!("CARGO_BIN_EXE_ies"))
                    .args(*args)
                    .env("IES_URL_CONTROLE_FILE", &controle)
                    .env("IES_COOKIE_FILE", &cookie)
                    .env("IES_ORIGEM_FILE", &origem)
                    .env("SSL_CERT_FILE", &cert)
                    .env("IES_INDICE_FILE", &indice)
                    .env_remove("IES_SEM_INDICE")
                    .env("https_proxy", format!("http://127.0.0.1:{porta}"))
                    .env("HOME", &pasta.0)
                    .env_remove("HTTPS_PROXY")
                    .env_remove("ALL_PROXY")
                    .env_remove("all_proxy")
                    .env_remove("NO_PROXY")
                    .env_remove("no_proxy")
                    .env_remove("IES_CONFIG_FILE")
                    .env_remove("IES_CREDENCIAIS_FILE")
                    .output()
                    .unwrap()
            })
            .collect();
        parar.store(true, Ordering::SeqCst);
        let eventos = ponte.join().unwrap();
        backend.join().unwrap();
        (saidas, eventos)
    })
}

#[test]
fn desempenho_filtra_orgao_e_tipos_e_pagina_detalhamento() {
    let args_p2 = [
        "--json",
        "unidade",
        "desempenho",
        "--de",
        "2026-01-01",
        "--ate",
        "2026-12-31",
        "--orgao",
        "ORGAO1",
        "--tipo",
        "Demanda do e-SIC",
        "--tipo",
        "Garagem",
        "--detalhar",
        "--pagina",
        "2",
    ];
    let args_todas = [
        "--json",
        "unidade",
        "desempenho",
        "--de",
        "2026-01-01",
        "--ate",
        "2026-12-31",
        "--orgao",
        "0",
        "--tipo",
        "Demanda do e-SIC",
        "--tipo",
        "Garagem",
        "--detalhar",
        "--todas",
    ];
    let (saidas, eventos) = rodar(&[&args_p2, &args_todas]);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }

    let j_p2: serde_json::Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(j_p2["unidade"], "PPI");
    assert_eq!(j_p2["orgao"], "ORGAO1");
    assert_eq!(
        j_p2["tipos"],
        serde_json::json!([
            "Acesso à Informação: Demanda do e-SIC",
            "Segurança Institucional: Controle de Acesso/Garagem"
        ])
    );
    assert_eq!(j_p2["total"], 1);
    let det2 = &j_p2["itens"][0]["detalhes"];
    assert_eq!(det2["total_declarado"], 65);
    assert_eq!(
        det2["faixa_observada"],
        serde_json::json!({"inicio": 51, "fim": 65})
    );
    assert_eq!(det2["pagina_atual"], 2);
    assert_eq!(det2["processos"].as_array().unwrap().len(), 15);
    assert_eq!(det2["processos"][0]["processo"], "98190.000051/2026-14");

    let j_todas: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    let det_todas = &j_todas["itens"][0]["detalhes"];
    assert_eq!(det_todas["total_declarado"], 65);
    assert_eq!(
        det_todas["faixa_observada"],
        serde_json::json!({"inicio": 1, "fim": 65})
    );
    assert_eq!(det_todas["processos"].as_array().unwrap().len(), 65);
    assert_eq!(
        det_todas["processos"][64]["processo"],
        "98190.000065/2026-14"
    );

    assert_eq!(
        eventos,
        vec![
            "GET procedimento_controlar".to_owned(),
            format!("GET {ACAO}"),
            "POST sem_acao".to_owned(),
            "POST sem_acao".to_owned(),
            format!("POST {ACAO}"),
            format!("GET {DETALHAR}"),
            format!("POST {DETALHAR}"),
            format!("GET {ACAO}"),
            "POST sem_acao".to_owned(),
            "POST sem_acao".to_owned(),
            format!("POST {ACAO}"),
            format!("GET {DETALHAR}"),
            format!("POST {DETALHAR}"),
            format!("POST {DETALHAR}"),
        ]
    );
}
