//! BDD-256-01: CLI real, HTTPS local, anti-IES, mesmo SQLite efemero.
//! Numeros e estados sao hipoteses sinteticas, nao dados da cassette `UnB`.
#![cfg(unix)]

use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::bloco_detalhe::{self, Detalhe, Item};
use iesei::blocos::{self, Linha as LinhaBloco, Pagina, Tipo};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use serde_json::Value;
#[path = "support/falha.rs"]
mod falha_cli;
use falha_cli::falha;
use fluxo::{Cenario, executar_fluxo};

#[path = "aies_bloco_cli/detalhe_paginacao.rs"]
mod detalhe_paginacao;

#[path = "aies_bloco_cli/grupo_criar.rs"]
mod grupo_criar;

#[path = "aies_bloco_cli/paginacao.rs"]
mod paginacao;

#[path = "aies_bloco_cli/retirar.rs"]
mod retirar;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-256-01-blocos";

struct Pasta(PathBuf);
impl Pasta {
    fn nova() -> Self {
        static PASTAS_CRIADAS: AtomicUsize = AtomicUsize::new(0);
        let ordinal = PASTAS_CRIADAS.fetch_add(1, Ordering::Relaxed);
        let agora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let pasta = std::env::temp_dir().join(format!(
            "aies-blocos-{}-{}-{ordinal}",
            std::process::id(),
            agora.as_nanos()
        ));
        fs::create_dir(&pasta).unwrap();
        fs::set_permissions(&pasta, fs::Permissions::from_mode(0o700)).unwrap();
        Self(pasta)
    }
    fn privado(&self, nome: &str, texto: &str) -> PathBuf {
        let arquivo = self.0.join(nome);
        fs::write(&arquivo, texto).unwrap();
        fs::set_permissions(&arquivo, fs::Permissions::from_mode(0o600)).unwrap();
        arquivo
    }
}
impl Drop for Pasta {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn certificado(pasta: &Path) -> (PathBuf, Identity) {
    let cert = pasta.join("cert.pem");
    let key = pasta.join("key.pem");
    let p12 = pasta.join("identidade.p12");
    let status = Command::new("openssl")
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-sha256",
            "-days",
            "1",
            "-subj",
            "/CN=sei.test",
            "-addext",
            "subjectAltName=DNS:sei.test",
            "-keyout",
        ])
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "certificado local");
    let status = Command::new("openssl")
        .args(["pkcs12", "-export", "-passout", "pass:teste", "-inkey"])
        .arg(&key)
        .arg("-in")
        .arg(&cert)
        .arg("-out")
        .arg(&p12)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "identidade TLS local");
    (
        cert,
        Identity::from_pkcs12(&fs::read(p12).unwrap(), "teste").unwrap(),
    )
}
fn aceitar(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).unwrap();
    let inicio = Instant::now();
    loop {
        match listener.accept() {
            Ok((tcp, endereco)) => {
                assert!(endereco.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return tcp;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    inicio.elapsed() < Duration::from_secs(10),
                    "GET esperado ausente"
                );
                thread::sleep(Duration::from_millis(20));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}
fn cabecalho(fluxo: &mut impl Read) -> Vec<u8> {
    let mut buf = Vec::new();
    let mut byte = [0];
    while !buf.ends_with(b"\r\n\r\n") {
        assert!(buf.len() < 8192);
        fluxo.read_exact(&mut byte).unwrap();
        buf.push(byte[0]);
    }
    buf
}

fn registrar_blocos(
    banco: &mut Connection,
    instalacao: &Instalacao,
    interno: bool,
    detalhe: bool,
    completa: bool,
) {
    blocos::guardar(
        banco,
        instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: if completa { 2 } else { 4 },
            faixa: Some((1, 2)),
            linhas: vec![
                LinhaBloco {
                    numero: "2195".into(),
                    estado: "Gerado".into(),
                    descricao: "Despachos de teste".into(),
                },
                LinhaBloco {
                    numero: "2196".into(),
                    estado: "Disponibilizado".into(),
                    descricao: "Assinaturas pendentes".into(),
                },
            ],
        },
    )
    .unwrap();
    if interno {
        blocos::guardar_na_pagina(
            banco,
            instalacao,
            CENARIO,
            1,
            &Pagina {
                tipo: Tipo::Interno,
                total: 4,
                faixa: Some((1, 2)),
                linhas: vec![
                    LinhaBloco {
                        numero: "3001".into(),
                        estado: "Gerado".into(),
                        descricao: "Primeiro interno".into(),
                    },
                    LinhaBloco {
                        numero: "3002".into(),
                        estado: "Gerado".into(),
                        descricao: "Segundo interno".into(),
                    },
                ],
            },
        )
        .unwrap();
        blocos::guardar_na_pagina(
            banco,
            instalacao,
            CENARIO,
            2,
            &Pagina {
                tipo: Tipo::Interno,
                total: 4,
                faixa: Some((3, 4)),
                linhas: vec![
                    LinhaBloco {
                        numero: "3003".into(),
                        estado: "Disponibilizado".into(),
                        descricao: "Terceiro interno".into(),
                    },
                    LinhaBloco {
                        numero: "3004".into(),
                        estado: "Gerado".into(),
                        descricao: "Quarto interno".into(),
                    },
                ],
            },
        )
        .unwrap();
    }
    if detalhe {
        registrar_detalhe(banco, instalacao);
    }
}

fn registrar_detalhe(banco: &mut Connection, instalacao: &Instalacao) {
    bloco_detalhe::guardar(
        banco,
        instalacao,
        CENARIO,
        &Detalhe {
            numero: "2195".into(),
            tipo: Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            itens: vec![
                Item {
                    processo: "0000.01/2026-01".into(),
                    documento: Some("100001".into()),
                    tipo: Some("Despacho".into()),
                    anotacoes: "Revisão inicial".into(),
                },
                Item {
                    processo: "0000.02/2026-02".into(),
                    documento: Some("100002".into()),
                    tipo: Some("Ofício".into()),
                    anotacoes: String::new(),
                },
            ],
        },
    )
    .unwrap();
}

fn iniciar_tunel(
    proxy: TcpListener,
    identidade: Identity,
    endereco: std::net::SocketAddr,
    esperados: usize,
) -> thread::JoinHandle<Vec<String>> {
    iniciar_tunel_com_falha_post(proxy, identidade, endereco, esperados, None)
}

fn iniciar_tunel_com_falha_post(
    proxy: TcpListener,
    identidade: Identity,
    endereco: std::net::SocketAddr,
    esperados: usize,
    status_post: Option<u16>,
) -> thread::JoinHandle<Vec<String>> {
    thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut alvos = Vec::new();
        for _ in 0..esperados {
            let mut tcp = aceitar(&proxy);
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("handshake TLS de teste");
            let mut pedido = cabecalho(&mut canal);
            let cabecalhos = String::from_utf8_lossy(&pedido);
            assert!(
                cabecalhos.starts_with("GET /sei/controlador.php?")
                    || cabecalhos.starts_with("POST /sei/controlador.php?")
                    || cabecalhos.starts_with("POST /sei/controlador_ajax.php?")
            );
            alvos.push(cabecalhos.lines().next().unwrap().to_owned());
            if alvos.last().is_some_and(|linha| linha.starts_with("POST ")) {
                let tamanho = cabecalhos
                    .lines()
                    .find_map(|linha| {
                        linha.split_once(':').and_then(|(nome, v)| {
                            nome.eq_ignore_ascii_case("content-length")
                                .then(|| v.trim().parse::<usize>().ok())
                                .flatten()
                        })
                    })
                    .expect("Content-Length do POST");
                assert!(tamanho < 16_384);
                let mut corpo = vec![0u8; tamanho];
                canal.read_exact(&mut corpo).unwrap();
                pedido.extend_from_slice(&corpo);
            }
            let mut destino = TcpStream::connect(endereco).unwrap();
            destino.write_all(&pedido).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            if pedido.starts_with(b"POST ")
                && let Some(status) = status_post
            {
                let motivo = match status {
                    403 => "Forbidden",
                    503 => "Service Unavailable",
                    _ => panic!("status sintético não suportado"),
                };
                canal
                    .write_all(format!("HTTP/1.1 {status} {motivo}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes())
                    .unwrap();
            } else {
                canal.write_all(&resposta).unwrap();
            }
            canal.flush().unwrap();
        }
        alvos
    })
}

fn argumentos(interno: bool, numero: Option<&str>, previa: bool) -> Vec<&str> {
    if previa {
        vec![
            "--json",
            "bloco",
            "criar",
            "--descricao",
            "Despachos de teste",
        ]
    } else if let Some(numero) = numero {
        vec!["--json", "bloco", numero]
    } else if interno {
        vec![
            "--json", "bloco", "listar", "--tipo", "interno", "--pagina", "2",
        ]
    } else {
        vec!["--json", "bloco", "listar", "--tipo", "assinatura"]
    }
}

fn json(saida: &Output) -> Value {
    serde_json::from_slice(&saida.stdout).unwrap_or_else(|e| {
        panic!(
            "JSON invalido {e}, exit {:?}, stderr: {}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        )
    })
}

// Expectativas sobre o contrato da CLI, nao geradas a partir do HTML do servidor.
#[test]
fn bdd_256_01_cli_real_lista_somente_pagina_observada_no_sqlite() {
    let (saida, pedidos) = executar_fluxo(Cenario::Lista);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(pedidos.len(), 2);
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["origem"], "web");
    assert_eq!(valor["requisicoes"], 2);
    assert_eq!(valor["lista"]["tipo"], "assinatura");
    assert_eq!(valor["lista"]["total_declarado"], 4);
    assert_eq!(valor["lista"]["faixa_observada"]["inicio"], 1);
    assert_eq!(valor["lista"]["faixa_observada"]["fim"], 2);
    let itens = valor["lista"]["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0]["numero"], "2195");
    assert_eq!(itens[0]["estado"], "Gerado");
    assert_eq!(itens[0]["descricao"], "Despachos de teste");
    assert!(itens[0].get("quantidade_itens").is_none());
    assert_eq!(itens[1]["numero"], "2196");
    assert_eq!(itens[1]["estado"], "Disponibilizado");
    assert_eq!(itens[1]["descricao"], "Assinaturas pendentes");
    assert!(itens[1].get("quantidade_itens").is_none());
    assert!(!valor.to_string().contains("infra_hash"));
    assert!(!valor.to_string().contains("PHPSESSID"));
}

/// Corpus sintético completo e isolado para a futura criação.
#[test]
fn cli_real_lista_corpus_completo_para_criacao() {
    let (saida, pedidos) = executar_fluxo(Cenario::ListaCompleta);
    assert!(saida.status.success());
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    let valor = json(&saida);
    let lista = &valor["lista"];
    assert_eq!(lista["total_declarado"], 2);
    assert_eq!(lista["faixa_observada"]["inicio"], 1);
    assert_eq!(lista["faixa_observada"]["fim"], 2);
    let itens = lista["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0]["numero"], "2195");
    assert_eq!(itens[1]["numero"], "2196");
}

/// BDD-256-02: o POST devolve exclusivamente a segunda pagina observada.
/// A expectativa nao e derivada do HTML gerado pelo anti-IES.
#[test]
fn bdd_256_02_cli_real_pagina_2_interna_sqlite() {
    let (saida, pedidos) = executar_fluxo(Cenario::Interno);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(pedidos.len(), 3);
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["requisicoes"], 3);
    assert_eq!(valor["lista"]["tipo"], "interno");
    assert_eq!(valor["lista"]["total_declarado"], 4);
    assert_eq!(valor["lista"]["faixa_observada"]["inicio"], 3);
    assert_eq!(valor["lista"]["faixa_observada"]["fim"], 4);
    let itens = valor["lista"]["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0]["numero"], "3003");
    assert_eq!(itens[1]["numero"], "3004");
    assert_eq!(itens[0]["estado"], "Disponibilizado");
    assert!(itens.iter().all(|x| x.get("quantidade_itens").is_none()));
    assert!(!valor.to_string().contains("3001"));
    assert!(!valor.to_string().contains("3002"));
    assert!(!valor.to_string().contains("infra_hash"));
}

/// BDD-256-03: detalhe do bloco publicado na pagina observada pela CLI real.
/// Expectativas definidas independentemente do HTML gerado pelo simulador.
#[test]
fn bdd_256_03_cli_real_detalhe_assinatura_com_estado_e_itens() {
    let (saida, pedidos) = executar_fluxo(Cenario::Detalhe);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(pedidos.len(), 3);
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["requisicoes"], 3);
    assert_eq!(valor["bloco"]["numero"], "2195");
    assert_eq!(valor["bloco"]["tipo"], "assinatura");
    assert_eq!(valor["bloco"]["estado"], "Gerado");
    assert_eq!(valor["bloco"]["total_declarado"], 2);
    assert_eq!(valor["bloco"]["faixa_observada"]["inicio"], 1);
    assert_eq!(valor["bloco"]["faixa_observada"]["fim"], 2);
    let itens = valor["bloco"]["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0]["processo"], "0000.01/2026-01");
    assert_eq!(itens[0]["documento"], "100001");
    assert_eq!(itens[0]["tipo"], "Despacho");
    assert_eq!(itens[0]["anotacoes"], "Revisão inicial");
    assert_eq!(itens[1]["processo"], "0000.02/2026-02");
    assert_eq!(itens[1]["documento"], "100002");
    assert_eq!(itens[1]["anotacoes"], "");
    assert!(!valor.to_string().contains("infra_hash"));
    assert!(!valor.to_string().contains("PHPSESSID"));
}

/// O numero nao visto nesta pagina nao pode virar inexistencia global.
#[test]
fn bdd_256_03_bloco_ausente_da_pagina_recusa_sem_terceiro_get() {
    let (saida, pedidos) = executar_fluxo(Cenario::Ausente);
    falha(&saida, "Bloco");
    assert_eq!(pedidos.len(), 2);
    assert!(!String::from_utf8_lossy(&saida.stderr).contains("infra_hash"));
}

#[path = "aies_bloco_cli/criar.rs"]
mod criar;

#[path = "aies_bloco_cli/fluxo.rs"]
mod fluxo;

#[path = "aies_bloco_cli/devolver.rs"]
mod devolver;

#[path = "aies_bloco_cli/cadeia.rs"]
mod cadeia;

#[path = "aies_bloco_cli/anotar.rs"]
mod anotar;

#[path = "aies_bloco_cli/processo_acoes.rs"]
mod processo_acoes;

#[path = "aies_bloco_cli/grupo.rs"]
mod grupo;
