//! #88: BDD-88-01/02 contra o anti-IES no binário real, via TLS local.
//! Hipótese sintética; não valida equivalência ao SEI de treinamento.
#![cfg(unix)]
use anti_ies::atender_http;
use iesei::acesso_sessao;
use iesei::acesso_versao;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::editor_documento::{Oferta, registrar_oferta};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use serde_json::Value;
#[path = "support/falha.rs"]
mod falha_cli;
#[path = "support/falha_por.rs"]
mod falha_por_cli;
use falha_cli::falha;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::num::NonZeroU32;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-88-cli";
const DOC: &str = "0011519";
const NUP_DO_DOCUMENTO: &str = "00001.000001/2026-01";

#[path = "aies_documento_cli/testes_base_conhecimento.rs"]
mod testes_base_conhecimento;
const INDISPONIVEL: &[u8] =
    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const LINK_EXPIRADO: &[u8] = b"HTTP/1.1 410 Gone\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

struct Pasta(PathBuf);
impl Pasta {
    fn nova() -> Self {
        let instante = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let caminho = std::env::temp_dir().join(format!(
            "aies-documento-{}-{}",
            std::process::id(),
            instante.as_nanos()
        ));
        fs::create_dir(&caminho).unwrap();
        Self(caminho)
    }
    fn privado(&self, nome: &str, texto: &str) -> PathBuf {
        let caminho = self.0.join(nome);
        fs::write(&caminho, texto).unwrap();
        fs::set_permissions(&caminho, fs::Permissions::from_mode(0o600)).unwrap();
        caminho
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
    let estado = Command::new("openssl")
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
    assert!(estado.success(), "certificado efêmero não criado");
    let estado = Command::new("openssl")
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
    assert!(estado.success(), "identidade TLS efêmera não criada");
    (
        cert,
        Identity::from_pkcs12(&fs::read(p12).unwrap(), "teste").unwrap(),
    )
}

fn aceitar(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).unwrap();
    let desde = Instant::now();
    loop {
        match listener.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return tcp;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    desde.elapsed() < Duration::from_secs(10),
                    "pedido não chegou"
                );
                thread::sleep(Duration::from_millis(25));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}

fn aceitar_ate_inatividade(listener: &TcpListener) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let desde = Instant::now();
    loop {
        match listener.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return Some(tcp);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if desde.elapsed() >= Duration::from_millis(750) {
                    return None;
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}

fn cabecalho(canal: &mut impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut b = [0u8; 1];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 16_384, "cabeçalho HTTP excessivo");
        canal.read_exact(&mut b).unwrap();
        bytes.push(b[0]);
    }
    bytes
}

fn encaminhar(
    canal: &mut impl Read,
    destino: &mut impl Write,
    eventos: Option<&std::sync::Arc<std::sync::Mutex<Vec<String>>>>,
) {
    let cab = cabecalho(canal);
    let texto = std::str::from_utf8(&cab).unwrap();
    if let Some(eventos) = eventos {
        let linha = texto.lines().next().unwrap_or_default();
        let mut partes = linha.split_whitespace();
        let metodo = partes.next().unwrap_or_default();
        let caminho = partes.next().unwrap_or_default();
        let acao = caminho
            .split_once("acao=")
            .map(|(_, restante)| restante.split('&').next().unwrap_or_default())
            .unwrap_or("sem_acao");
        eventos.lock().unwrap().push(format!("{metodo} {acao}"));
    }
    let tamanho = texto
        .lines()
        .find_map(|l| {
            let (nome, valor) = l.split_once(':')?;
            nome.eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000);
    destino.write_all(&cab).unwrap();
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    destino.write_all(&corpo).unwrap();
    destino.flush().unwrap();
}

fn estado(
    caminho: &Path,
    com_documento: bool,
    assinaturas: u32,
    versao_restrita: bool,
) -> (Connection, Instalacao) {
    let novo = !caminho.exists();
    let mut banco = Connection::open(caminho).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    if !novo {
        return (banco, instalacao);
    }
    fs::set_permissions(caminho, fs::Permissions::from_mode(0o600)).unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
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
    if com_documento {
        documento_versoes::guardar(
            &mut banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: "42".into(),
                id_procedimento: "7".into(),
                numero_processo: NUP_DO_DOCUMENTO.into(),
                numero: DOC.into(),
                tipo: "Despacho".into(),
                revisoes: vec![
                    Revisao {
                        versao: NonZeroU32::new(1).unwrap(),
                        usuario: "Ana".into(),
                        unidade: "TESTE".into(),
                        modificacao: "01/11/2026".into(),
                        html_corpo: "<p>Primeira redação</p>".into(),
                    },
                    Revisao {
                        versao: NonZeroU32::new(3).unwrap(),
                        usuario: "Bia".into(),
                        unidade: "TESTE".into(),
                        modificacao: "03/11/2026".into(),
                        html_corpo: "<p>Terceira redação</p>".into(),
                    },
                ],
            },
        )
        .unwrap();
        registrar_oferta(
            &banco,
            &instalacao,
            CENARIO,
            "42",
            Oferta {
                editavel: true,
                assinaturas,
            },
        )
        .unwrap();
    }
    if versao_restrita {
        acesso_versao::restringir(
            &banco,
            &instalacao,
            CENARIO,
            "42",
            NonZeroU32::new(1).unwrap(),
        )
        .unwrap();
    }
    (banco, instalacao)
}

fn registrar_processo_do_documento(banco: &Connection, instalacao: &Instalacao) {
    use iesei::documentos_simulados::{Processo, registrar_processo};
    registrar_processo(
        banco,
        instalacao,
        CENARIO,
        &Processo {
            id: "7".into(),
            nup: NUP_DO_DOCUMENTO.into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
}

fn executar(pasta: &Pasta, args: &[&str], requisicoes: usize) -> Output {
    executar_com_estado(pasta, args, requisicoes, true)
}

fn executar_com_estado(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    com_documento: bool,
) -> Output {
    executar_com_assinaturas(pasta, args, requisicoes, com_documento, 0)
}

fn executar_com_assinaturas(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    com_documento: bool,
    assinaturas: u32,
) -> Output {
    executar_com_sessao_e_assinaturas(
        pasta,
        args,
        requisicoes,
        com_documento,
        false,
        false,
        assinaturas,
        None,
    )
}

fn executar_com_restricao(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    com_documento: bool,
    versao_restrita: bool,
) -> Output {
    executar_com_sessao_e_assinaturas(
        pasta,
        args,
        requisicoes,
        com_documento,
        versao_restrita,
        false,
        0,
        None,
    )
}

fn executar_com_sessao(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    com_documento: bool,
    versao_restrita: bool,
    sessao_bloqueada: bool,
) -> Output {
    executar_com_sessao_e_assinaturas(
        pasta,
        args,
        requisicoes,
        com_documento,
        versao_restrita,
        sessao_bloqueada,
        0,
        None,
    )
}

/// O anti-IES atende o pedido `indisponivel` (base zero), mas o proxy
/// entrega 503 no lugar da resposta: hipótese sintética, não observada.
fn executar_com_indisponivel(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    indisponivel: usize,
) -> Output {
    executar_com_sessao_e_assinaturas(
        pasta,
        args,
        requisicoes,
        true,
        false,
        false,
        0,
        Some(indisponivel),
    )
}

/// `indisponivel_em`: o pedido (base zero) cuja resposta o proxy troca por 503.
#[allow(clippy::too_many_arguments)]
fn executar_com_sessao_e_assinaturas(
    pasta: &Pasta,
    args: &[&str],
    requisicoes: usize,
    com_documento: bool,
    versao_restrita: bool,
    sessao_bloqueada: bool,
    assinaturas: u32,
    indisponivel_em: Option<usize>,
) -> Output {
    let indexado = args.contains(&"__indice");
    let sem_indice = args.contains(&"__sem_indice");
    let coletar_eventos = args.contains(&"__eventos");
    let medir = args.contains(&"__medir");
    let link_expirado = args.contains(&"__expirada_410");
    let argumentos: Vec<_> = args
        .iter()
        .copied()
        .filter(|arg| !arg.starts_with("__"))
        .collect();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let banco = pasta.0.join("anti-ies.sqlite3");
    let eventos = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let eventos_tunel = std::sync::Arc::clone(&eventos);
    let simulador = thread::spawn(move || {
        let (db, instalacao) = estado(&banco, com_documento, assinaturas, versao_restrita);
        if sessao_bloqueada {
            acesso_sessao::bloquear(&db, &instalacao, CENARIO).unwrap();
        }
        for _ in 0..if medir { 16 } else { requisicoes } {
            let tcp = if medir {
                let Some(tcp) = aceitar_ate_inatividade(&servidor) else {
                    break;
                };
                tcp
            } else {
                aceitar(&servidor)
            };
            let mut tcp = tcp;
            atender_http(&mut tcp, Some((&db, &instalacao, CENARIO))).unwrap();
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for pedido in 0..if medir { 16 } else { requisicoes } {
            let tcp = if medir {
                let Some(tcp) = aceitar_ate_inatividade(&proxy) else {
                    break;
                };
                tcp
            } else {
                aceitar(&proxy)
            };
            let mut tcp = tcp;
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("TLS de teste");
            let mut destino = TcpStream::connect(endereco).unwrap();
            encaminhar(
                &mut canal,
                &mut destino,
                coletar_eventos.then_some(&eventos_tunel),
            );
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            if indisponivel_em == Some(pedido) {
                resposta = if link_expirado {
                    LINK_EXPIRADO.to_vec()
                } else {
                    INDISPONIVEL.to_vec()
                };
            }
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .current_dir(&pasta.0)
        .args(&argumentos)
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_INDICE_FILE")
        .env_remove("IES_SEM_INDICE");
    if indexado {
        comando.env(
            "IES_INDICE_FILE",
            pasta.0.join("indice").join("ies.sqlite3"),
        );
    } else if sem_indice {
        comando.env("IES_SEM_INDICE", "1");
    }
    let saida = comando.output().expect("binário ies");
    tunel.join().expect("proxy sem requisições restantes");
    simulador
        .join()
        .expect("anti-IES sem requisições restantes");
    if coletar_eventos {
        pasta.privado("eventos", &eventos.lock().unwrap().join("\n"));
    }
    saida
}
fn json(saida: &Output) -> Value {
    serde_json::from_slice(&saida.stdout).unwrap_or_else(|erro| {
        panic!(
            "JSON inválido: {erro}; exit={:?}; stderr={}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        )
    })
}

#[test]
fn bdd_88_01_02_cli_binario_versao_historica_e_foto_idempotente() {
    let pasta = Pasta::nova();
    let destino = pasta.0.join("saida");
    fs::create_dir(&destino).unwrap();
    let dir = destino.to_str().unwrap();
    let args = [
        "--json",
        "documento",
        DOC,
        "--versao",
        "1",
        "--saida",
        dir,
        "--sem-cache",
    ];
    // Pesquisa, tela, árvore, histórico e versão: seis pedidos.
    let primeira = executar(&pasta, &args, 6);
    assert_eq!(
        primeira.status.code(),
        Some(0),
        "CLI falhou: {}",
        String::from_utf8_lossy(&primeira.stderr)
    );
    let v = json(&primeira);
    assert_eq!(v["documentos"][0]["numero"], DOC);
    assert_eq!(v["documentos"][0]["versao"], 1);
    assert_eq!(v["documentos"][0]["versao_atual"], 3);
    assert_eq!(v["documentos"][0]["arquivo"]["nome"], "0011519.v1.html");
    assert_eq!(v["documentos"][0]["arquivo"]["gravado"], true);
    assert_eq!(v["requisicoes"], 6);
    let foto = destino.join("0011519.v1.html");
    let original = fs::read_to_string(&foto).unwrap();
    assert!(original.contains("Primeira redação"));
    assert!(!original.contains("Terceira redação"));

    let segunda = executar(&pasta, &args, 6);
    assert_eq!(
        segunda.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&segunda.stderr)
    );
    assert_eq!(json(&segunda)["documentos"][0]["arquivo"]["gravado"], false);
    assert_eq!(fs::read_to_string(&foto).unwrap(), original);

    // A foto editada falha na checagem local, sem abrir conexão.
    fs::write(&foto, "<html><body>Edição local</body></html>").unwrap();
    let terceira = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env_remove("IES_CONFIG_FILE")
        .output()
        .unwrap();
    assert_eq!(terceira.status.code(), Some(1));
    assert_eq!(
        fs::read_to_string(&foto).unwrap(),
        "<html><body>Edição local</body></html>"
    );
}

#[path = "aies_documento_cli/testes_editor.rs"]
mod testes_editor;

#[path = "aies_documento_cli/negativos.rs"]
mod negativos;

#[path = "aies_documento_cli/positivos.rs"]
mod positivos;

#[path = "aies_documento_cli/reuso_listar_versoes.rs"]
mod reuso_listar_versoes;

#[path = "aies_documento_cli/testes_cancelamento.rs"]
mod testes_cancelamento;

#[path = "aies_documento_cli/testes_ciencia.rs"]
mod testes_ciencia;

#[path = "aies_documento_cli/testes_ciencia_reuso.rs"]
mod testes_ciencia_reuso;

#[path = "aies_documento_cli/testes_ciencia_processo.rs"]
mod testes_ciencia_processo;

#[path = "aies_documento_cli/testes_bloco_incluir.rs"]
mod testes_bloco_incluir;

#[path = "aies_documento_cli/testes_bloco_incluir_processo.rs"]
mod testes_bloco_incluir_processo;

#[path = "aies_documento_cli/testes_publicacao.rs"]
mod testes_publicacao;
