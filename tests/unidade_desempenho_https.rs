//! O binário consulta a rota do anti-IES via HTTPS local.
#![cfg(unix)]

use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::desempenho::{self, Item, Periodo};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
#[path = "aies_acompanhamento_cli/rede.rs"]
mod rede;

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "unidade-desempenho";
const ACAO: &str = "gerar_estatisticas_desempenho_processos";

fn banco() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("PPI").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    for (concluidos, quantidade, tempo_medio) in [(false, 1234, "1d 3h"), (true, 25, "2h 5m")] {
        desempenho::registrar(
            &mut db,
            &origem,
            CENARIO,
            "PPI",
            Periodo {
                de: "01/02/2024",
                ate: "29/02/2024",
                concluidos,
            },
            &[Item {
                tipo: "Atendimento & análise".into(),
                quantidade,
                tempo_medio: tempo_medio.into(),
            }],
        )
        .unwrap();
    }
    (db, origem)
}

fn escuta() -> TcpListener {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    escuta
}

fn executar(concluidos: bool, de: &str, ate: &str) -> Output {
    executar_com_mutacao(concluidos, de, ate, None, true)
}

fn executar_com_mutacao(
    concluidos: bool,
    de: &str,
    ate: &str,
    mutacao: Option<(&str, &str)>,
    json: bool,
) -> Output {
    executar_rodadas(concluidos, de, ate, mutacao, json, 1, false).remove(0)
}

fn executar_rodadas(
    concluidos: bool,
    de: &str,
    ate: &str,
    mutacao: Option<(&str, &str)>,
    json: bool,
    rodadas: usize,
    contencao: bool,
) -> Vec<Output> {
    let pasta = fixture_tls::Pasta::nova();
    let (cert, identidade_tls) = fixture_tls::identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let indice = pasta.0.join("indice/desempenho.sqlite3");
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = escuta();
    let endereco = servidor.local_addr().unwrap();
    let proxy = escuta();
    let porta = proxy.local_addr().unwrap().port();
    let parar = AtomicBool::new(false);
    thread::scope(|escopo| {
        let backend = escopo.spawn(|| {
            let (db, instalacao) = banco();
            while let Some(mut canal) = rede::aceitar(&servidor, &parar) {
                anti_ies::atender_http(&mut canal, Some((&db, &instalacao, CENARIO))).unwrap();
            }
        });
        let identidade_tls = &identidade_tls;
        let ponte = escopo.spawn(|| {
            let tls = TlsAcceptor::new(identidade_tls.clone()).unwrap();
            let mut eventos = Vec::new();
            while let Some(mut tcp) = rede::aceitar(&proxy, &parar) {
                let (connect, _) = rede::ler_pedido(&mut tcp);
                assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
                tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").unwrap();
                let mut canal = tls.accept(tcp).unwrap();
                let (bytes, evento) = rede::ler_pedido(&mut canal);
                let consulta = evento.starts_with("POST ");
                if consulta {
                    let pedido = std::str::from_utf8(&bytes).unwrap();
                    let corpo = pedido.split_once("\r\n\r\n").unwrap().1;
                    assert_eq!(corpo, format!(
                        "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&selOrgao=&txtTipoProcedimento=\
                         &hdnIdTipoProcedimento=&hdnTiposProcedimento=&txtPeriodoDe={}\
                         &txtPeriodoA={}{}&hdnInfraSelecoes=Infra",
                        de.replace('/', "%2F"), ate.replace('/', "%2F"),
                        if concluidos { "&chkSinConcluidos=on" } else { "" }
                    ));
                }
                eventos.push(evento);
                let mut destino = TcpStream::connect(endereco).unwrap();
                destino.write_all(&bytes).unwrap();
                destino.shutdown(Shutdown::Write).unwrap();
                let mut resposta = Vec::new();
                destino.read_to_end(&mut resposta).unwrap();
                // Alterar somente a resposta da consulta, sem mudar o Content-Length.
                if let (true, Some((antes, depois))) = (consulta, mutacao) {
                    assert_eq!(antes.len(), depois.len());
                    let posicoes: Vec<_> = resposta
                        .windows(antes.len())
                        .enumerate()
                        .filter_map(|(i, bytes)| (bytes == antes.as_bytes()).then_some(i))
                        .collect();
                    let [posicao] = posicoes.as_slice() else {
                        panic!("esperado um único campo para a mutação");
                    };
                    resposta[*posicao..*posicao + antes.len()].copy_from_slice(depois.as_bytes());
                }
                canal.write_all(&resposta).unwrap();
                canal.flush().unwrap();
            }
            eventos
        });
        let saidas: Vec<_> = (0..rodadas)
            .map(|rodada| {
                let mut gravador =
                    (contencao && rodada > 0).then(|| Connection::open(&indice).unwrap());
                let _reserva = gravador.as_mut().map(|banco| {
                    let reserva = banco
                        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                        .unwrap();
                    reserva.execute("DELETE FROM link_assinado", []).unwrap();
                    reserva
                });
                let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
                if json {
                    comando.arg("--json");
                }
                comando.args(["unidade", "desempenho", "--de", de, "--ate", ate]);
                if concluidos {
                    comando.arg("--concluidos");
                }
                comando
                    .env("IES_URL_CONTROLE_FILE", &controle)
                    .env("IES_COOKIE_FILE", &cookie)
                    .env("IES_ORIGEM_FILE", &origem)
                    .env("SSL_CERT_FILE", &cert)
                    .env("IES_INDICE_FILE", &indice)
                    .env_remove("IES_SEM_INDICE")
                    .env("https_proxy", format!("http://127.0.0.1:{porta}"))
                    .env("HOME", &pasta.0)
                    .env_remove("HTTPS_PROXY")
                    .env_remove("ALL_PROXY")
                    .env_remove("all_proxy")
                    .env_remove("NO_PROXY")
                    .env_remove("no_proxy")
                    .env_remove("IES_CONFIG_FILE")
                    .env_remove("IES_CREDENCIAIS_FILE")
                    .output()
                    .unwrap()
            })
            .collect();
        parar.store(true, Ordering::SeqCst);
        let eventos = ponte.join().unwrap();
        backend.join().unwrap();
        let mut esperados: Vec<_> = std::iter::once("GET procedimento_controlar".to_owned())
            .chain((0..rodadas).flat_map(|_| [format!("GET {ACAO}"), format!("POST {ACAO}")]))
            .collect();
        if contencao && rodadas > 1 {
            esperados.insert(3, "GET procedimento_controlar".to_owned());
        }
        assert_eq!(eventos, esperados);
        saidas
    })
}

#[test]
fn desempenho_binario_confere_periodo_e_modo_no_anti_ies() {
    for (concluidos, quantidade, tempo_medio) in [(false, 1234, "1d 3h"), (true, 25, "2h 5m")] {
        let saidas = executar_rodadas(concluidos, "01/02/2024", "29/02/2024", None, true, 2, false);
        let saida = &saidas[0];
        assert!(saidas[1].status.success());
        assert_eq!(saida.stdout, saidas[1].stdout);
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(
            valor,
            serde_json::json!({
                "unidade": "PPI", "de": "01/02/2024", "ate": "29/02/2024", "concluidos": concluidos,
                "total": 1, "itens": [{"tipo": "Atendimento & análise", "quantidade": quantidade, "tempo_medio": tempo_medio}]
            })
        );
    }
}

#[test]
fn desempenho_binario_recusa_periodo_sem_observacao() {
    let saida = executar(true, "02/02/2024", "29/02/2024");
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("503"),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
}

fn conferir_recusa_mutacao(antes: &str, depois: &str, diagnostico: &str) {
    let saida = executar_com_mutacao(
        true,
        "01/02/2024",
        "29/02/2024",
        Some((antes, depois)),
        true,
    );
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains(diagnostico), "{erro}");
}

#[test]
fn desempenho_binario_recusa_periodo_divergente_na_resposta() {
    conferir_recusa_mutacao(
        "value='01/02/2024'",
        "value='02/02/2024'",
        "O resultado de desempenho não confirmou os critérios solicitados",
    );
}

#[test]
fn desempenho_binario_recusa_checkbox_divergente_na_resposta() {
    conferir_recusa_mutacao(
        "name='chkSinConcluidos' checked>",
        "name='chkSinConcluidos'        >",
        "O resultado de desempenho não confirmou os critérios solicitados",
    );
}

#[test]
fn desempenho_binario_recusa_tabela_nao_identificada() {
    conferir_recusa_mutacao(
        "<table summary=",
        "<table data-xx=",
        "Resultado da consulta de desempenho ausente",
    );
}

#[test]
fn desempenho_binario_exibe_modo_e_total_de_tipos() {
    for (concluidos, criterio, linha) in [
        (
            false,
            "Sem filtro de concluídos",
            "Atendimento & análise | 1234 | 1d 3h",
        ),
        (
            true,
            "Somente concluídos",
            "Atendimento & análise | 25 | 2h 5m",
        ),
    ] {
        let saida = executar_com_mutacao(concluidos, "01/02/2024", "29/02/2024", None, false);
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let texto = String::from_utf8(saida.stdout).unwrap();
        assert_eq!(
            texto,
            format!(
                "Desempenho em PPI de 01/02/2024 a 29/02/2024. {criterio}. 1 tipo de processo retornado.\n{linha}\n"
            )
        );
    }
}

#[test]
fn desempenho_binario_reutiliza_oferta_durante_escrita_no_indice() {
    let saidas = executar_rodadas(false, "01/02/2024", "29/02/2024", None, true, 2, true);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert_eq!(saidas[0].stdout, saidas[1].stdout);
}
