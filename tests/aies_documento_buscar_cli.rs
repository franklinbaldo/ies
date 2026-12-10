//! BDD-61-03: CLI real -> TLS local -> anti-IES -> SQLite efêmero.
//! A observação "sem resultado" é explícita no banco e limitada ao termo/unidade.
#![cfg(unix)]
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::pesquisa_documento::{self, Criterios, LinhaPaginada, PaginaObservada};
use native_tls::{Identity, TlsAcceptor};
use rusqlite::Connection;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::num::NonZeroU32;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-61";
const TERMO_EXATO: &str = "0011519";
const TERMO: &str = "SEM-REGISTRO-XYZ";
const TERMO_PAGINADO: &str = "00050";

#[derive(Clone, Copy)]
enum EstadoDeBusca {
    SemResultado,
    DocumentoExato,
    Paginas,
    PaginasComProcessoDocumental,
    OfertaRecusada,
    CoorteContraditoria { negativo_primeiro: bool },
    PeriodoProcessual,
    PaginasProcessuais,
    CoorteProcessualContraditoria(bool),
    TotaisProcessuaisContraditorios,
    TextoProcessual(&'static str, &'static str, &'static str),
    TextoDocumental(&'static str, &'static str),
    NumeroDocumental(&'static str, &'static str, &'static str),
    NomeDocumental(&'static str, &'static str, &'static str),
    TipoDocumental(&'static str, &'static str, &'static str),
    ContatoProcessual(u32),
    ContatoDocumental(u32),
    Avancada(avancada::Caso),
    CatalogoAssunto(avancada::Caso),
    AvancadaDocumental,
    ExternoUnico,
    OrgaosProcessuais { alfa: bool, com_tipo: bool },
    OrgaosProcessuaisGoias(orgaos_processuais_goias::Caso),
    DocumentalGravada(documental_paginada::InstalacaoGravada),
}

struct Pasta(PathBuf);
impl Pasta {
    fn nova() -> Self {
        let instante = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let pasta = std::env::temp_dir().join(format!(
            "aies-buscar-{}-{}",
            std::process::id(),
            instante.as_nanos()
        ));
        fs::create_dir(&pasta).unwrap();
        Self(pasta)
    }
    fn nova_com_indice() -> Self {
        let pasta = Self::nova();
        fs::set_permissions(&pasta.0, fs::Permissions::from_mode(0o700)).unwrap();
        pasta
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
    let criado = Command::new("openssl")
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
    assert!(criado.success());
    let convertido = Command::new("openssl")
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
    assert!(convertido.success());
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
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return tcp;
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    inicio.elapsed() < Duration::from_secs(3),
                    "requisição ausente"
                );
                thread::sleep(Duration::from_millis(10));
            }
            Err(erro) => panic!("accept: {erro}"),
        }
    }
}

fn cabecalho(canal: &mut impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut byte = [0u8];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 16_384);
        canal.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
    }
    bytes
}

fn encaminhar(
    canal: &mut impl Read,
    destino: &mut impl Write,
    texto_documental: Option<(&str, &str, &str, &str, &str, u64)>,
    estado: EstadoDeBusca,
    indice: u32,
) {
    let cab = cabecalho(canal);
    let texto = std::str::from_utf8(&cab).unwrap();
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (nome, valor) = linha.split_once(':')?;
            nome.eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000);
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    if let Some((termo, q, numero, nome, tipo, deslocamento)) = texto_documental {
        assert!(texto.starts_with("POST "));
        texto_documental::verificar_wire(&corpo, termo, q, tipo, deslocamento);
        numero_documental::verificar_numero(&corpo, numero);
        nome_documental::verificar_nome(&corpo, nome);
    }
    match estado {
        EstadoDeBusca::Avancada(caso) | EstadoDeBusca::CatalogoAssunto(caso) => {
            avancada::verificar_wire(caso, usize::try_from(indice).unwrap(), texto, &corpo);
        }
        EstadoDeBusca::DocumentalGravada(origem) => {
            documental_paginada::verificar_wire(origem, indice, texto, &corpo);
        }
        EstadoDeBusca::OrgaosProcessuaisGoias(caso) => {
            orgaos_processuais_goias::verificar_wire(caso, indice, texto, &corpo);
        }
        EstadoDeBusca::OrgaosProcessuais { alfa, com_tipo } => {
            orgaos_processuais::verificar_wire(alfa, com_tipo, indice, texto, &corpo);
        }
        EstadoDeBusca::ExternoUnico if indice == 2 => {
            externo_unico::verificar_wire(texto, &corpo);
        }
        EstadoDeBusca::AvancadaDocumental if indice == 2 => {
            avancada_documental::verificar_wire(texto, &corpo);
        }
        _ => {}
    }
    destino.write_all(&cab).unwrap();
    destino.write_all(&corpo).unwrap();
    destino.flush().unwrap();
}

#[path = "aies_documento_buscar_cli/estado.rs"]
mod estado;
use estado::preparar_estado;

fn executar(pasta: &Pasta, args: &[&str]) -> Output {
    executar_com_estado(pasta, args, EstadoDeBusca::SemResultado)
}

fn executar_com_estado(pasta: &Pasta, args: &[&str], estado: EstadoDeBusca) -> Output {
    let pedidos_com_contato = match estado {
        EstadoDeBusca::ContatoProcessual(n) | EstadoDeBusca::ContatoDocumental(n) => Some(n),
        _ => None,
    };
    let requisicoes = if let Some(n) = pedidos_com_contato {
        n
    } else if matches!(
        estado,
        EstadoDeBusca::OrgaosProcessuais { .. } | EstadoDeBusca::OrgaosProcessuaisGoias(_)
    ) {
        if args.windows(2).any(|par| par == ["--pagina", "2"]) {
            4
        } else {
            3
        }
    } else if matches!(estado, EstadoDeBusca::Avancada(_)) {
        if args.windows(2).any(|par| par == ["--pagina", "2"]) {
            5
        } else {
            4
        }
    } else if matches!(
        estado,
        EstadoDeBusca::Paginas
            | EstadoDeBusca::PaginasComProcessoDocumental
            | EstadoDeBusca::PaginasProcessuais
            | EstadoDeBusca::TextoDocumental(..)
            | EstadoDeBusca::NumeroDocumental(..)
            | EstadoDeBusca::NomeDocumental(..)
            | EstadoDeBusca::TipoDocumental(..)
            | EstadoDeBusca::DocumentalGravada(_)
    ) && (args.contains(&"--pagina") || args.contains(&"--continuar"))
    {
        4
    } else {
        3
    };
    executar_requisicoes(pasta, args, estado, requisicoes, Abertura::SemIndice)
}

fn executar_com_requisicoes(
    pasta: &Pasta,
    args: &[&str],
    estado: EstadoDeBusca,
    requisicoes: u32,
) -> Output {
    executar_requisicoes(pasta, args, estado, requisicoes, Abertura::SemIndice)
}

#[derive(Clone, Copy)]
enum Abertura {
    SemIndice,
    DoControle,
    DoIndice,
    OfertaDocumental { indice: bool },
}

fn executar_requisicoes(
    pasta: &Pasta,
    args: &[&str],
    estado: EstadoDeBusca,
    requisicoes: u32,
    abertura: Abertura,
) -> Output {
    let primeira = u32::from(matches!(abertura, Abertura::DoIndice));
    let unidade = match abertura {
        Abertura::SemIndice => "",
        Abertura::DoControle | Abertura::DoIndice => "&infra_unidade_atual=110000001",
        Abertura::OfertaDocumental { .. } => {
            "&infra_sistema=100000100&infra_unidade_atual=110000001"
        }
    };
    let (cert, identity) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let indice = pasta.0.join("perfil-indice").join("ies.sqlite3");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{unidade}&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let servidor_thread = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        preparar_estado(&mut banco, &instalacao, estado);
        let servidas = requisicoes - u32::from(matches!(estado, EstadoDeBusca::OfertaRecusada));
        for indice in primeira..primeira + servidas {
            let mut tcp = aceitar(&servidor);
            if let EstadoDeBusca::TextoProcessual(descricao, observacao, id) = estado
                && indice == 2
            {
                texto_processual::responder(&mut tcp, descricao, observacao, id);
            } else {
                atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
            }
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identity).unwrap();
        for indice in primeira..primeira + requisicoes {
            let mut tcp = aceitar(&proxy);
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            if matches!(estado, EstadoDeBusca::OfertaRecusada) && indice == primeira {
                let cab = cabecalho(&mut canal);
                let cab = std::str::from_utf8(&cab).unwrap();
                assert!(cab.starts_with("POST "));
                let tamanho = cab
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                let mut corpo = vec![0; tamanho];
                canal.read_exact(&mut corpo).unwrap();
                let corpo = b"<html><body>oferta recusada</body></html>";
                write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", corpo.len()).unwrap();
                canal.write_all(corpo).unwrap();
                canal.flush().unwrap();
                continue;
            }
            let mut destino = TcpStream::connect(endereco).unwrap();
            let texto = match estado {
                EstadoDeBusca::TextoDocumental(termo, q) if indice >= 2 => {
                    Some((termo, q, "", "", "ambos", if indice == 2 { 0 } else { 2 }))
                }
                EstadoDeBusca::NumeroDocumental(termo, q, numero) if indice >= 2 => Some((
                    termo,
                    q,
                    numero,
                    "",
                    "ambos",
                    if indice == 2 { 0 } else { 2 },
                )),
                EstadoDeBusca::NomeDocumental(termo, q, nome) if indice >= 2 => {
                    Some((termo, q, "", nome, "ambos", if indice == 2 { 0 } else { 2 }))
                }
                EstadoDeBusca::TipoDocumental(termo, q, tipo) if indice >= 2 => {
                    Some((termo, q, "", "", tipo, if indice == 2 { 0 } else { 2 }))
                }
                _ => None,
            };
            encaminhar(&mut canal, &mut destino, texto, estado, indice);
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .current_dir(&pasta.0)
        .args(args)
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_INDICE_FILE", &indice)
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
        .env_remove("IES_SEM_INDICE");
    if matches!(abertura, Abertura::OfertaDocumental { indice: false }) {
        comando.env("IES_SEM_INDICE", "1");
    }
    let saida = comando.output().unwrap();
    tunel.join().unwrap();
    servidor_thread.join().unwrap();
    saida
}

#[test]
fn bdd_61_03_cli_sem_resultado_observado_na_unidade() {
    let pasta = Pasta::nova();
    let saida = executar(&pasta, &["--json", "documento", "buscar", TERMO]);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "sem_resultado");
    assert_eq!(json["termo"], TERMO);
    assert_eq!(json["unidade"], "TESTE");
    assert_eq!(json["origem"], "web");
    assert_eq!(json["requisicoes"], 3);
    assert_eq!(json["total_declarado"], 0);
    assert!(json.get("faixa_observada").is_none());
    assert_eq!(json["documentos"].as_array().unwrap().len(), 0);
}

#[test]
fn bdd_61_03_cli_humana_nao_confunde_sem_resultado_com_inexistencia() {
    let pasta = Pasta::nova();
    let saida = executar(&pasta, &["documento", "buscar", TERMO]);
    assert_eq!(saida.status.code(), Some(0));
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains("nenhum resultado para esta conta e unidade"));
    assert!(texto.contains("não prova inexistência"));
    assert!(texto.contains("3 requisições"));
}

#[test]
fn bdd_61_03_cli_recusa_termo_invalido_antes_de_ler_sessao() {
    // O BDD prescreve saída 2 tanto para vazio quanto para controle.
    // Sem servidor/proxy de teste: qualquer tentativa de rede/configuração
    // no caminho de validação deixa de produzir a recusa contratada.
    let pasta = Pasta::nova();
    for (termo, _causa) in [
        ("   ", "vazio"),
        ("123\n", "controle"),
        ("123\t", "controle"),
    ] {
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .current_dir(&pasta.0)
            .args(["--json", "documento", "buscar", termo])
            .env("HOME", &pasta.0)
            .env("https_proxy", "http://127.0.0.1:1")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_URL_CONTROLE_FILE")
            .env_remove("IES_COOKIE_FILE")
            .env_remove("IES_ORIGEM_FILE")
            .output()
            .unwrap();
        assert_eq!(
            saida.status.code(),
            Some(2),
            "termo={termo:?}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(saida.stdout, b"", "uso inválido é recusado pelo clap");
    }
}

#[test]
fn bdd_61_01_cli_documento_unico_por_numero_exato_sem_seguir_302() {
    let pasta = Pasta::nova();
    let saida = executar_com_estado(
        &pasta,
        &["--json", "documento", "buscar", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "documento_unico");
    assert_eq!(json["termo"], TERMO_EXATO);
    assert_eq!(json["unidade"], "TESTE");
    assert_eq!(json["origem"], "web");
    assert_eq!(json["requisicoes"], 3);
    assert_eq!(json["documento"]["id"], "42");
    assert_eq!(json["processo"]["id"], "7");
    // O redirecionamento só fornece IDs internos; não inventar NUP ou SEI.
    assert!(json["documento"].get("numero_sei").is_none());
    assert!(json["processo"].get("numero").is_none());
}

#[path = "aies_documento_buscar_cli/paginacao.rs"]
mod paginacao;

#[path = "aies_documento_buscar_cli/processos.rs"]
mod processos;

#[path = "aies_documento_buscar_cli/criterios.rs"]
mod criterios;

#[path = "aies_documento_buscar_cli/texto_processual.rs"]
mod texto_processual;

#[path = "aies_documento_buscar_cli/texto_documental.rs"]
mod texto_documental;

#[path = "aies_documento_buscar_cli/numero_documental.rs"]
mod numero_documental;

#[path = "aies_documento_buscar_cli/nome_documental.rs"]
mod nome_documental;

#[path = "aies_documento_buscar_cli/contato_processual.rs"]
mod contato_processual;

#[path = "aies_documento_buscar_cli/contato_documental.rs"]
mod contato_documental;

#[path = "aies_documento_buscar_cli/tipo_documental.rs"]
mod tipo_documental;

#[path = "aies_documento_buscar_cli/avancada.rs"]
mod avancada;

#[path = "aies_documento_buscar_cli/avancada_documental.rs"]
mod avancada_documental;

#[path = "aies_documento_buscar_cli/documental_paginada.rs"]
mod documental_paginada;

#[path = "aies_documento_buscar_cli/orgaos_processuais.rs"]
mod orgaos_processuais;

#[path = "aies_documento_buscar_cli/orgaos_processuais_goias.rs"]
mod orgaos_processuais_goias;

#[path = "aies_documento_buscar_cli/documental_paginada/externo_unico.rs"]
mod externo_unico;

#[path = "aies_documento_buscar_cli/abrir_resultado.rs"]
mod abrir_resultado;
