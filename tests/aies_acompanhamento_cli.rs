#![cfg(unix)]
use anti_ies::atender_http;
use iesei::acompanhamentos::{self, Acompanhamento, GrupoDeAcompanhamento, Observacao};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

#[path = "support/falha.rs"]
mod falha_cli;
use falha_cli::falha;

#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};

#[path = "aies_acompanhamento_cli/rede.rs"]
mod rede;
use rede::{aceitar, ler_pedido};

#[path = "aies_acompanhamento_cli/execucao.rs"]
mod execucao;
use execucao::executar_comando_na_pasta_com_indice;

const ORIGEM: &str = "https://sei.treinamento.unb.br/sei";
const CENARIO: &str = "bdd-348-acompanhar";
const NUP: &str = "00001.000001/2026-01";

#[derive(Clone, Copy)]
enum EstadoInicial {
    GrupoG,
    SomenteG,
    SomenteH,
    VazioObservado,
    NaoObservado,
    DuasPaginas,
    GrupoUnicoSemVinculo,
}

fn banco(estado: EstadoInicial) -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut db,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    processos::guardar(
        &mut db,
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
    let itens = match estado {
        EstadoInicial::GrupoG => Some(vec![
            Acompanhamento {
                id: "831".into(),
                grupo: "G".into(),
                observacao: "Alvo".into(),
            },
            Acompanhamento {
                id: "832".into(),
                grupo: "H".into(),
                observacao: "Preservar".into(),
            },
        ]),
        EstadoInicial::SomenteG => Some(vec![Acompanhamento {
            id: "831".into(),
            grupo: "G".into(),
            observacao: "Alvo único".into(),
        }]),
        EstadoInicial::SomenteH => Some(vec![Acompanhamento {
            id: "832".into(),
            grupo: "H".into(),
            observacao: "Preservar".into(),
        }]),
        EstadoInicial::VazioObservado | EstadoInicial::GrupoUnicoSemVinculo => Some(vec![]),
        EstadoInicial::NaoObservado => None,
        EstadoInicial::DuasPaginas => Some(
            (1..=51)
                .map(|id| Acompanhamento {
                    id: id.to_string(),
                    grupo: "G".into(),
                    observacao: format!("Observação {id}"),
                })
                .collect(),
        ),
    };
    if let Some(itens) = itens {
        acompanhamentos::registrar(
            &mut db,
            &origem,
            CENARIO,
            "10",
            "TESTE",
            &Observacao { itens },
        )
        .unwrap();
    }
    let grupos = [("19", "G"), ("20", "H")].map(|(id, nome)| GrupoDeAcompanhamento {
        id: id.into(),
        nome: nome.into(),
    });
    let grupos = if matches!(estado, EstadoInicial::GrupoUnicoSemVinculo) {
        &grupos[1..]
    } else {
        &grupos[..]
    };
    acompanhamentos::oferecer_grupos(&db, &origem, CENARIO, "TESTE", grupos).unwrap();
    (db, origem)
}

#[derive(Clone, Copy)]
struct Comando {
    args: &'static [&'static str],
    post: &'static str,
}

const DEIXAR_G: Comando = Comando {
    args: &["processo", "acompanhar", NUP, "--deixar", "--grupo", "G"],
    post: "POST acompanhamento_excluir",
};

fn executar(estado: EstadoInicial) -> (Output, Vec<String>, Option<Observacao>) {
    let (saida, eventos, estado, _) = executar_com(estado, false);
    (saida, eventos, estado)
}

fn executar_com(
    estado: EstadoInicial,
    confirmar: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    executar_com_falha(estado, confirmar, false)
}

fn executar_com_falha(
    estado: EstadoInicial,
    confirmar: bool,
    falha_na_releitura: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    executar_com_falha_modo(estado, confirmar, falha_na_releitura, false)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RespostaDeReleitura {
    Normal,
    Http503,
    Post503DepoisDoEfeito,
    Redirecionamento302,
    NaoEncontrado,
    SemTabela,
}

fn resposta_injetada(resposta: RespostaDeReleitura) -> &'static [u8] {
    match resposta {
        RespostaDeReleitura::Http503 =>
            b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        RespostaDeReleitura::Redirecionamento302 =>
            b"HTTP/1.1 302 Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        RespostaDeReleitura::NaoEncontrado =>
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        RespostaDeReleitura::SemTabela =>
            b"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: 13\r\nConnection: close\r\n\r\n<html></html>",
        RespostaDeReleitura::Post503DepoisDoEfeito =>
            b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        RespostaDeReleitura::Normal => unreachable!(),
    }
}

fn executar_com_falha_modo(
    estado: EstadoInicial,
    confirmar: bool,
    falha_na_releitura: bool,
    modo_humano: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    let resposta = if falha_na_releitura {
        RespostaDeReleitura::Http503
    } else {
        RespostaDeReleitura::Normal
    };
    executar_com_resposta_modo(estado, confirmar, resposta, modo_humano)
}

fn executar_com_resposta_modo(
    estado: EstadoInicial,
    confirmar: bool,
    resposta_na_releitura: RespostaDeReleitura,
    modo_humano: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    executar_comando(
        DEIXAR_G,
        estado,
        confirmar,
        resposta_na_releitura,
        modo_humano,
    )
}

fn executar_comando(
    comando: Comando,
    estado: EstadoInicial,
    confirmar: bool,
    resposta_na_releitura: RespostaDeReleitura,
    modo_humano: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    let pasta = Pasta::nova();
    executar_comando_na_pasta(
        &pasta,
        comando,
        estado,
        confirmar,
        resposta_na_releitura,
        modo_humano,
    )
}

fn executar_comando_na_pasta(
    pasta: &Pasta,
    comando: Comando,
    estado: EstadoInicial,
    confirmar: bool,
    resposta_na_releitura: RespostaDeReleitura,
    modo_humano: bool,
) -> (Output, Vec<String>, Option<Observacao>, Option<Output>) {
    executar_comando_na_pasta_com_indice(
        pasta,
        comando,
        estado,
        confirmar,
        resposta_na_releitura,
        modo_humano,
        true,
    )
}

#[test]
fn bdd_348_01_previa_identifica_g_sem_remover_h() {
    let (saida, eventos, depois) = executar(EstadoInicial::GrupoG);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "deixar");
    assert_eq!(valor["grupo"], "G");
    assert_eq!(valor["id_acompanhamento"], "831");
    assert_eq!(valor["ja_estava"], false);
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert_eq!(valor["requisicoes"].as_u64(), Some(eventos.len() as u64));
    let itens = depois.unwrap().itens;
    assert_eq!(itens.len(), 2);
    assert_eq!(itens[0].id, "831");
    assert_eq!(itens[1].id, "832");
    assert!(
        eventos
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "{eventos:?}"
    );
    assert!(eventos.iter().any(|p| p == "GET acompanhamento_gerenciar"));
}

#[test]
fn bdd_348_03_grupo_g_ausente_nao_toca_h() {
    let (saida, eventos, depois) = executar(EstadoInicial::SomenteH);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "deixar");
    assert_eq!(valor["grupo"], "G");
    assert!(valor["id_acompanhamento"].is_null());
    assert_eq!(valor["ja_estava"], true);
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    let itens = depois.unwrap().itens;
    assert_eq!(itens.len(), 1);
    assert_eq!(itens[0].id, "832");
    assert_eq!(itens[0].grupo, "H");
    assert!(
        eventos
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "{eventos:?}"
    );
}

#[test]
fn observacao_ausente_nao_inventa_lista_vazia() {
    let (saida, eventos, depois) = executar(EstadoInicial::NaoObservado);
    assert_ne!(saida.status.code(), Some(0));
    assert!(depois.is_none());
    assert!(
        eventos
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "{eventos:?}"
    );
}

#[test]
fn observacao_explicitamente_vazia_permite_no_op_sem_escrita() {
    let (saida, eventos, depois) = executar(EstadoInicial::VazioObservado);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} eventos={eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["operacao"], "deixar");
    assert_eq!(valor["grupo"], "G");
    assert!(valor["id_acompanhamento"].is_null());
    assert_eq!(valor["ja_estava"], true);
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert_eq!(depois.unwrap().itens, Vec::<Acompanhamento>::new());
    assert!(eventos.iter().any(|p| p == "GET acompanhamento_gerenciar"));
    assert!(
        eventos
            .iter()
            .all(|p| p.starts_with("GET ") || p == "POST protocolo_pesquisa_rapida"),
        "{eventos:?}"
    );
}

#[path = "aies_acompanhamento_cli/confirmacao.rs"]
mod confirmacao;

#[path = "aies_acompanhamento_cli/inclusao.rs"]
mod inclusao;

#[test]
fn cli_lista_grupos_de_acompanhamento_do_sqlite_em_tres_gets() {
    let (saida, eventos, depois, _) = executar_comando(
        Comando {
            args: &["unidade", "listar-grupos-acompanhamento"],
            post: "",
        },
        EstadoInicial::GrupoG,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar",
        ]
    );
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(
        valor,
        serde_json::json!({
            "unidade": "TESTE", "total_declarado": 2,
            "itens": [{"id": "19", "nome": "G"}, {"id": "20", "nome": "H"}],
        })
    );
    let acompanhamentos = depois.unwrap().itens;
    assert_eq!(
        acompanhamentos
            .iter()
            .map(|linha| linha.id.as_str())
            .collect::<Vec<_>>(),
        ["831", "832"]
    );
}

#[test]
fn cli_lista_grupos_recusa_resposta_indisponivel_ou_sem_tabela() {
    for resposta in [RespostaDeReleitura::Http503, RespostaDeReleitura::SemTabela] {
        let (saida, eventos, depois, _) = executar_comando(
            Comando {
                args: &["unidade", "listar-grupos-acompanhamento"],
                post: "",
            },
            EstadoInicial::GrupoG,
            false,
            resposta,
            false,
        );
        assert!(!saida.status.success(), "{eventos:?}");
        assert!(saida.stdout.is_empty(), "não publicar uma lista falsa");
        assert!(!saida.stderr.is_empty());
        assert_eq!(
            eventos,
            [
                "GET procedimento_controlar",
                "GET acompanhamento_listar",
                "GET grupo_acompanhamento_listar",
            ]
        );
        assert_eq!(
            depois.unwrap().itens,
            vec![
                Acompanhamento {
                    id: "831".into(),
                    grupo: "G".into(),
                    observacao: "Alvo".into(),
                },
                Acompanhamento {
                    id: "832".into(),
                    grupo: "H".into(),
                    observacao: "Preservar".into(),
                },
            ]
        );
    }
}

#[path = "aies_acompanhamento_cli/listagem.rs"]
mod listagem;

#[path = "aies_acompanhamento_cli/criar_grupo.rs"]
mod criar_grupo;

#[test]
fn criacao_de_grupo_com_releitura_indisponivel_nao_repete_post() {
    let (saida, eventos, estado, previa) = executar_comando(
        Comando {
            args: &[
                "grupo-acompanhamento",
                "criar",
                "--nome",
                "Triagem & balcão",
            ],
            post: "POST grupo_acompanhamento_cadastrar",
        },
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::Http503,
        false,
    );
    assert!(!saida.status.success(), "{eventos:?}");
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("Confira o catálogo antes de repetir"));
    let previa = previa.unwrap();
    assert!(!previa.status.success());
    assert!(
        String::from_utf8_lossy(&previa.stderr).contains("A unidade já tem um grupo com esse nome")
    );
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar",
            "GET grupo_acompanhamento_cadastrar",
            "POST grupo_acompanhamento_cadastrar",
            "GET grupo_acompanhamento_listar",
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar",
        ]
    );
    assert_eq!(estado.unwrap().itens.len(), 2);
}

#[path = "aies_acompanhamento_cli/alterar_grupo.rs"]
mod alterar_grupo;

#[path = "aies_acompanhamento_cli/excluir_grupo.rs"]
mod excluir_grupo;

#[path = "aies_acompanhamento_cli/reuso_grupos.rs"]
mod reuso_grupos;

#[path = "aies_acompanhamento_cli/alteracao.rs"]
mod alteracao;
