use super::{Caso, ORIGEM};
use rusqlite::Connection;
fn semear_detalhes(db: &mut Connection, instalacao: &iesei::instalacao::Instalacao) {
    use iesei::{bloco_detalhe, blocos};
    for (numero, itens) in [
        (
            "2195",
            vec![
                ("100001", "0000.01/2026-01", "Revisão  inicial", "Despacho"),
                ("100002", "0000.02/2026-02", "", "Ofício"),
            ],
        ),
        (
            "9999",
            vec![("100003", "0000.03/2026-03", "Isolado", "Ofício")],
        ),
    ] {
        bloco_detalhe::guardar(
            db,
            instalacao,
            "destino",
            &bloco_detalhe::Detalhe {
                numero: numero.into(),
                tipo: blocos::Tipo::Assinatura,
                total: itens.len(),
                faixa: Some((1, itens.len())),
                itens: itens
                    .into_iter()
                    .map(|(doc, proc, anot, tipo)| bloco_detalhe::Item {
                        documento: Some(doc.into()),
                        processo: proc.into(),
                        anotacoes: anot.into(),
                        tipo: Some(tipo.into()),
                    })
                    .collect(),
            },
        )
        .unwrap();
    }
}

// A migração deve entrar em banco_cassettes::ESQUEMA no ordinal coordenado.
pub(super) fn banco(caso: Caso) -> (Connection, iesei::instalacao::Instalacao) {
    use iesei::observacao::{TabelaObservada, UnidadeExibida};
    use iesei::{banco_cassettes, blocos};
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    banco_cassettes::iniciar(&db).unwrap();
    let instalacao = iesei::instalacao::Instalacao::interpretar(ORIGEM).unwrap();
    let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
    banco_cassettes::guardar(
        &mut db,
        "destino",
        &banco_cassettes::ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("ORIGEM").unwrap(),
            recebidos: vazia.clone(),
            gerados: vazia,
        },
    )
    .unwrap();
    blocos::guardar(
        &mut db,
        &instalacao,
        "destino",
        &blocos::Pagina {
            tipo: blocos::Tipo::Assinatura,
            total: 2,
            faixa: Some((1, 2)),
            linhas: vec![
                blocos::Linha {
                    numero: "2195".into(),
                    estado: "Gerado".into(),
                    descricao: "\n  Descrição  com\nespaços  ".into(),
                },
                blocos::Linha {
                    numero: "9999".into(),
                    estado: "Gerado".into(),
                    descricao: "Isolado".into(),
                },
            ],
        },
    )
    .unwrap();
    semear_detalhes(&mut db, &instalacao);
    for (numero, grupo) in [("2195", "42"), ("9999", "99")] {
        db.execute(
            "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,'destino','assinatura',?2,?3)",
            rusqlite::params![ORIGEM, numero, grupo],
        )
        .unwrap();
    }
    for (numero, pos, id, nome) in [
        ("2195", 1, "007", "  Anterior &\u{a0}B  "),
        ("2195", 2, "9", "Outra"),
        ("9999", 1, "7", "Isolada"),
    ] {
        db.execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,'destino','assinatura',?2,?3,?4,?5)",
            rusqlite::params![ORIGEM, numero, pos, id, nome],
        )
        .unwrap();
    }

    for (numero, unidade) in [("2195", "ORIGEM"), ("9999", "OUTRA")] {
        db.execute(
            "INSERT INTO sim_bloco_geradora_sintetica VALUES(?1,'destino','assinatura',?2,?3)",
            rusqlite::params![ORIGEM, numero, unidade],
        )
        .unwrap();
    }
    if caso == Caso::AmbiguidadeLexical {
        for (pos, id) in [(2, "007"), (3, "7")] {
            assert_eq!(db.execute("INSERT INTO sim_bloco_linha (origem,cenario,tipo,pagina,posicao,numero,estado,descricao) VALUES(?1,'destino','assinatura',1,?2,?3,'Gerado','Ambíguo')",rusqlite::params![ORIGEM,pos,id]).unwrap(),1);
        }
        assert_eq!(db.execute("UPDATE sim_bloco_pagina SET total=4,fim=4 WHERE origem=?1 AND cenario='destino' AND tipo='assinatura' AND pagina=1",[ORIGEM]).unwrap(),1);
    }
    (db, instalacao)
}
