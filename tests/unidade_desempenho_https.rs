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

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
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
    let pasta = fixture_tls::Pasta::nova();
    let (cert, identidade_tls) = fixture_tls::identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={}",
            "a".repeat(64)
        ),
    );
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
                let (connect, _, _) = bancada::pedido(&mut tcp);
                assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
                tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").unwrap();
                let mut canal = tls.accept(tcp).unwrap();
                let (bytes, metodo, acao) = bancada::pedido(&mut canal);
                if metodo == "POST" {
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
                eventos.push((metodo, acao));
                let mut destino = TcpStream::connect(endereco).unwrap();
                destino.write_all(&bytes).unwrap();
                destino.shutdown(Shutdown::Write).unwrap();
                let mut resposta = Vec::new();
                destino.read_to_end(&mut resposta).unwrap();
                canal.write_all(&resposta).unwrap();
                canal.flush().unwrap();
            }
            eventos
        });
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando.args(["--json", "unidade", "desempenho", "--de", de, "--ate", ate]);
        if concluidos {
            comando.arg("--concluidos");
        }
        let saida = comando
            .env("IES_URL_CONTROLE_FILE", controle)
            .env("IES_COOKIE_FILE", cookie)
            .env("IES_ORIGEM_FILE", origem)
            .env("SSL_CERT_FILE", cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output();
        parar.store(true, Ordering::SeqCst);
        let eventos = ponte.join().unwrap();
        backend.join().unwrap();
        assert!(eventos.iter().map(|(m, a)| (m.as_str(), a.as_str())).eq([
            ("GET", "procedimento_controlar"),
            ("GET", ACAO),
            ("POST", ACAO),
        ]));
        saida.unwrap()
    })
}

#[test]
fn desempenho_binario_confere_periodo_e_modo_no_anti_ies() {
    for (concluidos, quantidade, tempo_medio) in [(false, 1234, "1d 3h"), (true, 25, "2h 5m")] {
        let saida = executar(concluidos, "01/02/2024", "29/02/2024");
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
