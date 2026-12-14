#![cfg(unix)]
use anti_ies::atender_http;
use iesei::atribuicoes::{self, Observacao, Usuario};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::{Connection, params};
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
const CENARIO: &str = "atribuicoes-cli";

fn banco_base() -> (Connection, Instalacao) {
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
    (db, origem)
}

fn semear_atribuicao(
    db: &mut Connection,
    origem: &Instalacao,
    id_proc: &str,
    nup: &str,
    login_atual: &str,
    usuarios: &[Usuario],
) {
    db.execute(
        "INSERT INTO sim_processo(origem,cenario,id_procedimento,nup,unidade)
         VALUES(?1,?2,?3,?4,'TESTE')",
        params![origem.url_base(), CENARIO, id_proc, nup],
    )
    .unwrap();
    db.execute(
        "INSERT INTO processo_simulado(origem,cenario,id_procedimento) VALUES(?1,?2,?3)",
        params![origem.url_base(), CENARIO, id_proc],
    )
    .unwrap();
    db.execute(
        "INSERT INTO processo_abertura(origem,cenario,id_procedimento,posicao,unidade)
         VALUES(?1,?2,?3,0,'TESTE')",
        params![origem.url_base(), CENARIO, id_proc],
    )
    .unwrap();
    atribuicoes::registrar(
        db,
        origem,
        CENARIO,
        id_proc,
        "TESTE",
        &Observacao {
            login_atual: login_atual.to_owned(),
            usuarios: usuarios.to_vec(),
        },
    )
    .unwrap();
}

fn executar(
    db: Connection,
    origem: Instalacao,
    comandos: &[&[&str]],
) -> (Vec<Output>, Vec<String>) {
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
    let srv = thread::spawn(move || {
        while let Some(mut canal) = aceitar(&escuta, &parar_srv) {
            atender_http(&mut canal, Some((&db, &origem, CENARIO))).unwrap();
        }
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
    srv.join().unwrap();
    (saidas, eventos.lock().unwrap().clone())
}

#[test]
fn listar_atribuicoes_vazio_multi_usuario_paginado_e_todas() {
    let (db_vazio, orig_vazio) = banco_base();
    let (saidas_v, ev_v) = executar(
        db_vazio,
        orig_vazio,
        &[&["unidade", "listar-atribuicoes", "--json"]],
    );
    assert!(saidas_v[0].status.success());
    let jv: serde_json::Value = serde_json::from_slice(&saidas_v[0].stdout).unwrap();
    assert_eq!(jv["total_declarado"], 0);
    assert_eq!(jv["requisicoes"], 1);
    assert_eq!(ev_v, ["GET procedimento_controlar"]);

    let (mut db, origem) = banco_base();
    let u1 = Usuario {
        id: "1001".into(),
        login: "alice".into(),
        nome: "Alice Silva".into(),
    };
    let u2 = Usuario {
        id: "1002".into(),
        login: "bob".into(),
        nome: "Bob Souza".into(),
    };
    let lista_u = vec![u1, u2];
    for i in 1..=52 {
        let id = format!("{}", 900 + i);
        let nup = format!("000{i:03}/2026-10");
        semear_atribuicao(&mut db, &origem, &id, &nup, "alice", &lista_u);
    }
    semear_atribuicao(&mut db, &origem, "999", "000999/2026-99", "bob", &lista_u);

    let (saidas, ev) = executar(
        db,
        origem,
        &[
            &["--json", "unidade", "listar-atribuicoes"],
            &[
                "--json",
                "unidade",
                "listar-atribuicoes",
                "--usuario",
                "alice",
                "--pagina",
                "2",
            ],
            &[
                "--json",
                "unidade",
                "listar-atribuicoes",
                "--usuario",
                "alice",
                "--todas",
            ],
            &[
                "--json",
                "unidade",
                "listar-atribuicoes",
                "--usuario",
                "inexistente",
            ],
        ],
    );

    assert!(
        saidas[0].status.success(),
        "s0={}",
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    let j0: serde_json::Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(j0["total_declarado"], 53);
    assert_eq!(j0["total_observado"], 51);
    assert_eq!(j0["usuarios"].as_array().map(Vec::len), Some(2));
    assert_eq!(j0["requisicoes"], 3);

    assert!(
        saidas[1].status.success(),
        "s1={}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    let j1: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(j1["total_declarado"], 52);
    assert_eq!(j1["total_observado"], 2);
    assert_eq!(
        j1["faixa_observada"],
        serde_json::json!({"inicio": 51, "fim": 52})
    );
    assert_eq!(j1["requisicoes"], 3);

    assert!(
        saidas[2].status.success(),
        "s2={}",
        String::from_utf8_lossy(&saidas[2].stderr)
    );
    let j2: serde_json::Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    assert_eq!(j2["total_declarado"], 52);
    assert_eq!(j2["total_observado"], 52);
    assert_eq!(j2["atribuicoes"].as_array().map(Vec::len), Some(52));
    assert_eq!(j2["requisicoes"], 4);

    assert!(!saidas[3].status.success());
    assert!(
        String::from_utf8_lossy(&saidas[3].stderr).contains("UsuarioNaoEncontrado"),
        "{}",
        String::from_utf8_lossy(&saidas[3].stderr)
    );
    assert!(ev.iter().any(|e| e == "GET procedimento_atribuicao_listar"));
}
