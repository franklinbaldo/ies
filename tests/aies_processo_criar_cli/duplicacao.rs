//! Executa a duplicação seletiva no binário real e confere o efeito SQLite.
#[path = "duplicacao_arvore.rs"]
mod arvore;

use super::{CENARIO, envio, executar_em_bancada};
use iesei::{
    documento_versoes::{self, DocumentoSimulado, Revisao},
    instalacao::Instalacao,
    processos::{self, ProcessoSimulado},
};
use rusqlite::Connection;
use serde_json::Value;
use std::num::NonZeroU32;
use std::process::Output;

pub(super) const NUP: &str = envio::NUP;
pub(super) const ID_ORIGEM: &str = "10";
const ID_A: &str = "70001";
const ID_B: &str = "70002";
const NUMERO_A: &str = "0098001";
pub(super) const NUMERO_B: &str = "0098002";
const CONTEUDO_A: &str = "<p>Texto do primeiro despacho</p>";
const CONTEUDO_B: &str = "<p>Texto atualizado do segundo despacho</p>";
const COMANDO: &[&str] = &[
    "--json",
    "processo",
    "duplicar",
    NUP,
    "--documento",
    NUMERO_B,
];

pub(super) fn preparar() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = envio::preparar();
    let revisao = |versao, html: &str| Revisao {
        versao: NonZeroU32::new(versao).unwrap(),
        usuario: "Pessoa de ensaio".into(),
        unidade: "TESTE".into(),
        modificacao: "07/12/2026".into(),
        html_corpo: html.into(),
    };
    for (id, numero, revisoes) in [
        (ID_A, NUMERO_A, vec![revisao(1, CONTEUDO_A)]),
        (
            ID_B,
            NUMERO_B,
            vec![revisao(1, "<p>Texto antigo</p>"), revisao(2, CONTEUDO_B)],
        ),
    ] {
        documento_versoes::guardar(
            &mut banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: id.into(),
                id_procedimento: ID_ORIGEM.into(),
                numero_processo: NUP.into(),
                numero: numero.into(),
                tipo: "Despacho".into(),
                revisoes,
            },
        )
        .unwrap();
    }
    (banco, instalacao)
}

#[derive(Debug, PartialEq, Eq)]
struct Foto {
    processo: ProcessoSimulado,
    documentos: Vec<DocumentoSimulado>,
}

struct JornadaDuplicacao {
    reusar_indice: bool,
    confirmacao: Output,
    consulta: Option<Output>,
    escrita: Vec<String>,
    leitura_http: Vec<String>,
    antes: Vec<Foto>,
    depois: Vec<Foto>,
    associacao_indice: Option<(String, String)>,
}

fn total(saida: Option<&Output>) -> Option<u64> {
    let recibo = serde_json::from_slice::<Value>(&saida?.stdout).ok()?;
    recibo["requisicoes"].as_u64()
}

fn observar(banco: &Connection, instalacao: &Instalacao) -> Vec<Foto> {
    let mut stmt = banco
        .prepare("SELECT id_procedimento FROM sim_processo WHERE origem=?1 AND cenario=?2 ORDER BY id_procedimento")
        .unwrap();
    stmt.query_map(rusqlite::params![instalacao.url_base(), CENARIO], |r| {
        r.get::<_, String>(0)
    })
    .unwrap()
    .map(|id| {
        let id = id.unwrap();
        let processo = processos::ler(banco, instalacao, CENARIO, &id)
            .unwrap()
            .unwrap();
        let documentos = documento_versoes::ids_do_processo(banco, instalacao, CENARIO, &id)
            .unwrap()
            .into_iter()
            .map(|doc| {
                documento_versoes::ler(banco, instalacao, CENARIO, &doc)
                    .unwrap()
                    .unwrap()
            })
            .collect();
        Foto {
            processo,
            documentos,
        }
    })
    .collect()
}

#[test]
fn duplicacao_previa_escolhe_numero_lexical_sem_escrever() {
    let (saida, _, pedidos, antes, depois) =
        executar_em_bancada(COMANDO, false, false, preparar, observar);
    assert!(
        saida.status.success(),
        "{} {pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resposta: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resposta["documento"], NUMERO_B);
    assert_eq!(resposta["id_documento"], ID_B);
    assert_eq!(resposta["confirmado"], false);
    assert!(pedidos.iter().any(|p| p == "GET procedimento_duplicar 200"));
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    assert_eq!(antes, depois);
}

#[test]
fn duplicacao_confirma_so_a_copia_escolhida_e_rele_o_novo_processo() {
    let mut args = COMANDO.to_vec();
    args.push("--confirmar");
    let (saida, _, pedidos, antes, depois) =
        executar_em_bancada(&args, false, false, preparar, observar);
    assert!(
        saida.status.success(),
        "{} {pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resposta: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resposta["confirmado"], true);
    assert_eq!(resposta["documento"], NUMERO_B);
    assert_eq!(resposta["id_documento"], ID_B);
    assert_eq!(resposta["nup"], NUP);
    assert_eq!(resposta["id_procedimento"], ID_ORIGEM);
    assert_eq!(resposta["requisicoes"], pedidos.len());
    let posicao = pedidos
        .iter()
        .position(|p| p == "POST procedimento_duplicar 200")
        .unwrap();
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert!(
        pedidos[..posicao]
            .iter()
            .any(|p| p == "GET procedimento_duplicar 200")
    );
    assert_eq!(
        &pedidos[posicao + 1..],
        [
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200"
        ]
    );

    let [origem, novo] = depois.as_slice() else {
        panic!("esperava origem e nova cópia")
    };
    assert_eq!(antes.as_slice(), std::slice::from_ref(origem));
    assert_eq!(resposta["novo_nup"], novo.processo.numero);
    assert_eq!(resposta["novo_id_procedimento"], novo.processo.id);
    assert_ne!(novo.processo.numero, origem.processo.numero);
    assert_ne!(novo.processo.id, origem.processo.id);
    let [copia] = novo.documentos.as_slice() else {
        panic!("esperava uma cópia")
    };
    assert_eq!(resposta["novo_documento"], copia.numero);
    assert_eq!(resposta["novo_id_documento"], copia.id_documento);
    assert_eq!(copia.id_procedimento, novo.processo.id);
    assert_eq!(copia.numero_processo, novo.processo.numero);
    assert_eq!(copia.tipo, "Despacho");
    assert!(
        origem
            .documentos
            .iter()
            .all(|doc| doc.id_documento != copia.id_documento && doc.numero != copia.numero)
    );
    let [revisao] = copia.revisoes.as_slice() else {
        panic!("esperava a revisão inicial da cópia")
    };
    assert_eq!(revisao.versao.get(), 1);
    assert_eq!(revisao.html_corpo, CONTEUDO_B);
}

#[test]
fn duplicacao_guarda_a_arvore_para_ler_o_corpo_da_copia_na_mesma_sessao() {
    let mut jornadas = Vec::new();
    for reusar_indice in [false, true] {
        let mut args = COMANDO.to_vec();
        args.push("--confirmar");
        if !reusar_indice {
            args.push("__sem_indice");
        }
        let mut associacao_indice = None;
        let (confirmacao, consulta, (escrita, leitura_http), antes, depois) =
            super::executar_em_bancada_com_jornada(
                &args,
                false,
                preparar,
                observar,
                |_, _| {},
                super::OrigemNaBancada {
                    url: super::ORIGEM,
                    corpo_post: None,
                },
                |executar, saida, indice, _| {
                    let recibo = serde_json::from_slice::<Value>(&saida.stdout).ok()?;
                    let numero = recibo["novo_documento"].as_str()?.to_owned();
                    if reusar_indice {
                        associacao_indice = Connection::open(indice).ok().and_then(|banco| {
                            banco
                                .query_row(
                                    "SELECT id_procedimento, id_documento FROM documento WHERE numero_sei=?1",
                                    [recibo["novo_documento"].as_str()?],
                                    |row| Ok((row.get(0)?, row.get(1)?)),
                                )
                                .ok()
                        });
                    }
                    let mut ler = vec!["--json".to_owned(), "documento".to_owned(), numero];
                    if !reusar_indice {
                        ler.push("__sem_indice".to_owned());
                    }
                    Some(executar(
                        &ler.iter().map(String::as_str).collect::<Vec<_>>(),
                    ))
                },
            );
        jornadas.push(JornadaDuplicacao {
            reusar_indice,
            confirmacao,
            consulta,
            escrita,
            leitura_http,
            antes,
            depois,
            associacao_indice,
        });
    }

    let totais: Vec<_> = jornadas
        .iter()
        .flat_map(|jornada| {
            [
                total(Some(&jornada.confirmacao)),
                total(jornada.consulta.as_ref()),
            ]
        })
        .collect();
    let trilhas: Vec<_> = jornadas
        .iter()
        .map(|jornada| {
            format!(
                "{}: confirmação={:?} {:?}; consulta={:?} {:?}",
                if jornada.reusar_indice {
                    "índice"
                } else {
                    "sem índice"
                },
                total(Some(&jornada.confirmacao)),
                jornada.escrita,
                total(jornada.consulta.as_ref()),
                jornada.leitura_http,
            )
        })
        .collect();
    assert_eq!(totais, [Some(7), Some(5), Some(7), Some(2)], "{trilhas:?}");

    let mut leituras = Vec::new();
    for jornada in &jornadas {
        assert!(
            jornada.confirmacao.status.success(),
            "stderr={} {:?}",
            String::from_utf8_lossy(&jornada.confirmacao.stderr),
            jornada.escrita
        );
        let recibo: Value = serde_json::from_slice(&jornada.confirmacao.stdout).unwrap();
        assert_eq!(recibo["confirmado"], true);
        assert_eq!(recibo["nup"], NUP);
        assert_eq!(recibo["id_procedimento"], ID_ORIGEM);
        assert_eq!(recibo["documento"], NUMERO_B);
        assert_eq!(recibo["id_documento"], ID_B);
        assert_eq!(recibo["requisicoes"], jornada.escrita.len());
        let posicao_post = jornada
            .escrita
            .iter()
            .position(|pedido| pedido == "POST procedimento_duplicar 200")
            .unwrap();
        assert_eq!(
            jornada
                .escrita
                .iter()
                .filter(|pedido| pedido.starts_with("POST "))
                .count(),
            1
        );
        assert_eq!(
            &jornada.escrita[..posicao_post],
            [
                "GET procedimento_controlar 200".to_owned(),
                "GET procedimento_trabalhar 200".to_owned(),
                "GET procedimento_visualizar 200".to_owned(),
                "GET procedimento_duplicar 200".to_owned(),
            ]
        );
        assert_eq!(
            &jornada.escrita[posicao_post + 1..],
            [
                "GET procedimento_trabalhar 200".to_owned(),
                "GET procedimento_visualizar 200".to_owned()
            ]
        );

        let consulta = jornada.consulta.as_ref().unwrap();
        assert!(
            consulta.status.success(),
            "stderr={} {:?}",
            String::from_utf8_lossy(&consulta.stderr),
            jornada.leitura_http
        );
        let lido: Value = serde_json::from_slice(&consulta.stdout).unwrap();
        assert_eq!(lido["requisicoes"], jornada.leitura_http.len());
        assert_eq!(lido["documentos"].as_array().unwrap().len(), 1);
        let documento = &lido["documentos"][0];
        assert_eq!(documento["numero"], recibo["novo_documento"]);
        assert_eq!(documento["id_documento"], recibo["novo_id_documento"]);
        assert_eq!(documento["processo"]["nup"], recibo["novo_nup"]);
        assert_eq!(documento["processo"]["id"], recibo["novo_id_procedimento"]);
        assert!(
            documento["texto"]
                .as_str()
                .unwrap()
                .starts_with("Texto atualizado do segundo despacho")
        );
        if jornada.reusar_indice {
            assert_eq!(
                jornada.associacao_indice,
                Some((
                    recibo["novo_id_procedimento"].as_str().unwrap().to_owned(),
                    recibo["novo_id_documento"].as_str().unwrap().to_owned(),
                ))
            );
            assert_eq!(
                jornada.leitura_http,
                [
                    "GET procedimento_visualizar 200".to_owned(),
                    "GET documento_visualizar 200".to_owned(),
                ]
            );
        } else {
            assert_eq!(
                jornada.leitura_http,
                [
                    "GET procedimento_controlar 200".to_owned(),
                    "POST protocolo_pesquisa_rapida 302".to_owned(),
                    "GET procedimento_trabalhar 200".to_owned(),
                    "GET procedimento_visualizar 200".to_owned(),
                    "GET documento_visualizar 200".to_owned(),
                ]
            );
        }
        assert_eq!(jornada.antes.len(), 1);
        assert_eq!(jornada.depois.len(), 2);
        let [origem, novo] = jornada.depois.as_slice() else {
            panic!("esperava origem e nova cópia")
        };
        assert_eq!(jornada.antes.as_slice(), std::slice::from_ref(origem));
        assert_eq!(recibo["novo_nup"], novo.processo.numero);
        assert_eq!(recibo["novo_id_procedimento"], novo.processo.id);
        assert_ne!(novo.processo.numero, origem.processo.numero);
        assert_ne!(novo.processo.id, origem.processo.id);
        let [copia] = novo.documentos.as_slice() else {
            panic!("esperava uma cópia")
        };
        assert_eq!(recibo["novo_documento"], copia.numero);
        assert_eq!(recibo["novo_id_documento"], copia.id_documento);
        assert_eq!(copia.id_procedimento, novo.processo.id);
        assert_eq!(copia.numero_processo, novo.processo.numero);
        assert_eq!(copia.tipo, "Despacho");
        assert!(
            origem
                .documentos
                .iter()
                .all(|doc| doc.id_documento != copia.id_documento && doc.numero != copia.numero)
        );
        let [revisao] = copia.revisoes.as_slice() else {
            panic!("esperava a revisão inicial da cópia")
        };
        assert_eq!(revisao.versao.get(), 1);
        assert_eq!(revisao.html_corpo, CONTEUDO_B);
        leituras.push(lido);
    }
    let documento_sem_indice = &leituras[0]["documentos"][0];
    let documento_com_indice = &leituras[1]["documentos"][0];
    for campo in ["numero", "id_documento", "processo", "texto", "tipo"] {
        assert_eq!(
            documento_sem_indice[campo], documento_com_indice[campo],
            "conteúdo e identidade iguais entre os braços no campo {campo}"
        );
    }
    assert_eq!(jornadas[0].depois, jornadas[1].depois);
}

#[test]
fn previa_aquecida_antes_de_duplicar_mantem_confirmacao_e_releitura() {
    let mut confirmacao = None;
    let (_previa_saida, leitura, (oferta, jornada), antes, depois) =
        super::executar_em_bancada_com_jornada(
            COMANDO,
            false,
            preparar,
            observar,
            |_, _| {},
            super::OrigemNaBancada {
                url: super::ORIGEM,
                corpo_post: None,
            },
            |executar, saida, _indice, _trilha| {
                assert!(saida.status.success());
                let previa: Value = serde_json::from_slice(&saida.stdout).ok()?;
                let mut args = COMANDO.to_vec();
                args.push("--confirmar");
                let confirmada = executar(&args);
                let recibo: Value = serde_json::from_slice(&confirmada.stdout).ok()?;
                let ler = vec!["--json", "documento", recibo["novo_documento"].as_str()?];
                let leitura = executar(&ler);
                confirmacao = Some((confirmada, recibo, previa));
                Some(leitura)
            },
        );

    let (confirmada, recibo, _previa_recibo) = confirmacao.expect("confirmação após a prévia");
    assert!(confirmada.status.success());
    assert_eq!(recibo["confirmado"], true);
    assert!(leitura.as_ref().is_some_and(|o| o.status.success()));
    let lido: Value = serde_json::from_slice(&leitura.unwrap().stdout).unwrap();
    let recibo_leitura = |saida: &Output| -> u64 {
        serde_json::from_slice::<Value>(&saida.stdout).unwrap()["requisicoes"]
            .as_u64()
            .unwrap()
    };
    let confirmadas: u64 = recibo["requisicoes"].as_u64().unwrap();
    let requisicoes_leitura = lido["requisicoes"].as_u64().unwrap();
    assert_eq!(recibo_leitura(&confirmada), confirmadas);
    let (escrita, leitura_http) = jornada.split_at(confirmadas as usize);
    assert_eq!(leitura_http.len(), requisicoes_leitura as usize);
    assert_eq!((oferta.len(), escrita.len(), leitura_http.len()), (4, 6, 2));
    assert_eq!(
        oferta,
        [
            "GET procedimento_controlar 200",
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
            "GET procedimento_duplicar 200",
        ]
    );
    assert_eq!(
        escrita,
        [
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
            "GET procedimento_duplicar 200",
            "POST procedimento_duplicar 200",
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
        ]
    );
    assert_eq!(
        leitura_http,
        [
            "GET procedimento_visualizar 200",
            "GET documento_visualizar 200",
        ]
    );
    assert_eq!(lido["documentos"].as_array().unwrap().len(), 1);
    let documento = &lido["documentos"][0];
    assert_eq!(documento["numero"], recibo["novo_documento"]);
    assert_eq!(documento["id_documento"], recibo["novo_id_documento"]);
    assert_eq!(documento["processo"]["nup"], recibo["novo_nup"]);
    assert_eq!(documento["processo"]["id"], recibo["novo_id_procedimento"]);
    assert!(
        documento["texto"]
            .as_str()
            .unwrap()
            .starts_with("Texto atualizado do segundo despacho")
    );
    let [origem] = antes.as_slice() else {
        panic!("esperava só o processo de origem antes da duplicação")
    };
    let [origem_depois, novo] = depois.as_slice() else {
        panic!("esperava origem e cópia após a confirmação")
    };
    assert_eq!(origem, origem_depois);
    assert_eq!(novo.processo.numero, recibo["novo_nup"]);
    assert_eq!(novo.processo.id, recibo["novo_id_procedimento"]);
    let [copia] = novo.documentos.as_slice() else {
        panic!("esperava o documento copiado")
    };
    assert_eq!(copia.numero, recibo["novo_documento"]);
    assert_eq!(copia.id_documento, recibo["novo_id_documento"]);
    assert_eq!(copia.id_procedimento, novo.processo.id);
    assert_eq!(copia.numero_processo, novo.processo.numero);
    assert_eq!(copia.revisoes[0].html_corpo, CONTEUDO_B);
    println!(
        "prévia={:?} confirmação={:?} leitura={:?}",
        oferta, escrita, leitura_http
    );
}
