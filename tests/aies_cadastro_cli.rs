//! E2E CLI <-> anti-IES <-> SQLite para `cadastro listar-tipos-documento-externo`
//! e `cadastro listar-hipoteses-legais`.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::criacao_processo::{self, TipoDeProcesso};
use iesei::documentos_simulados::{self as documentos, Processo as ProcessoDoc};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::pdf_externo::{self, Processo, TipoExterno};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

const ORIGEM: &str = "https://sei.test/sei";
const NUP: &str = "00001.000001/2026-01";
const CENARIO: &str = "cadastro-cli";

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

fn pedido(canal: &mut impl Read) -> (Vec<u8>, String) {
    let mut bytes = cabecalho(canal);
    let texto = std::str::from_utf8(&bytes).unwrap();
    let primeira = texto.lines().next().unwrap().to_owned();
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
    (bytes, primeira)
}

fn preparar_banco() -> (Connection, Instalacao) {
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
    criacao_processo::registrar(
        &banco,
        &instalacao,
        CENARIO,
        &TipoDeProcesso {
            id: "12".into(),
            nome: "Administração Geral: Ensaio".into(),
            id_assunto: "100".into(),
            assunto: "Assunto sintético".into(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "10".into(),
            numero: NUP.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    documentos::registrar_processo(
        &banco,
        &instalacao,
        CENARIO,
        &ProcessoDoc {
            id: "10".into(),
            nup: NUP.into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
    pdf_externo::semear(
        &banco,
        &instalacao,
        CENARIO,
        &Processo {
            id: "10".into(),
            nup: NUP.into(),
            unidade: "TESTE".into(),
        },
        &TipoExterno {
            id: "293".into(),
            nome: "Anexo".into(),
            limite_bytes: 10 * 1024 * 1024,
        },
    )
    .unwrap();
    (banco, instalacao)
}

fn acao_da_rota(rota: &str) -> String {
    let mut prefixo = String::new();
    for parte in rota.split(['?', '&']) {
        if let Some(acao) = parte.strip_prefix("acao=") {
            return acao.to_owned();
        }
        if let Some(acao) = parte.strip_prefix("acao_ajax=") {
            prefixo = acao.to_owned();
        }
    }
    prefixo
}

fn executar_jornada<T>(passos: impl FnOnce(&dyn Fn(&[&str]) -> Output) -> T) -> (T, Vec<String>) {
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
    let trilha = Arc::new(Mutex::new(Vec::new()));
    let registro = Arc::clone(&trilha);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identity).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("TLS exclusivamente de teste");
            let (bytes, primeira) = pedido(&mut canal);
            let metodo = primeira.split_whitespace().next().unwrap();
            let rota = primeira.split_whitespace().nth(1).unwrap();
            let acao = acao_da_rota(rota);
            let mut backend = TcpStream::connect(destino).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            let status = String::from_utf8_lossy(&resposta)
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("?")
                .to_owned();
            registro
                .lock()
                .unwrap()
                .push(format!("{metodo} {acao}: {status}"));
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

    let resultado = passos(&comando);
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    simulador.join().unwrap();
    let trilha = trilha.lock().unwrap().clone();
    (resultado, trilha)
}

#[test]
fn cli_lista_tipos_externos_extensoes_conferencias_e_hipoteses_legais() {
    let (saidas, trilha) = executar_jornada(|comando| {
        [
            comando(&[
                "--json",
                "cadastro",
                "listar-tipos-documento-externo",
                "--processo",
                NUP,
            ]),
            comando(&[
                "--json",
                "cadastro",
                "listar-tipos-documento-externo",
                "--processo",
                NUP,
            ]),
            comando(&["--json", "cadastro", "listar-hipoteses-legais"]),
            comando(&["--json", "cadastro", "listar-hipoteses-legais"]),
            comando(&[
                "--json",
                "cadastro",
                "listar-hipoteses-legais",
                "--processo",
                NUP,
            ]),
            comando(&[
                "--json",
                "--unidade",
                "OUTRA",
                "cadastro",
                "listar-hipoteses-legais",
            ]),
        ]
    });
    for (i, saida) in saidas[..5].iter().enumerate() {
        assert!(
            saida.status.success(),
            "comando {i} falhou: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert!(!saidas[5].status.success());

    let ext_frio: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    let ext_quente: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(ext_frio["processo"], NUP);
    assert_eq!(ext_frio["unidade"], "TESTE");
    assert_eq!(
        ext_frio["tipos"],
        serde_json::json!([{"id": "293", "nome": "Anexo"}])
    );
    assert_eq!(ext_frio["total"], 1);
    assert_eq!(
        ext_frio["tipos_conferencia"],
        serde_json::json!([
            {"id": "1", "nome": "Documento original"},
            {"id": "4", "nome": "Cópia simples"}
        ])
    );
    assert_eq!(
        ext_frio["extensoes_permitidas"],
        serde_json::json!([
            {"extensao": "pdf", "limite_mb": 10, "limite_bytes": 10 * 1024 * 1024},
            {"extensao": "html", "limite_mb": 10, "limite_bytes": 10 * 1024 * 1024},
            {"extensao": "txt", "limite_mb": 10, "limite_bytes": 10 * 1024 * 1024},
        ])
    );
    assert!(
        ext_quente["requisicoes"].as_u64().unwrap() < ext_frio["requisicoes"].as_u64().unwrap(),
        "índice deve reduzir reabertura externa: frio={} quente={}",
        ext_frio["requisicoes"],
        ext_quente["requisicoes"]
    );

    let hip_sem_proc_frio: Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    let hip_sem_proc_quente: Value = serde_json::from_slice(&saidas[3].stdout).unwrap();
    let hip_com_proc: Value = serde_json::from_slice(&saidas[4].stdout).unwrap();
    let esperado_hip = serde_json::json!([
        {"id": "031", "nome": "Base A", "opcao": "031#Base A"},
        {"id": "31", "nome": "Base B", "opcao": "31#Base B"},
    ]);
    assert_eq!(hip_sem_proc_frio["unidade"], "TESTE");
    assert!(hip_sem_proc_frio["processo"].is_null());
    assert_eq!(hip_sem_proc_frio["nivel"], "restrito");
    assert_eq!(hip_sem_proc_frio["hipoteses"], esperado_hip);
    assert_eq!(hip_sem_proc_frio["total"], 2);
    assert!(
        hip_sem_proc_quente["requisicoes"].as_u64().unwrap()
            <= hip_sem_proc_frio["requisicoes"].as_u64().unwrap(),
        "frio={} quente={}",
        hip_sem_proc_frio["requisicoes"],
        hip_sem_proc_quente["requisicoes"]
    );
    assert_eq!(hip_com_proc["processo"], NUP);
    assert_eq!(hip_com_proc["hipoteses"], esperado_hip);
    assert_eq!(
        trilha
            .iter()
            .filter(|p| {
                p.starts_with("POST documento_receber:")
                    || p.starts_with("POST procedimento_gerar:")
            })
            .count(),
        0,
        "listagens não podem postar criação: {trilha:?}"
    );
}

#[test]
fn cli_lista_prioridades_legais() {
    let (saidas, trilha) = executar_jornada(|comando| {
        [
            comando(&["--json", "cadastro", "listar-prioridades"]),
            comando(&["--json", "cadastro", "listar-prioridades"]),
            comando(&[
                "--json",
                "--unidade",
                "OUTRA",
                "cadastro",
                "listar-prioridades",
            ]),
        ]
    });
    assert!(
        saidas[0].status.success(),
        "frio falhou: {}",
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    assert!(
        saidas[1].status.success(),
        "quente falhou: {}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    assert!(!saidas[2].status.success());

    let frio: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    let quente: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    let esperado = serde_json::json!([
        {"id": "1", "nome": "Pessoa com Deficiência - PcD"},
        {"id": "2", "nome": "Idoso com mais de 80 anos - ESPECIAL"},
    ]);
    assert_eq!(frio["unidade"], "TESTE");
    assert_eq!(frio["prioridades"], esperado);
    assert_eq!(frio["total"], 2);
    assert_eq!(frio["requisicoes"], 3);
    assert_eq!(quente["unidade"], "TESTE");
    assert_eq!(quente["prioridades"], esperado);
    assert_eq!(quente["total"], 2);
    assert_eq!(quente["requisicoes"], 2);
    assert_eq!(
        trilha
            .iter()
            .filter(|p| p.starts_with("POST procedimento_gerar:"))
            .count(),
        0,
        "listar-prioridades não pode postar criação: {trilha:?}"
    );
}
