//! Ensaio independente do agregado publicado pelo anti-IES.
use super::*;
use iesei::{
    banco_cassettes::{self, ControleResumido, Linha},
    estatisticas_unidade::{self, Resumo},
    instalacao::Instalacao,
    observacao::{TabelaObservada, UnidadeExibida},
};
use rusqlite::Connection;
use std::io::Read as _;
use std::net::{Shutdown, TcpStream};

const CENARIO: &str = "estatisticas-unidade-cli";

fn preparar() -> (Connection, Instalacao, Resumo) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("PPI").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    let resumo = Resumo {
        processos_gerados: 7,
        processos_com_tramitacao: 1400,
        andamentos_fechados: 400,
        andamentos_abertos: 1000,
        tempo_medio_de_tramitacao: "2h 35m".into(),
        documentos_gerados: Some(0),
        documentos_externos: None,
    };
    estatisticas_unidade::guardar(
        &db,
        &instalacao,
        CENARIO,
        "PPI",
        ("28/02/2024", "29/02/2024"),
        &resumo,
    )
    .unwrap();
    (db, instalacao, resumo)
}

#[test]
fn estatisticas_unidade_cli_publica_agregados_do_periodo_sem_detalhar() {
    let (saida, total) = executar_com_tls(
        &[
            "--json",
            "unidade",
            "estatisticas",
            "--de",
            "2024-02-28",
            "--ate",
            "2024-02-29",
        ],
        None,
        |escuta, parar, tls| {
            let (db, instalacao, esperado) = preparar();
            let original = db.total_changes();
            let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            let endereco = backend.local_addr().unwrap();
            let pedidos = servir(escuta, parar, tls, |bytes, metodo, acao, indice| {
                assert_eq!(
                    (metodo, acao),
                    [
                        ("GET", "procedimento_controlar"),
                        ("GET", "gerar_estatisticas_unidade"),
                        ("POST", "gerar_estatisticas_unidade"),
                    ][indice]
                );
                let mut cliente = TcpStream::connect(endereco).unwrap();
                cliente.write_all(bytes).unwrap();
                cliente.shutdown(Shutdown::Write).unwrap();
                let mut servidor = backend.accept().unwrap().0;
                anti_ies::atender_http(&mut servidor, Some((&db, &instalacao, CENARIO))).unwrap();
                drop(servidor);
                let mut resposta = Vec::new();
                cliente.read_to_end(&mut resposta).unwrap();
                resposta
            });
            assert_eq!(
                db.total_changes(),
                original,
                "a consulta não altera o estado"
            );
            assert_eq!(
                estatisticas_unidade::ler(
                    &db,
                    &instalacao,
                    CENARIO,
                    "PPI",
                    ("28/02/2024", "29/02/2024")
                )
                .unwrap(),
                Some(esperado)
            );
            pedidos
        },
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let relatorio: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(total, 3);
    assert_eq!(
        relatorio,
        serde_json::json!({
            "unidade": "PPI",
            "de": "28/02/2024",
            "ate": "29/02/2024",
            "totais": {
                "processos_gerados": 7,
                "processos_com_tramitacao": 1400,
                "andamentos_fechados": 400,
                "andamentos_abertos": 1000,
                "tempo_medio_de_tramitacao": "2h 35m",
                "documentos_gerados": 0,
                "documentos_externos": null,
            },
            "requisicoes": 3,
        })
    );
}
