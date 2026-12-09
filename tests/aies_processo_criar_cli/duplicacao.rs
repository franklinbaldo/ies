//! Executa a duplicação seletiva no binário real e confere o efeito SQLite.
use super::{CENARIO, envio, executar_em_bancada};
use iesei::{
    documento_versoes::{self, DocumentoSimulado, Revisao},
    instalacao::Instalacao,
    processos::{self, ProcessoSimulado},
};
use rusqlite::Connection;
use serde_json::Value;
use std::num::NonZeroU32;

const NUP: &str = envio::NUP;
const ID_ORIGEM: &str = "10";
const ID_A: &str = "70001";
const ID_B: &str = "70002";
const NUMERO_A: &str = "0098001";
const NUMERO_B: &str = "0098002";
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

fn preparar() -> (Connection, Instalacao) {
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
fn duplicacao_guarda_a_arvore_para_abrir_a_copia_na_mesma_sessao() {
    let mut leituras = Vec::new();
    let mut copias = Vec::new();
    for reusar in [false, true] {
        let mut args = COMANDO.to_vec();
        args.push("--confirmar");
        if !reusar {
            args.push("__sem_indice");
        }
        let (confirmado, leitura, (escrita, leitura_http), antes, depois) =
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
                    assert!(saida.status.success(), "{saida:?}");
                    let recibo: Value = serde_json::from_slice(&saida.stdout).unwrap();
                    let nup = recibo["novo_nup"].as_str().unwrap();
                    if reusar {
                        let banco = Connection::open(indice).unwrap();
                        let associado: (String, String) = banco.query_row(
                            "SELECT id_procedimento, id_documento FROM documento WHERE numero_sei=?1",
                            [recibo["novo_documento"].as_str().unwrap()],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        ).unwrap();
                        assert_eq!(associado.0, recibo["novo_id_procedimento"]);
                        assert_eq!(associado.1, recibo["novo_id_documento"]);
                    }
                    let mut ler = vec![
                        "--json",
                        "processo",
                        nup,
                        "--sem-andamentos",
                        "--sem-marcadores",
                        "--sem-propriedades",
                    ];
                    if !reusar {
                        ler.push("__sem_indice");
                    }
                    Some(executar(&ler))
                },
            );
        let recibo: Value = serde_json::from_slice(&confirmado.stdout).unwrap();
        let leitura = leitura.unwrap();
        assert!(leitura.status.success(), "{leitura:?}; {leitura_http:?}");
        let lido: Value = serde_json::from_slice(&leitura.stdout).unwrap();
        assert_eq!(lido["numero"], recibo["novo_nup"]);
        assert_eq!(lido["id_procedimento"], recibo["novo_id_procedimento"]);
        assert_eq!(lido["requisicoes"], leitura_http.len());
        assert_eq!(
            escrita
                .iter()
                .filter(|p| *p == "POST procedimento_duplicar 200")
                .count(),
            1
        );
        assert!(escrita.ends_with(&[
            "GET procedimento_trabalhar 200".to_owned(),
            "GET procedimento_visualizar 200".to_owned(),
        ]));
        assert_eq!(antes.len(), 1);
        assert_eq!(depois.len(), 2);
        if reusar {
            assert_eq!(leitura_http, ["GET procedimento_visualizar 200"]);
        } else {
            assert!(leitura_http.len() > 1, "{leitura_http:?}");
        }
        leituras.push(lido);
        copias.push(depois);
    }
    for campo in ["numero", "id_procedimento", "tipo"] {
        assert_eq!(leituras[0][campo], leituras[1][campo]);
    }
    assert_eq!(leituras[0]["documentos"], leituras[1]["documentos"]);
    assert_eq!(copias[0], copias[1]);
}
