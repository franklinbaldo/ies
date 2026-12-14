use super::{CENARIO, ORIGEM, executar};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::instalacao::Instalacao;
use iesei::observacao::{FaixaObservada, TabelaObservada, UnidadeExibida};
use iesei::processos::{self, ProcessoSimulado};
use rusqlite::Connection;
use serde_json::Value;
use std::num::NonZeroU32;

const NUP: &str = "00001.000001/2026-01";
const DOC: &str = "0000042";

fn banco_com_processo_e_documento() -> (Connection, Instalacao) {
    let db = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let mut db = db;
    banco_cassettes::guardar(
        &mut db,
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
    documento_versoes::guardar(
        &mut db,
        CENARIO,
        &DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: "42".into(),
            id_procedimento: "10".into(),
            numero_processo: NUP.into(),
            numero: DOC.into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "TESTE".into(),
                unidade: "TESTE".into(),
                modificacao: "14/12/2026".into(),
                html_corpo: "<p>Corpo</p>".into(),
            }],
        },
    )
    .unwrap();
    (db, origem)
}

#[test]
fn ciclo_completo_grupos_e_favoritos_processo_e_documento() {
    let (db, origem) = banco_com_processo_e_documento();
    let (saidas, trilha) = executar(
        db,
        origem,
        &[
            &["grupo-favorito", "listar", "--json"],
            &[
                "grupo-favorito",
                "criar",
                "--nome",
                "Prioritarios",
                "--json",
            ],
            &[
                "grupo-favorito",
                "criar",
                "--nome",
                "Prioritarios",
                "--confirmar",
                "--json",
            ],
            &["unidade", "listar-grupos-favorito", "--json"],
            &[
                "grupo-favorito",
                "alterar",
                "1",
                "--nome",
                "Triagem",
                "--json",
            ],
            &[
                "grupo-favorito",
                "alterar",
                "1",
                "--nome",
                "Triagem",
                "--confirmar",
                "--json",
            ],
            &[
                "processo",
                "favoritar",
                NUP,
                "--grupo",
                "Triagem",
                "--descricao",
                "Processo importante",
                "--json",
            ],
            &[
                "processo",
                "favoritar",
                NUP,
                "--grupo",
                "Triagem",
                "--descricao",
                "Processo importante",
                "--confirmar",
                "--json",
            ],
            &[
                "documento",
                "favoritar",
                DOC,
                "--descricao",
                "Despacho base",
                "--json",
            ],
            &[
                "documento",
                "favoritar",
                DOC,
                "--descricao",
                "Despacho base",
                "--confirmar",
                "--json",
            ],
            &["favorito", "listar", "--json"],
            &[
                "favorito",
                "alterar",
                "1",
                "--descricao",
                "Processo revisado",
                "--sem-grupo",
                "--confirmar",
                "--json",
            ],
            &["favorito", "excluir", "2", "--json"],
            &["favorito", "excluir", "2", "--confirmar", "--json"],
            &["favorito", "excluir", "1", "--confirmar", "--json"],
            &["grupo-favorito", "excluir", "1", "--json"],
            &["grupo-favorito", "excluir", "1", "--confirmar", "--json"],
            &["grupo-favorito", "listar", "--json"],
        ],
    );
    for (i, s) in saidas.iter().enumerate() {
        assert!(
            s.status.success(),
            "cmd {i} falhou: stdout={} stderr={}",
            String::from_utf8_lossy(&s.stdout),
            String::from_utf8_lossy(&s.stderr)
        );
    }

    let inicial: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(inicial["total_declarado"], 0);

    let previa_g: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(previa_g["confirmado"], false);

    let criado_g: Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    assert_eq!(criado_g["confirmado"], true);
    assert_eq!(criado_g["id"], "1");
    assert_eq!(criado_g["nome"], "Prioritarios");

    let un_grupos: Value = serde_json::from_slice(&saidas[3].stdout).unwrap();
    assert_eq!(un_grupos["itens"][0]["nome"], "Prioritarios");

    let previa_alt_g: Value = serde_json::from_slice(&saidas[4].stdout).unwrap();
    assert_eq!(previa_alt_g["nome_anterior"], "Prioritarios");
    assert_eq!(previa_alt_g["confirmado"], false);

    let alt_g: Value = serde_json::from_slice(&saidas[5].stdout).unwrap();
    assert_eq!(alt_g["nome"], "Triagem");
    assert_eq!(alt_g["confirmado"], true);

    let prev_proc: Value = serde_json::from_slice(&saidas[6].stdout).unwrap();
    assert_eq!(prev_proc["grupo"], "Triagem");
    assert_eq!(prev_proc["confirmado"], false);

    let conf_proc: Value = serde_json::from_slice(&saidas[7].stdout).unwrap();
    assert_eq!(conf_proc["id_favorito"], "1");
    assert_eq!(conf_proc["grupo"], "Triagem");
    assert_eq!(conf_proc["confirmado"], true);

    let prev_doc: Value = serde_json::from_slice(&saidas[8].stdout).unwrap();
    assert_eq!(prev_doc["documento"], DOC);
    assert_eq!(prev_doc["confirmado"], false);

    let conf_doc: Value = serde_json::from_slice(&saidas[9].stdout).unwrap();
    assert_eq!(conf_doc["id_favorito"], "2");
    assert_eq!(conf_doc["descricao"], "Despacho base");
    assert_eq!(conf_doc["confirmado"], true);

    let lista_fav: Value = serde_json::from_slice(&saidas[10].stdout).unwrap();
    assert_eq!(lista_fav["total_declarado"], 2);

    let alt_fav: Value = serde_json::from_slice(&saidas[11].stdout).unwrap();
    assert_eq!(alt_fav["grupo_anterior"], "Triagem");
    assert_eq!(alt_fav["grupo"], "");
    assert_eq!(alt_fav["descricao"], "Processo revisado");
    assert_eq!(alt_fav["confirmado"], true);

    let prev_exc_fav: Value = serde_json::from_slice(&saidas[12].stdout).unwrap();
    assert_eq!(prev_exc_fav["confirmado"], false);
    let conf_exc_fav2: Value = serde_json::from_slice(&saidas[13].stdout).unwrap();
    assert_eq!(conf_exc_fav2["confirmado"], true);
    let conf_exc_fav1: Value = serde_json::from_slice(&saidas[14].stdout).unwrap();
    assert_eq!(conf_exc_fav1["confirmado"], true);

    let prev_exc_g: Value = serde_json::from_slice(&saidas[15].stdout).unwrap();
    assert_eq!(prev_exc_g["confirmado"], false);
    let conf_exc_g: Value = serde_json::from_slice(&saidas[16].stdout).unwrap();
    assert_eq!(conf_exc_g["confirmado"], true);

    let final_g: Value = serde_json::from_slice(&saidas[17].stdout).unwrap();
    assert_eq!(final_g["total_declarado"], 0);

    assert_eq!(
        trilha
            .iter()
            .filter(|e| *e == "POST grupo_protocolo_modelo_cadastrar")
            .count(),
        1
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|e| *e == "POST protocolo_modelo_cadastrar")
            .count(),
        2
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|e| *e == "POST protocolo_modelo_alterar")
            .count(),
        1
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|e| *e == "POST protocolo_modelo_excluir")
            .count(),
        2
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|e| *e == "POST grupo_protocolo_modelo_excluir")
            .count(),
        1
    );
}
