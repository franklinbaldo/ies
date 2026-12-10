//! #60 BDD-60-06: lote de documentos de processos distintos pelo binário real.
//! Hipótese sintética; não valida equivalência ao SEI de treinamento.
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::cancelamento_documento::{self, Aplicacao};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::num::NonZeroU32;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-60-06-cli";
pub(super) const DOC_A: &str = "0011519";
pub(super) const DOC_B: &str = "0011520";
pub(super) const DOC_PDF: &str = "050000001";
pub(super) const ID_PDF: &str = "8000000000001";
pub(super) const BYTES_PDF: &[u8] = b"%PDF-1.4\n%%EOF\n";
pub(super) const NUP_A: &str = "00001.000001/2026-01";
pub(super) const NUP_B: &str = "00001.000002/2026-02";

struct Pasta(PathBuf);
impl Pasta {
    fn nova() -> Self {
        static PASTAS_CRIADAS: AtomicUsize = AtomicUsize::new(0);
        let ordinal = PASTAS_CRIADAS.fetch_add(1, Ordering::Relaxed);
        let instante = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let caminho = std::env::temp_dir().join(format!(
            "aies-documento-interprocessos-{}-{}-{ordinal}",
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

fn aceitar_ate(escuta: &TcpListener, parar: &AtomicBool) -> Option<TcpStream> {
    escuta.set_nonblocking(true).unwrap();
    loop {
        match escuta.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return Some(tcp);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::Acquire) {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("accept: {e}"),
        }
    }
}

#[path = "documento_interprocessos_estado.rs"]
mod estado_simulado;
use estado_simulado::{EstadoExtra, estado};

fn acao_do_pedido(cab: &[u8]) -> String {
    let primeira = std::str::from_utf8(cab).unwrap().lines().next().unwrap();
    let metodo = primeira.split_whitespace().next().unwrap();
    let acao = primeira
        .split("acao=")
        .nth(1)
        .and_then(|s| s.split(&['&', ' '][..]).next())
        .unwrap_or("sem_acao");
    if acao == "documento_gerar_multiplo" {
        let etapa = if primeira.contains("acao_origem=documento_gerar_multiplo") {
            "geração"
        } else {
            "seleção"
        };
        return format!("{metodo} {acao} {etapa}");
    }
    format!("{metodo} {acao}")
}

/// TCP e TLS exclusivamente no loopback, sem mudanças no transporte de produção.
/// A saída do subprocesso encerra os dois ouvintes sem assumir número fixo
/// de leituras: um segundo DOC pode ou não reutilizar ação de pesquisa.
pub(super) fn executar(com_segundo: bool, args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(com_segundo, EstadoExtra::Nenhum, args)
}

pub(super) fn executar_incluir_multiplo(confirmar: bool, args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(false, EstadoExtra::InclusaoMultipla(confirmar), args)
}

pub(super) fn executar_email(confirmar: bool, args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(false, EstadoExtra::Email(confirmar), args)
}

pub(super) fn executar_movimento(confirmar: bool, args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::Movimento(confirmar), args)
}

pub(super) fn mover_com_indice(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_falha_de_releitura(true, EstadoExtra::Movimento(true), false, true, args)
}

pub(super) fn mover_com_arvore_da_origem_expirada(args: &[&str]) -> (Output, Vec<String>) {
    let args = [args, &["__arvore_origem_expirada"]].concat();
    executar_com_falha_de_releitura(true, EstadoExtra::Movimento(true), false, false, &args)
}

#[path = "documento_interprocessos_indice.rs"]
mod indice;

pub(super) fn executar_sem_src(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::SemSrc, args)
}

pub(super) fn executar_cancelado(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::Cancelado, args)
}

pub(super) fn executar_numero_repetido(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::NumeroRepetido, args)
}

/// Mesmo número SEI em processos distintos: o NUP explícito delimita
/// a identidade, sem recuperar o corpo pertencente ao outro processo.
pub(super) fn executar_numero_igual_em_outro_processo(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::NumeroIgualEmOutroProcesso, args)
}

/// Documento interno e PDF externo publicam o mesmo número SEI na árvore.
/// O conflito não foi capturado na `UnB`: é uma hipótese testável no SQLite.
pub(super) fn executar_pdf_numero_repetido(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::PdfNumeroDuplicado, args)
}

/// Primeiro `ies processo` observa a lista parcial. No mesmo SQLite,
/// `ies documento --processo` exige a identidade documental inequívoca.
pub(super) fn executar_pasta_pendente(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::PastaPendente, args)
}

/// A árvore oferece um href válido; a mesma identidade é revogada somente
/// no GET de conteúdo, antes de o anti-IES consultar o SQLite.
pub(super) fn executar_revogado_ao_visualizar(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::RevogadoAoVisualizar, args)
}

/// A identidade no título do GET diverge da árvore previamente lida.
pub(super) fn executar_titulo_trocado(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::TituloTrocadoAoVisualizar, args)
}

/// A árvore era legível, mas a sessão é revogada antes do GET documental.
pub(super) fn executar_sessao_revogada_ao_visualizar(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::SessaoRevogadaAoVisualizar, args)
}

/// A árvore já ofereceu o histórico, mas a sessão expira antes do GET da lista.
/// Esta corrida é sintética; não foi capturada na cassette `UnB`.
pub(super) fn executar_sessao_revogada_antes_da_lista(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::SessaoRevogadaAntesDaLista, args)
}

/// O processo existe e o documento continua legível, mas a unidade
/// ativa não está no conjunto de unidades em que o processo está aberto.
pub(super) fn executar_sem_lista_na_unidade(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::SemListaNaUnidade, args)
}

/// A árvore já ofereceu a ação; antes do GET de histórico, DOC é cancelado.
pub(super) fn executar_cancelado_antes_da_lista(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::CanceladoAntesDaLista, args)
}

/// A lista já ofereceu a versão 1, mas o acesso muda antes do GET do corpo.
pub(super) fn executar_versao_revogada_ao_visualizar(args: &[&str]) -> (Output, Vec<String>) {
    executar_com_estado(true, EstadoExtra::VersaoRevogadaAoVisualizar, args)
}

#[path = "documento_interprocessos_transicoes.rs"]
mod transicoes;
use transicoes::{aplicar_transicao, conferir_estado_apos_cli};

#[path = "documento_interprocessos_baixar.rs"]
mod baixar;
use baixar::executar_com_falha_de_releitura;
pub(super) use baixar::{
    executar_baixar_indice_frio, executar_baixar_indice_quente, executar_email_indice_frio,
    executar_email_indice_quente,
};

fn executar_com_estado(
    com_segundo: bool,
    modo: EstadoExtra,
    args: &[&str],
) -> (Output, Vec<String>) {
    executar_com_falha_de_releitura(com_segundo, modo, false, false, args)
}

fn executar_com_falha_de_releitura_com_aquecimento(
    com_segundo: bool,
    modo: EstadoExtra,
    falhar_destino: bool,
    com_indice: bool,
    args: &[&str],
) -> (Output, Vec<String>, Vec<String>) {
    let (saida, _, trilha, _, aquecimento) =
        executar_com_etapa_seguinte(com_segundo, modo, falhar_destino, com_indice, args, None);
    (saida, trilha, aquecimento)
}

fn executar_com_etapa_seguinte(
    com_segundo: bool,
    modo: EstadoExtra,
    falhar_destino: bool,
    com_indice: bool,
    args: &[&str],
    args_segunda: Option<&[&str]>,
) -> (
    Output,
    Option<Output>,
    Vec<String>,
    Vec<String>,
    Vec<String>,
) {
    let indice_frio = args.contains(&"__indice_frio");
    let indice_desligado = args.contains(&"__indice_desligado");
    let expirar_arvore_da_origem = args.contains(&"__arvore_origem_expirada");
    let pasta = Pasta::nova();
    // O índice operacional é privado e só funciona sob HOME 0700.
    if matches!(modo, EstadoExtra::PastaPendente) {
        fs::set_permissions(&pasta.0, fs::Permissions::from_mode(0o700)).unwrap();
    }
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
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let simulador = thread::spawn(move || {
        let (db, instalacao) = estado(com_segundo, modo);
        let mut transicao = false;
        while let Some(mut tcp) = aceitar_ate(&servidor, &parar_servidor) {
            if !transicao {
                transicao = aplicar_transicao(modo, &tcp, &db, &instalacao);
            }
            atender_http(&mut tcp, Some((&db, &instalacao, CENARIO))).unwrap();
        }
        conferir_estado_apos_cli(modo, transicao, &db, &instalacao);
    });
    let pedidos = Arc::new(Mutex::new(Vec::<String>::new()));
    let pedidos_proxy = Arc::clone(&pedidos);
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut fez_post_mutador = false;
        let mut releu_origem = false;
        let mut falhou_destino = false;
        let mut falhou_arvore_da_origem = false;
        while let Some(mut tcp) = aceitar_ate(&proxy, &parar_proxy) {
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).expect("TLS de teste");
            let mut destino = TcpStream::connect(endereco).unwrap();
            let cab = cabecalho(&mut canal);
            let acao = acao_do_pedido(&cab);
            let texto = std::str::from_utf8(&cab).unwrap();
            let alvo = texto.split_whitespace().nth(1).unwrap();
            let parametro = |valor: &str| {
                alvo.split_once('?')
                    .is_some_and(|(_, consulta)| consulta.split('&').any(|p| p == valor))
            };
            let releitura = fez_post_mutador && acao == "GET procedimento_visualizar";
            releu_origem |= releitura && parametro("id_procedimento=7");
            let recusar = falhar_destino && releitura && parametro("id_procedimento=8");
            let expirar_origem = expirar_arvore_da_origem
                && !falhou_arvore_da_origem
                && releitura
                && parametro("id_procedimento=7");
            fez_post_mutador |= matches!(
                acao.as_str(),
                "POST documento_mover" | "POST documento_gerar_multiplo geração"
            );
            pedidos_proxy.lock().unwrap().push(acao);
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
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            if expirar_origem {
                falhou_arvore_da_origem = true;
                canal
                    .write_all(b"HTTP/1.1 302 Found\r\nLocation: /sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=7&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=ASSINADO\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .unwrap();
            } else if recusar {
                // O servidor já gravou; só o cliente perde a observação
                // independente da árvore de destino.
                falhou_destino = true;
                canal
                    .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .unwrap();
            } else {
                canal.write_all(&resposta).unwrap();
            }
            canal.flush().unwrap();
        }
        if falhar_destino {
            assert!(releu_origem, "faltou releitura da origem depois da escrita");
            assert!(
                falhou_destino,
                "a falha da releitura do destino não foi exercitada"
            );
        }
        if expirar_arvore_da_origem {
            assert!(
                falhou_arvore_da_origem,
                "a expiração da árvore da origem não foi exercitada"
            );
        }
    });
    let comando = || {
        let mut cli = Command::new(env!("CARGO_BIN_EXE_ies"));
        cli.env("IES_URL_CONTROLE_FILE", &url)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        if com_indice || indice_frio {
            cli.env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
                .env_remove("IES_SEM_INDICE");
        } else if indice_desligado
            || matches!(
                modo,
                EstadoExtra::Movimento(_)
                    | EstadoExtra::MovimentoNoControle
                    | EstadoExtra::InclusaoMultipla(_)
            )
        {
            cli.env("IES_SEM_INDICE", "1");
        }
        cli
    };
    let aquecimento = if com_indice {
        if matches!(modo, EstadoExtra::Email(_) | EstadoExtra::BaixarPdf) {
            indice::aquecer_nup(comando, NUP_A);
        } else {
            indice::aquecer(comando);
        }
        let mut pedidos = pedidos.lock().unwrap();
        let aquecimento = pedidos.clone();
        pedidos.clear();
        aquecimento
    } else {
        Vec::new()
    };
    if matches!(modo, EstadoExtra::PastaPendente) {
        indice::conferir_consulta_informativa(comando());
    }
    let saida = comando()
        .args(args.iter().filter(|arg| {
            **arg != "__indice_frio"
                && **arg != "__indice_desligado"
                && **arg != "__arvore_origem_expirada"
        }))
        .output()
        .expect("binário ies");
    let trilha_primeira = {
        let mut pedidos = pedidos.lock().unwrap();
        let trilha = pedidos.clone();
        pedidos.clear();
        trilha
    };
    let saida_segunda = args_segunda.map(|args| {
        comando()
            .args(args)
            .output()
            .expect("binário ies da segunda etapa")
    });
    parar.store(true, Ordering::Release);
    tunel.join().expect("proxy TLS");
    let trilha_segunda = pedidos.lock().unwrap().clone();
    simulador.join().unwrap_or_else(|_| {
        panic!(
            "anti-IES SQLite: exit={:?} stderr={} trilha={trilha_primeira:?}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stderr)
        );
    });
    (
        saida,
        saida_segunda,
        trilha_primeira,
        trilha_segunda,
        aquecimento,
    )
}

#[path = "documento_interprocessos_mover_baixar.rs"]
mod mover_baixar;
pub(super) use mover_baixar::executar as mover_e_baixar;

#[path = "documento_interprocessos_json.rs"]
mod json_support;
pub(super) use json_support::json;

#[path = "documento_interprocessos_movimento.rs"]
mod movimento;
