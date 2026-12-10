use anti_ies::atender_http;
use iesei::assinaturas_externas::{self, Escopo, Oferta, Usuario};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Command, Output};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[path = "../aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-assinaturas-externas-indice";
const DOC: &str = "0011519";
const NUP: &str = "00001.000001/2026-01";

fn aceitar(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).unwrap();
    loop {
        match listener.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return tcp;
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(erro) => panic!("aceitar conexão loopback: {erro}"),
        }
    }
}

fn aceitar_ate_inatividade(listener: &TcpListener) -> Option<TcpStream> {
    listener.set_nonblocking(true).unwrap();
    let desde = std::time::Instant::now();
    loop {
        match listener.accept() {
            Ok((tcp, peer)) => {
                assert!(peer.ip().is_loopback());
                tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
                return Some(tcp);
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                if desde.elapsed() >= Duration::from_millis(750) {
                    return None;
                }
                thread::sleep(Duration::from_millis(25));
            }
            Err(erro) => panic!("aceitar conexão loopback: {erro}"),
        }
    }
}

fn cabecalho(canal: &mut impl Read) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut byte = [0u8];
    while !bytes.ends_with(b"\r\n\r\n") {
        assert!(bytes.len() < 16_384, "cabeçalho HTTP excessivo");
        canal.read_exact(&mut byte).unwrap();
        bytes.push(byte[0]);
    }
    bytes
}

fn encaminhar(
    canal: &mut impl Read,
    destino: &mut impl Write,
    eventos: &Arc<Mutex<Vec<String>>>,
) -> String {
    let cab = cabecalho(canal);
    let texto = std::str::from_utf8(&cab).unwrap();
    let linha = texto.lines().next().unwrap_or_default();
    let mut partes = linha.split_whitespace();
    let metodo = partes.next().unwrap_or_default();
    let caminho = partes.next().unwrap_or_default();
    let acao = caminho
        .split_once("acao=")
        .map(|(_, restante)| restante.split('&').next().unwrap_or_default())
        .unwrap_or("sem_acao");
    eventos.lock().unwrap().push(format!("{metodo} {acao}"));
    let tamanho = texto
        .lines()
        .find_map(|l| {
            let (nome, valor) = l.split_once(':')?;
            nome.eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000, "corpo HTTP excessivo");
    destino.write_all(&cab).unwrap();
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    destino.write_all(&corpo).unwrap();
    destino.flush().unwrap();
    acao.to_owned()
}

fn estado(caminho: &std::path::Path) -> (Connection, Instalacao) {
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
    processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "7".into(),
            numero: NUP.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "42".into(),
            id_procedimento: "7".into(),
            numero_processo: NUP.into(),
            numero: DOC.into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: std::num::NonZeroU32::new(1).unwrap(),
                usuario: "Operador".into(),
                unidade: "TESTE".into(),
                modificacao: "09/12/2026".into(),
                html_corpo: "<p>Texto sintético</p>".into(),
            }],
        },
    )
    .unwrap();
    let escopo = Escopo {
        instalacao: &instalacao,
        cenario: CENARIO,
        processo: "7",
        documento: "42",
        unidade: "TESTE",
    };
    assinaturas_externas::semear(
        &banco,
        &escopo,
        &Oferta {
            remetente: "Unidade TESTE <unidade@example.invalid>".into(),
            usuarios: vec![Usuario {
                id: "9".into(),
                nome: "Pessoa Assinante".into(),
                email: "assinante@example.invalid".into(),
            }],
        },
    )
    .unwrap();
    assinaturas_externas::liberar(&banco, &escopo, "9", 15)
        .unwrap()
        .expect("a oferta precisa resultar em uma liberação publicada");
    // As três execuções recriam o mesmo cenário e comparam a resposta inteira.
    let linhas = banco
        .execute(
            "UPDATE sim_assinatura_externa_liberacao SET liberacao=?1, validade=?2 WHERE cenario=?3",
            ("09/12/2026 12:00", "24/12/2026 12:00", CENARIO),
        )
        .unwrap();
    assert_eq!(linhas, 1);
    (banco, instalacao)
}

fn executar(pasta: &Pasta, args: &[&str]) -> Output {
    let indexado = args.contains(&"__indice");
    let sem_indice = args.contains(&"__sem_indice");
    let medindo = args.contains(&"__medir");
    let argumentos: Vec<_> = args
        .iter()
        .copied()
        .filter(|arg| !["__indice", "__sem_indice", "__eventos", "__medir"].contains(arg))
        .collect();
    let (cert, identidade) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let banco = pasta.0.join("anti-ies.sqlite3");
    let db = thread::spawn(move || {
        let (banco, instalacao) = estado(&banco);
        for _ in 0..if medindo { 16 } else { 8 } {
            let tcp = if medindo {
                let Some(tcp) = aceitar_ate_inatividade(&servidor) else {
                    break;
                };
                tcp
            } else {
                aceitar(&servidor)
            };
            let mut tcp = tcp;
            atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let eventos = Arc::new(Mutex::new(Vec::new()));
    let capturados = Arc::clone(&eventos);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for _ in 0..if medindo { 16 } else { 8 } {
            let tcp = if medindo {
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
            let acao = encaminhar(&mut canal, &mut destino, &capturados);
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
    tunel.join().expect("proxy sem requisições pendentes");
    db.join().expect("anti-IES sem requisições pendentes");
    pasta.privado("eventos", &eventos.lock().unwrap().join("\n"));
    saida
}

fn eventos(pasta: &Pasta) -> Vec<String> {
    fs::read_to_string(pasta.0.join("eventos"))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

fn json(saida: &Output) -> Value {
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn cli_lista_assinaturas_externas_reusa_a_oferta_com_ou_sem_unidade() {
    let args = ["--json", "documento", "assinaturas-externas", DOC];
    let pasta_sem_indice = Pasta::nova();
    let mut sem_indice = args.to_vec();
    sem_indice.extend(["__sem_indice", "__eventos", "__medir"]);
    let sem_indice = json(&executar(&pasta_sem_indice, &sem_indice));
    let eventos_sem_indice = eventos(&pasta_sem_indice);

    let pasta = Pasta::nova();
    let mut indexada = args.to_vec();
    indexada.extend(["__indice", "__eventos", "__medir"]);
    let fria = json(&executar(&pasta, &indexada));
    let eventos_frios = eventos(&pasta);
    assert_eq!(
        (
            fria["numero"].clone(),
            fria["processo"].clone(),
            fria["liberacoes"].clone()
        ),
        (
            sem_indice["numero"].clone(),
            sem_indice["processo"].clone(),
            sem_indice["liberacoes"].clone()
        )
    );
    assert_eq!(eventos_frios, eventos_sem_indice);
    assert_eq!(fria["requisicoes"], eventos_frios.len());
    assert_eq!(fria["requisicoes"], 5);

    let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
    let arvore_guardada: i64 = banco
        .query_row(
            "SELECT count(*) FROM link_assinado WHERE origem=?1 AND unidade='110000001' \
             AND acao='procedimento_visualizar' AND objeto='7'",
            [ORIGEM],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(arvore_guardada, 1, "árvore assinada precisa estar indexada");

    let retirada = banco
        .execute(
            "DELETE FROM link_assinado WHERE origem=?1 AND unidade='110000001'
             AND acao='assinatura_externa_gerenciar' AND objeto='42'",
            [ORIGEM],
        )
        .unwrap();
    assert_eq!(
        retirada, 1,
        "a primeira leitura deve guardar a oferta direta"
    );

    let quente = json(&executar(&pasta, &indexada));
    let eventos_quentes = eventos(&pasta);
    assert_eq!(
        (
            quente["numero"].clone(),
            quente["processo"].clone(),
            quente["liberacoes"].clone()
        ),
        (
            fria["numero"].clone(),
            fria["processo"].clone(),
            fria["liberacoes"].clone()
        )
    );
    assert_eq!(quente["requisicoes"], 2);
    assert_eq!(quente["requisicoes"], eventos_quentes.len());
    assert_eq!(
        eventos_quentes,
        [
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar"
        ]
    );

    let direto = json(&executar(&pasta, &indexada));
    for campo in ["numero", "processo", "liberacoes"] {
        assert_eq!(direto[campo], quente[campo], "{campo}");
    }
    assert_eq!(direto["requisicoes"], 1);
    assert_eq!(eventos(&pasta), ["GET assinatura_externa_gerenciar"]);

    let explicita = [&["--unidade", "TESTE"][..], &indexada].concat();
    let com_unidade = json(&executar(&pasta, &explicita));
    for campo in ["numero", "processo", "liberacoes"] {
        assert_eq!(com_unidade[campo], direto[campo], "{campo}");
    }
    assert_eq!(com_unidade["requisicoes"], 1);
    assert_eq!(eventos(&pasta), ["GET assinatura_externa_gerenciar"]);

    let divergente = [&["--unidade", "OUTRA"][..], &indexada].concat();
    let resposta = executar(&pasta, &divergente);
    assert!(!resposta.status.success());
    assert!(
        !eventos(&pasta)
            .iter()
            .any(|evento| evento == "GET assinatura_externa_gerenciar")
    );
}

fn preparar_processo(pasta: &Pasta, apagar_oferta: bool) -> (usize, Value, Vec<String>) {
    let preparado = executar(
        pasta,
        &[
            "--json",
            "processo",
            NUP,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
            "__indice",
            "__eventos",
            "__medir",
        ],
    );
    let valor = json(&preparado);
    let trilha = eventos(pasta);
    let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
    let documentos: i64 = banco
        .query_row(
            "SELECT count(*) FROM documento WHERE origem=?1 AND numero_sei=?2 \
             AND id_procedimento='7' AND id_documento='42'",
            (ORIGEM, DOC),
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(
        documentos, 1,
        "processo NUP deve conferir o número e IDs do documento"
    );
    if apagar_oferta {
        let apagados = banco
            .execute(
                "DELETE FROM link_assinado WHERE origem=?1 AND unidade='110000001' \
                 AND acao='assinatura_externa_gerenciar' AND objeto='42'",
                [ORIGEM],
            )
            .unwrap();
        assert_eq!(
            apagados,
            1,
            "oferta ausente após processo NUP; requisições={:?}; trilha={trilha:?}; stderr={}",
            valor["requisicoes"],
            String::from_utf8_lossy(&preparado.stderr)
        );
    }
    (trilha.len(), valor, trilha)
}

#[test]
fn cli_processo_prepara_oferta_de_assinatura_externa() {
    let args = [
        "--json",
        "documento",
        "assinaturas-externas",
        DOC,
        "__indice",
        "__eventos",
        "__medir",
    ];
    let baseline_pasta = Pasta::nova();
    let (baseline_preparacao, baseline_processo, trilha_preparacao) =
        preparar_processo(&baseline_pasta, true);
    let baseline = json(&executar(&baseline_pasta, &args));
    let trilha_baseline = eventos(&baseline_pasta);

    let otimizada_pasta = Pasta::nova();
    let (otimizada_preparacao, otimizada_processo, trilha_otimizada_preparacao) =
        preparar_processo(&otimizada_pasta, false);
    let otimizada = json(&executar(&otimizada_pasta, &args));
    let trilha_otimizada = eventos(&otimizada_pasta);

    assert_eq!(baseline_preparacao, otimizada_preparacao);
    assert_eq!(trilha_preparacao, trilha_otimizada_preparacao);
    assert_eq!(baseline_processo["numero"], otimizada_processo["numero"]);
    assert_eq!(baseline["liberacoes"], otimizada["liberacoes"]);
    assert_eq!(baseline["processo"], otimizada["processo"]);
    assert_eq!(baseline["requisicoes"], 2);
    assert_eq!(
        trilha_baseline,
        [
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar"
        ]
    );
    assert_eq!(otimizada["requisicoes"], 1);
    assert_eq!(trilha_otimizada, ["GET assinatura_externa_gerenciar"]);
}
