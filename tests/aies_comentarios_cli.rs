//! BDD-257-01: CLI Rust real -> HTTPS loopback -> anti-IES -> SQLite.
#![cfg(unix)]
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::comentarios::{self, Comentario, Observacao, Visao};
use iesei::instalacao::Instalacao;
use iesei::observacao::{FaixaObservada, TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
#[path = "support/falha.rs"]
mod falha_cli;
use falha_cli::falha;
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

#[path = "aies_comentarios_cli/documento.rs"]
mod documento;

#[path = "aies_comentarios_cli/unidade_painel.rs"]
mod unidade_painel;

#[path = "aies_comentarios_cli/jornada_hit.rs"]
mod jornada_hit;

#[path = "aies_comentarios_cli/acessos_externos.rs"]
mod acessos_externos;
#[path = "aies_comentarios_cli/assinaturas_externas.rs"]
mod assinaturas_externas;
#[path = "aies_comentarios_cli/pontos_de_controle.rs"]
mod pontos_de_controle;

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "bdd-257-comentarios";
const NUP: &str = "00001.000001/2026-01";

#[derive(Clone, Copy, Debug)]
enum Modo {
    Completa,
    LeituraVazia,
    ParcialSemItens,
    Parcial,
    Desconhecida,
    Previa,
    PreviaVazia,
    Confirmar,
    ConfirmarVazia,
    NaoConfirmado,
}

fn aceitar(escuta: &TcpListener, parar: &AtomicBool) -> Option<TcpStream> {
    loop {
        match escuta.accept() {
            Ok((cliente, peer)) => {
                assert!(peer.ip().is_loopback());
                cliente
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                cliente
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(cliente);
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

fn pedido_http(fonte: &mut impl Read) -> (Vec<u8>, String) {
    let mut cabecalho = Vec::new();
    let mut byte = [0u8];
    while !cabecalho.ends_with(b"\r\n\r\n") {
        assert!(cabecalho.len() < 16_384);
        fonte.read_exact(&mut byte).unwrap();
        cabecalho.push(byte[0]);
    }
    let texto = std::str::from_utf8(&cabecalho).unwrap();
    let metodo = texto.split_whitespace().next().unwrap().to_owned();
    let acao = texto
        .lines()
        .next()
        .unwrap()
        .split_once('?')
        .and_then(|(_, query)| {
            query
                .split_whitespace()
                .next()?
                .split('&')
                .find_map(|campo| {
                    campo
                        .strip_prefix("acao=")
                        .or_else(|| campo.strip_prefix("acao_ajax="))
                })
        })
        .unwrap_or("sem_acao")
        .to_owned();
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave
                .eq_ignore_ascii_case("content-length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 64_000);
    let mut corpo = vec![0; tamanho];
    fonte.read_exact(&mut corpo).unwrap();
    cabecalho.extend(corpo);
    (cabecalho, format!("{metodo} {acao}"))
}

fn estado(modo: Modo) -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(
                Some(1),
                FaixaObservada::nova(1, 1),
                vec![Linha {
                    id: "10".into(),
                    numero: NUP.into(),
                    visualizado: false,
                    sigiloso: false,
                }],
            )
            .unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut banco,
        &origem,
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
    if !matches!(modo, Modo::Desconhecida) {
        let vazia = matches!(
            modo,
            Modo::LeituraVazia | Modo::PreviaVazia | Modo::ConfirmarVazia
        );
        comentarios::guardar(
            &mut banco,
            &origem,
            CENARIO,
            "10",
            &Observacao {
                visao: Visao::Processo,
                total_declarado: if vazia {
                    0
                } else if matches!(modo, Modo::Parcial | Modo::ParcialSemItens) {
                    2
                } else {
                    1
                },
                itens: if vazia || matches!(modo, Modo::ParcialSemItens) {
                    vec![]
                } else {
                    vec![Comentario {
                        id: "42".into(),
                        data_hora: "10/11/2026 08:00".into(),
                        unidade: "TESTE".into(),
                        usuario: "operador".into(),
                        texto: "Comentário sintético & conferido".into(),
                        protocolo: None,
                        tipo: None,
                    }]
                },
            },
        )
        .unwrap();
    }
    (banco, origem)
}

struct TunelEstado {
    post_realizado: bool,
    leitura_interrompida: bool,
}

fn atender_conexao_tunel(
    mut tcp: TcpStream,
    tls: &TlsAcceptor,
    backend_addr: std::net::SocketAddr,
    vistos: &Mutex<Vec<String>>,
    modo: Modo,
    estado: &mut TunelEstado,
) {
    let (connect, _) = pedido_http(&mut tcp);
    assert!(connect.starts_with(b"CONNECT "));
    tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .unwrap();
    let mut canal = tls.accept(tcp).unwrap();
    let (req, evento) = pedido_http(&mut canal);
    let mut destino = TcpStream::connect(backend_addr).unwrap();
    destino.write_all(&req).unwrap();
    destino.shutdown(Shutdown::Write).unwrap();
    let mut resposta = Vec::new();
    destino.read_to_end(&mut resposta).unwrap();
    vistos.lock().unwrap().push(evento.clone());
    if matches!(modo, Modo::NaoConfirmado)
        && estado.post_realizado
        && !estado.leitura_interrompida
        && evento == "GET comentario_listar"
    {
        // O POST já foi aplicado. Só a primeira releitura falha;
        // a segunda CLI deverá enxergar o efeito persistido.
        estado.leitura_interrompida = true;
        canal
            .write_all(
                b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            )
            .unwrap();
    } else {
        canal.write_all(&resposta).unwrap();
    }
    if evento == "POST comentario_cadastrar" {
        estado.post_realizado = true;
    }
    canal.flush().unwrap();
}

fn com_bancada<T>(
    modo: Modo,
    preparar: impl FnOnce() -> (Connection, Instalacao) + Send + 'static,
    executar_cli: impl FnOnce(&dyn Fn(&[&str]) -> Output) -> T,
) -> (T, Vec<String>) {
    let pasta = Pasta::nova();
    let (cert, tls_id) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado("url", &format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}", "a".repeat(64)
    ));
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let numero_da_bancada = std::process::id();
    let usuario = format!("operador-{numero_da_bancada}");
    let senha = format!("fixture-{numero_da_bancada}");
    let entrada_da_bancada = [
        ("usuario", usuario.as_str()),
        ("senha", senha.as_str()),
        ("orgao", "TESTE"),
    ]
    .map(|(campo, valor)| format!("{campo}={valor}"))
    .join("\n");
    let credenciais = pasta.privado("credenciais", &entrada_da_bancada);
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let proxy_port = proxy.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = Arc::clone(&stop);
    let servidor = thread::spawn(move || {
        let (banco, instalacao) = preparar();
        while let Some(mut cliente) = aceitar(&backend, &stopped) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let vistos = Arc::clone(&eventos);
    let stopped = Arc::clone(&stop);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut estado = TunelEstado {
            post_realizado: false,
            leitura_interrompida: false,
        };
        while let Some(tcp) = aceitar(&proxy, &stopped) {
            atender_conexao_tunel(tcp, &tls, backend_addr, &vistos, modo, &mut estado);
        }
    });
    let chamar = |args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{proxy_port}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        if args.ends_with(&["unidade", "painel"]) || args.ends_with(&["unidade", "atual"]) {
            // O IES cria o diretório do índice com 0700. A pasta da
            // identidade TLS existe antes do comando e tem o modo padrão.
            comando
                .env(
                    "IES_INDICE_FILE",
                    pasta.0.join("indice").join("ies.sqlite3"),
                )
                .env_remove("IES_SEM_INDICE");
        }
        if args.contains(&"liberar-acesso-externo") || args.contains(&"liberar-assinatura-externa")
        {
            comando.env("IES_CREDENCIAIS_FILE", &credenciais);
        }
        comando.output().unwrap()
    };
    let resultado = executar_cli(&chamar);
    stop.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    servidor.join().unwrap();
    let eventos = eventos.lock().unwrap().clone();
    (resultado, eventos)
}

fn executar(modo: Modo) {
    let comando: &[&str] = if matches!(
        modo,
        Modo::Previa
            | Modo::PreviaVazia
            | Modo::Confirmar
            | Modo::ConfirmarVazia
            | Modo::NaoConfirmado
    ) {
        &[
            "--json",
            "processo",
            "comentar",
            NUP,
            "--texto",
            " Comentário novo ",
        ]
    } else {
        &["--json", "processo", "comentarios", NUP]
    };
    let comando_confirmado = [
        "--json",
        "processo",
        "comentar",
        NUP,
        "--texto",
        " Comentário novo ",
        "--confirmar",
    ];
    let ((saida, posterior), eventos) = com_bancada(
        modo,
        move || estado(modo),
        |chamar| {
            let saida = if matches!(
                modo,
                Modo::Confirmar | Modo::ConfirmarVazia | Modo::NaoConfirmado
            ) {
                chamar(&comando_confirmado)
            } else {
                chamar(comando)
            };
            // A segunda invocação confere o estado SQLite após a operação.
            let posterior = matches!(
                modo,
                Modo::Previa | Modo::Confirmar | Modo::ConfirmarVazia | Modo::NaoConfirmado
            )
            .then(|| chamar(&["--json", "processo", "comentarios", NUP]));
            (saida, posterior)
        },
    );
    verificar(modo, &saida, &eventos);
    verificar_posterior(modo, posterior);
}

fn verificar_posterior(modo: Modo, posterior: Option<Output>) {
    let Some(posterior) = posterior else {
        return;
    };
    assert_eq!(posterior.status.code(), Some(0));
    let foto: serde_json::Value = serde_json::from_slice(&posterior.stdout).unwrap();
    assert_eq!(foto["lista_completa"], true);
    if matches!(modo, Modo::ConfirmarVazia) {
        assert_eq!(foto["total"], 1);
        assert_eq!(foto["comentarios"].as_array().unwrap().len(), 1);
        assert_eq!(foto["comentarios"][0]["texto"], " Comentário novo ");
        return;
    }
    let total = if matches!(modo, Modo::Confirmar | Modo::NaoConfirmado) {
        2
    } else {
        1
    };
    assert_eq!(foto["total"], total);
    assert_eq!(foto["comentarios"].as_array().unwrap().len(), total);
    if matches!(modo, Modo::Confirmar | Modo::NaoConfirmado) {
        assert_eq!(foto["comentarios"][1]["texto"], " Comentário novo ");
        assert_ne!(foto["comentarios"][1]["id"], "42");
    }
    assert_eq!(foto["comentarios"][0]["id"], "42");
    assert_eq!(
        foto["comentarios"][0]["texto"],
        "Comentário sintético & conferido"
    );
}

fn verificar(modo: Modo, saida: &Output, eventos: &[String]) {
    let erro_esperado = match modo {
        Modo::Parcial | Modo::ParcialSemItens => Some("Leitura"),
        Modo::Desconhecida => Some("ComentariosNaoOferecidos"),
        Modo::NaoConfirmado => Some("NaoConfirmado"),
        Modo::Completa
        | Modo::LeituraVazia
        | Modo::Previa
        | Modo::PreviaVazia
        | Modo::Confirmar
        | Modo::ConfirmarVazia => None,
    };
    if let Some(erro) = erro_esperado {
        // Lista incompleta ou desconhecida não vira vazia nem completa:
        // a falha não publica nada no stdout.
        falha(saida, erro);
    } else {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{modo:?}: stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        if matches!(
            modo,
            Modo::Previa | Modo::PreviaVazia | Modo::Confirmar | Modo::ConfirmarVazia
        ) {
            let confirmado = matches!(modo, Modo::Confirmar | Modo::ConfirmarVazia);
            assert_eq!(json["nup"], NUP);
            assert_eq!(json["texto"], " Comentário novo ");
            assert_eq!(json["confirmado"], confirmado);
            assert_eq!(json["alterado"], confirmado);
        } else if matches!(modo, Modo::LeituraVazia) {
            assert_eq!(json["nup"], NUP);
            assert_eq!(json["total"], 0);
            assert_eq!(json["lista_completa"], true);
            assert_eq!(json["comentarios"], serde_json::json!([]));
        } else {
            assert_eq!(json["nup"], NUP);
            assert_eq!(json["total"], 1);
            assert_eq!(json["lista_completa"], true);
            assert_eq!(json["comentarios"][0]["id"], "42");
            assert_eq!(json["comentarios"][0]["usuario"], "operador");
            assert_eq!(json["comentarios"][0]["unidade"], "TESTE");
            assert_eq!(json["comentarios"][0]["data_hora"], "10/11/2026 08:00");
            assert_eq!(
                json["comentarios"][0]["texto"],
                "Comentário sintético & conferido"
            );
        }
    }
    let posts = eventos
        .iter()
        .filter(|e| e.as_str() == "POST comentario_cadastrar")
        .count();
    assert_eq!(
        posts,
        usize::from(matches!(
            modo,
            Modo::Confirmar | Modo::ConfirmarVazia | Modo::NaoConfirmado
        )),
        "um único POST somente na confirmação: {eventos:?}"
    );
    assert!(
        eventos
            .iter()
            .all(|e| e.starts_with("GET ") || e == "POST comentario_cadastrar"),
        "transição inesperada: {eventos:?}"
    );
    if matches!(
        modo,
        Modo::Previa
            | Modo::PreviaVazia
            | Modo::Confirmar
            | Modo::ConfirmarVazia
            | Modo::NaoConfirmado
    ) {
        assert!(eventos.iter().any(|e| e == "GET comentario_cadastrar"));
    }
    let listagens = eventos
        .iter()
        .filter(|e| e.as_str() == "GET comentario_listar")
        .count();
    assert_eq!(
        listagens,
        match modo {
            Modo::Desconhecida => 0,
            Modo::PreviaVazia
            | Modo::LeituraVazia
            | Modo::Completa
            | Modo::Parcial
            | Modo::ParcialSemItens => 1,
            Modo::Previa => 2,
            Modo::Confirmar | Modo::ConfirmarVazia | Modo::NaoConfirmado => 3,
        },
        "a segunda CLI relê os comentários após a prévia"
    );
}

#[test]
fn bdd_257_01_lista_completa_na_cli_real() {
    executar(Modo::Completa);
}

#[test]
fn trabalho_guardado_reduz_a_segunda_leitura_de_comentarios_com_unidade_conferida() {
    let (primeiras, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let comando = [
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "comentarios",
                NUP,
            ];
            let primeira = chamar(&comando);
            let segunda = chamar(&comando);
            (primeira, segunda)
        },
    );
    let json = |saida: &Output| -> serde_json::Value {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice(&saida.stdout).unwrap()
    };
    let primeira = json(&primeiras.0);
    let segunda = json(&primeiras.1);
    assert_eq!(primeira["comentarios"], segunda["comentarios"]);
    assert_eq!(primeira["total"], segunda["total"]);
    assert_eq!(primeira["id_procedimento"], segunda["id_procedimento"]);
    assert_eq!(primeira["requisicoes"], 4);
    assert_eq!(segunda["requisicoes"], 3);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ]
    );
}
#[test]
fn bdd_257_01_pagina_incompleta_nao_e_lista_total() {
    executar(Modo::Parcial);
}
#[test]
fn bdd_257_01_ausencia_de_foto_nao_e_lista_vazia() {
    executar(Modo::Desconhecida);
}

#[test]
fn bdd_257_02_previa_observa_formulario_sem_post() {
    executar(Modo::Previa);
}

#[test]
fn bdd_257_02_previa_em_processo_sem_comentarios_segue_302_para_cadastro() {
    executar(Modo::PreviaVazia);
}

#[test]
fn bdd_257_02_confirmacao_post_unico_e_releitura_independente() {
    executar(Modo::Confirmar);
}

#[test]
fn bdd_257_02_confirmacao_do_primeiro_comentario_em_lista_vazia() {
    executar(Modo::ConfirmarVazia);
}

#[test]
fn bdd_257_03_releitura_503_apos_post_nao_repete_escrita() {
    executar(Modo::NaoConfirmado);
}

#[test]
fn leitura_de_comentarios_vazios_segue_cadastro_sem_post() {
    executar(Modo::LeituraVazia);
}

#[test]
fn foto_sem_itens_com_total_positivo_nao_e_lista_vazia() {
    executar(Modo::ParcialSemItens);
}
