//! E2E CLI <-> anti-IES <-> SQLite para paginação Infra dos catálogos de unidade.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::acompanhamentos::{self, GrupoDeAcompanhamento};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::blocos::{self, Pagina, Tipo};
use iesei::grupo_contato::{self, Escopo as EscopoContato, Grupo as GrupoContato, Membro};
use iesei::grupos_bloco::{self, Escopo as EscopoBloco, Grupo as GrupoBloco};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::{Connection, params};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "unidade-paginacao-cli";
const UNIDADE: &str = "TESTE";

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
            Err(e) => panic!("aceitar: {e}"),
        }
    }
}

fn cabecalho(fonte: &mut impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut byte = [0u8; 1];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 16_384);
        fonte.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
    }
    bytes
}

fn pedido(canal: &mut impl Read) -> Vec<u8> {
    let mut bytes = cabecalho(canal);
    let texto = std::str::from_utf8(&bytes).unwrap();
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (nome, valor) = linha.split_once(':')?;
            nome.eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000);
    let mut corpo = vec![0u8; tamanho];
    if tamanho > 0 {
        canal.read_exact(&mut corpo).unwrap();
    }
    bytes.extend(corpo);
    bytes
}

fn preparar_banco() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova(UNIDADE).unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();

    for i in 1..=55 {
        banco
            .execute(
                "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, descricao, conteudo_html)
                 VALUES (?1, ?2, ?3, ?4, ?5, '', ?6)",
                params![
                    ORIGEM,
                    CENARIO,
                    UNIDADE,
                    i.to_string(),
                    format!("TP {i}"),
                    format!("<p>Corpo {i}</p>"),
                ],
            )
            .unwrap();
    }

    let grupos_acomp: Vec<_> = (1..=55)
        .map(|i| GrupoDeAcompanhamento {
            id: i.to_string(),
            nome: format!("GA {i}"),
        })
        .collect();
    acompanhamentos::oferecer_grupos(&banco, &origem, CENARIO, UNIDADE, &grupos_acomp).unwrap();

    let grupos_contatos: Vec<_> = (1..=55)
        .map(|i| GrupoContato {
            id: i.to_string(),
            nome: format!("GC {i}"),
            descricao: format!("Desc {i}"),
            membros: vec![Membro {
                id: "020".into(),
                nome: "Entidade distinta".into(),
            }],
        })
        .collect();
    grupo_contato::semear(
        &mut banco,
        EscopoContato {
            instalacao: &origem,
            cenario: CENARIO,
            unidade: UNIDADE,
        },
        &grupos_contatos,
    )
    .unwrap();

    blocos::guardar(
        &mut banco,
        &origem,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 0,
            faixa: None,
            linhas: vec![],
        },
    )
    .unwrap();
    let grupos_blocos: Vec<_> = (1..=55)
        .map(|i| GrupoBloco {
            id: i.to_string(),
            nome: format!("GB {i}"),
        })
        .collect();
    grupos_bloco::semear(
        &mut banco,
        EscopoBloco {
            instalacao: &origem,
            cenario: CENARIO,
            unidade: UNIDADE,
        },
        &grupos_blocos,
    )
    .unwrap();

    (banco, origem)
}

fn executar(passos: impl FnOnce(&dyn Fn(&[&str]) -> Output)) {
    let pasta = Pasta::nova();
    let (cert, identity) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let chave = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{chave}={}",
            "4".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let indice = pasta.0.join("indice").join("ies.sqlite3");

    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let destino = escuta.local_addr().unwrap();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_sim = Arc::clone(&parar);
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = preparar_banco();
        while let Some(mut cliente) = aceitar(&escuta, &parar_sim) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identity).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("TLS exclusivamente de teste");
            let bytes = pedido(&mut canal);
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            canal.write_all(&resposta).unwrap();
            let _ = canal.shutdown();
            let _ = canal.get_mut().shutdown(Shutdown::Both);
        }
    });

    let comando = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .env("IES_INDICE_FILE", &indice)
            .output()
            .unwrap()
    };

    passos(&comando);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    simulador.join().unwrap();
}

fn json(saida: &Output) -> Value {
    assert!(
        saida.status.success(),
        "status {:?}\nstdout: {}\nstderr: {}",
        saida.status.code(),
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr),
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn cli_pagina_e_opera_itens_da_segunda_pagina_nos_quatro_catalogos() {
    executar(|cmd| {
        let tp_lista = json(&cmd(&["--json", "unidade", "listar-textos-padrao"]));
        assert_eq!(tp_lista["total_declarado"], 55);
        assert_eq!(tp_lista["itens"].as_array().unwrap().len(), 55);
        assert_eq!(
            tp_lista["faixa_observada"],
            serde_json::json!({ "inicio": 1, "fim": 55 })
        );
        assert_eq!(tp_lista["itens"][52]["id"], "53");

        let tp_obter = json(&cmd(&["--json", "texto-padrao", "obter", "53"]));
        assert_eq!(tp_obter["nome"], "TP 53");

        let tp_alt = json(&cmd(&[
            "--json",
            "texto-padrao",
            "alterar",
            "53",
            "--nome",
            "TP 53 Editado",
            "--confirmar",
        ]));
        assert_eq!(tp_alt["nome"], "TP 53 Editado");

        let tp_exc = json(&cmd(&[
            "--json",
            "texto-padrao",
            "excluir",
            "53",
            "--confirmar",
        ]));
        assert_eq!(tp_exc["excluido"], true);

        let ga_lista = json(&cmd(&["--json", "unidade", "listar-grupos-acompanhamento"]));
        assert_eq!(ga_lista["total_declarado"], 55);
        assert_eq!(ga_lista["itens"].as_array().unwrap().len(), 55);
        assert_eq!(ga_lista["itens"][52]["id"], "53");

        let ga_alt = json(&cmd(&[
            "--json",
            "grupo-acompanhamento",
            "alterar",
            "53",
            "--nome",
            "GA 53 Editado",
            "--confirmar",
        ]));
        assert_eq!(ga_alt["confirmado"], true);

        let ga_exc = json(&cmd(&[
            "--json",
            "grupo-acompanhamento",
            "excluir",
            "53",
            "--confirmar",
        ]));
        assert_eq!(ga_exc["excluido"], true);

        let gc_lista = json(&cmd(&["--json", "unidade", "listar-grupos-contatos"]));
        assert_eq!(gc_lista["total_declarado"], 55);
        assert_eq!(gc_lista["total_observado"], 55);
        assert_eq!(gc_lista["grupos"].as_array().unwrap().len(), 55);
        let gc_alvo = gc_lista["grupos"][52]["id"].as_str().unwrap().to_owned();
        let gc_nome = gc_lista["grupos"][52]["nome"].as_str().unwrap().to_owned();

        let gc_obter = json(&cmd(&["--json", "grupo-contato", "obter", &gc_alvo]));
        assert_eq!(gc_obter["nome"], gc_nome);

        let gc_alt = json(&cmd(&[
            "--json",
            "grupo-contato",
            "alterar",
            &gc_alvo,
            "--nome",
            "GC Pag2 Editado",
            "--confirmar",
        ]));
        assert_eq!(gc_alt["confirmado"], true);

        let gc_exc = json(&cmd(&[
            "--json",
            "grupo-contato",
            "excluir",
            &gc_alvo,
            "--confirmar",
        ]));
        assert_eq!(gc_exc["confirmado"], true);

        let gb_lista = json(&cmd(&["--json", "unidade", "listar-grupos-bloco"]));
        assert_eq!(gb_lista["total_declarado"], 55);
        assert_eq!(gb_lista["itens"].as_array().unwrap().len(), 55);
        assert_eq!(
            gb_lista["faixa_observada"],
            serde_json::json!({ "inicio": 1, "fim": 55 })
        );
        assert!(!gb_lista["itens"][52]["id"].as_str().unwrap().is_empty());

        let tp_p2 = json(&cmd(&[
            "--json",
            "unidade",
            "listar-textos-padrao",
            "--pagina",
            "2",
        ]));
        assert_eq!(tp_p2["pagina_atual"], 2);
        assert_eq!(
            tp_p2["faixa_observada"],
            serde_json::json!({ "inicio": 51, "fim": 54 })
        );
        assert_eq!(tp_p2["itens"].as_array().unwrap().len(), 4);

        let ga_p2 = json(&cmd(&[
            "--json",
            "unidade",
            "listar-grupos-acompanhamento",
            "--pagina",
            "2",
        ]));
        assert_eq!(ga_p2["pagina_atual"], 2);
        assert_eq!(
            ga_p2["faixa_observada"],
            serde_json::json!({ "inicio": 51, "fim": 54 })
        );
        assert_eq!(ga_p2["itens"].as_array().unwrap().len(), 4);

        let gc_p2 = json(&cmd(&[
            "--json",
            "unidade",
            "listar-grupos-contatos",
            "--pagina",
            "2",
        ]));
        assert_eq!(gc_p2["pagina_atual"], 2);
        assert_eq!(
            gc_p2["faixa_observada"],
            serde_json::json!({ "inicio": 51, "fim": 54 })
        );
        assert_eq!(gc_p2["grupos"].as_array().unwrap().len(), 4);

        let gb_p2 = json(&cmd(&[
            "--json",
            "unidade",
            "listar-grupos-bloco",
            "--pagina",
            "2",
        ]));
        assert_eq!(gb_p2["pagina_atual"], 2);
        assert_eq!(
            gb_p2["faixa_observada"],
            serde_json::json!({ "inicio": 51, "fim": 55 })
        );
        assert_eq!(gb_p2["itens"].as_array().unwrap().len(), 5);

        let gb_todas = json(&cmd(&[
            "--json",
            "unidade",
            "listar-grupos-bloco",
            "--todas",
        ]));
        assert!(gb_todas.get("pagina_atual").is_none());
        assert_eq!(gb_todas["itens"].as_array().unwrap().len(), 55);

        let fora = cmd(&["--json", "unidade", "listar-grupos-bloco", "--pagina", "9"]);
        assert!(!fora.status.success());
    });
}
