//! E2E CLI <-> anti-IES <-> SQLite para `ies bloco incluir BLOCO` com
//! múltiplos `--documento` e `--disponibilizar`.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::bloco_detalhe::{self, Detalhe};
use iesei::blocos::{self, Linha as LinhaBloco, Pagina, Tipo};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::editor_documento::{Oferta, registrar_oferta};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::{Connection, params};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::num::NonZeroU32;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bloco-incluir-lote";
const RECEPTOR: &str = "receptor";
const BLOCO_DISPONIVEL: &str = "2195";
const BLOCO_SEM_DESTINO: &str = "2196";
const NUP_A: &str = "00001.000001/2026-01";
const NUP_B: &str = "00001.000002/2026-02";
const DOC_1: &str = "0011392";
const DOC_2: &str = "0011393";
const DOC_3: &str = "0011394";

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

fn semear_doc(
    banco: &mut Connection,
    instalacao: &Instalacao,
    id_doc: &str,
    id_proc: &str,
    nup: &str,
    numero: &str,
) {
    documento_versoes::guardar(
        banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: id_doc.into(),
            id_procedimento: id_proc.into(),
            numero_processo: nup.into(),
            numero: numero.into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Ana".into(),
                unidade: "TESTE".into(),
                modificacao: "14/12/2026".into(),
                html_corpo: "<p>Corpo</p>".into(),
            }],
        },
    )
    .unwrap();
    registrar_oferta(
        banco,
        instalacao,
        CENARIO,
        id_doc,
        Oferta {
            editavel: true,
            assinaturas: 0,
        },
    )
    .unwrap();
}

fn preparar_banco() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    for (cenario, unidade) in [(CENARIO, "TESTE"), (RECEPTOR, "DEST")] {
        let vazia = TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap();
        banco_cassettes::guardar(
            &mut banco,
            cenario,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova(unidade).unwrap(),
                recebidos: vazia.clone(),
                gerados: vazia,
            },
        )
        .unwrap();
    }
    blocos::guardar(
        &mut banco,
        &instalacao,
        RECEPTOR,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 0,
            faixa: None,
            linhas: vec![],
        },
    )
    .unwrap();
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            linhas: vec![
                LinhaBloco {
                    numero: BLOCO_DISPONIVEL.into(),
                    estado: "Gerado".into(),
                    descricao: "Bloco para disponibilizar".into(),
                },
                LinhaBloco {
                    numero: BLOCO_SEM_DESTINO.into(),
                    estado: "Gerado".into(),
                    descricao: "Bloco sem destino".into(),
                },
            ],
        },
    )
    .unwrap();
    for numero in [BLOCO_DISPONIVEL, BLOCO_SEM_DESTINO] {
        bloco_detalhe::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &Detalhe {
                numero: numero.into(),
                tipo: Tipo::Assinatura,
                total: 0,
                faixa: None,
                itens: vec![],
            },
        )
        .unwrap();
        banco
            .execute(
                "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,?2,'assinatura',?3,?4)",
                params![ORIGEM, CENARIO, numero, format!("Desc {numero}")],
            )
            .unwrap();
        banco
            .execute(
                "INSERT INTO sim_bloco_geradora_sintetica VALUES(?1,?2,'assinatura',?3,'TESTE')",
                params![ORIGEM, CENARIO, numero],
            )
            .unwrap();
    }
    banco
        .execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,?2,'assinatura',?3,1,'110000002','DEST')",
            params![ORIGEM, CENARIO, BLOCO_DISPONIVEL],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO sim_bloco_vinculo_sintetico(origem,gerador,receptor,tipo,numero,destino)
             VALUES(?1,?2,?3,'assinatura',?4,'110000002')",
            params![ORIGEM, CENARIO, RECEPTOR, BLOCO_DISPONIVEL],
        )
        .unwrap();

    semear_doc(&mut banco, &instalacao, "50691", "10", NUP_A, DOC_1);
    semear_doc(&mut banco, &instalacao, "50692", "10", NUP_A, DOC_2);
    semear_doc(&mut banco, &instalacao, "50693", "20", NUP_B, DOC_3);
    (banco, instalacao)
}

fn acao_da_rota(rota: &str) -> String {
    for parte in rota.split(['?', '&']) {
        if let Some(acao) = parte.strip_prefix("acao=") {
            return acao.to_owned();
        }
    }
    String::new()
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
fn incluir_multiplos_documentos_e_disponibilizar_previa_confirmacao_e_recusas() {
    let (saidas, trilha) = executar_jornada(|comando| {
        vec![
            // 0: --processo com --disponibilizar é erro de uso (saída 2)
            comando(&[
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--processo",
                NUP_A,
                "--disponibilizar",
            ]),
            // 1: --documento repetido recusa antes do POST
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--documento",
                DOC_1,
                "--documento",
                DOC_1,
            ]),
            // 2: documentos de processos distintos recusam antes da escolha
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--documento",
                DOC_1,
                "--documento",
                DOC_3,
                "--confirmar",
            ]),
            // 3: prévia com 2 documentos + --disponibilizar
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--documento",
                DOC_1,
                "--documento",
                DOC_2,
                "--disponibilizar",
            ]),
            // 4: confirmação única com 2 documentos + --disponibilizar
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--documento",
                DOC_1,
                "--documento",
                DOC_2,
                "--disponibilizar",
                "--confirmar",
            ]),
            // 5: releitura independente do bloco
            comando(&["--json", "bloco", BLOCO_DISPONIVEL]),
            // 6: repetição idempotente sem novo POST
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_DISPONIVEL,
                "--documento",
                DOC_1,
                "--documento",
                DOC_2,
                "--disponibilizar",
                "--confirmar",
            ]),
            // 7: bloco sem destino recusa --disponibilizar sem incluir nem gravar parcial
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_SEM_DESTINO,
                "--documento",
                DOC_1,
                "--documento",
                DOC_2,
                "--disponibilizar",
                "--confirmar",
            ]),
            // 8: confirmação dos 2 documentos sem --disponibilizar em bloco sem destino
            comando(&[
                "--json",
                "bloco",
                "incluir",
                BLOCO_SEM_DESTINO,
                "--documento",
                DOC_1,
                "--documento",
                DOC_2,
                "--confirmar",
            ]),
            // 9: releitura do segundo bloco comprova estado Gerado e ambos os documentos
            comando(&["--json", "bloco", BLOCO_SEM_DESTINO]),
        ]
    });

    assert_eq!(saidas[0].status.code(), Some(2));
    assert!(!saidas[1].status.success());
    assert!(!saidas[2].status.success());
    assert!(
        saidas[3].status.success(),
        "previa falhou: {}",
        String::from_utf8_lossy(&saidas[3].stderr)
    );
    assert!(
        saidas[4].status.success(),
        "confirmar+disponibilizar falhou: {}",
        String::from_utf8_lossy(&saidas[4].stderr)
    );
    assert!(saidas[5].status.success());
    assert!(
        saidas[6].status.success(),
        "idempotencia falhou: {}",
        String::from_utf8_lossy(&saidas[6].stderr)
    );
    assert!(
        !saidas[7].status.success(),
        "bloco sem destino não pode disponibilizar"
    );
    assert!(
        saidas[8].status.success(),
        "lote sem disponibilizar falhou: {}",
        String::from_utf8_lossy(&saidas[8].stderr)
    );
    assert!(saidas[9].status.success());

    let previa: Value = serde_json::from_slice(&saidas[3].stdout).unwrap();
    assert_eq!(previa["bloco"], BLOCO_DISPONIVEL);
    assert_eq!(previa["tipo_bloco"], "assinatura");
    assert_eq!(
        previa["alvo"]["documentos"],
        serde_json::json!([DOC_1, DOC_2])
    );
    assert_eq!(previa["disponibilizar"], true);
    assert_eq!(previa["disponibilizado_antes"], false);
    assert_eq!(previa["disponibilizado_depois"], false);
    assert_eq!(previa["presente_antes"], false);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    assert_eq!(previa["presente_depois"], false);

    let conf: Value = serde_json::from_slice(&saidas[4].stdout).unwrap();
    assert_eq!(conf["confirmado"], true);
    assert_eq!(conf["alterado"], true);
    assert_eq!(conf["presente_depois"], true);
    assert_eq!(conf["disponibilizado_depois"], true);

    let leitura1: Value = serde_json::from_slice(&saidas[5].stdout).unwrap();
    assert_eq!(leitura1["bloco"]["estado"], "Disponibilizado");
    let itens1: Vec<&str> = leitura1["bloco"]["itens"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["documento"].as_str())
        .collect();
    assert_eq!(itens1, [DOC_1, DOC_2]);

    let idem: Value = serde_json::from_slice(&saidas[6].stdout).unwrap();
    assert_eq!(idem["presente_antes"], true);
    assert_eq!(idem["disponibilizado_antes"], true);
    assert_eq!(idem["disponibilizado_depois"], true);
    assert_eq!(idem["alterado"], false);

    let leitura2: Value = serde_json::from_slice(&saidas[9].stdout).unwrap();
    assert_eq!(leitura2["bloco"]["estado"], "Gerado");
    let itens2: Vec<&str> = leitura2["bloco"]["itens"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["documento"].as_str())
        .collect();
    assert_eq!(itens2, [DOC_1, DOC_2]);

    // Apenas 3 POSTs de bloco_escolher ao todo: confirmação 4 (302), recusa 7 (400) e confirmação 8 (302).
    let posts: Vec<_> = trilha
        .iter()
        .filter(|p| p.starts_with("POST bloco_escolher:"))
        .collect();
    assert_eq!(
        posts,
        [
            "POST bloco_escolher: 302",
            "POST bloco_escolher: 400",
            "POST bloco_escolher: 302"
        ]
    );
}
