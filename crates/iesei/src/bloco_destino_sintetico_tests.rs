//! WIP: testes focais do mutador de fixture, ainda não compilados.
//! Módulo filho: o DDL já integra ESQUEMA, inicializado uma única vez.
use super::*;
use crate::{
    bloco_detalhe::{Detalhe, Item},
    blocos::{Linha, Pagina, Tipo},
};
use rusqlite::types::Value;

const NUMERO: &str = "2195";

fn destino(id: &str, nome: &str) -> Destino {
    Destino {
        id: id.into(),
        nome: nome.into(),
    }
}

fn semear(db: &mut Connection, origem: &Instalacao, cenario: &str) {
    blocos::guardar(
        db,
        origem,
        cenario,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![Linha {
                numero: NUMERO.into(),
                estado: "Gerado".into(),
                descricao: "\n  Descrição  \n".into(),
            }],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        db,
        origem,
        cenario,
        &Detalhe {
            numero: NUMERO.into(),
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: "0000.01/2026-01".into(),
                documento: Some("100001".into()),
                tipo: Some("Despacho".into()),
                anotacoes: "Revisão  inicial".into(),
            }],
        },
    )
    .unwrap();
    db.execute(
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES(?1,?2,'assinatura',?3,'42')",
        params![origem.url_base(), cenario, NUMERO],
    )
    .unwrap();
    for (pos, id, nome) in [(0, "007", "  Anterior &\u{a0}B  "), (2, "9", "Outra")] {
        db.execute(
            "INSERT INTO sim_bloco_destino_sintetico VALUES(?1,?2,'assinatura',?3,?4,?5,?6)",
            params![origem.url_base(), cenario, NUMERO, pos, id, nome],
        )
        .unwrap();
    }
}

fn banco() -> (Connection, Instalacao) {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    crate::banco_cassettes::iniciar(&db).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    semear(&mut db, &origem, "teste");
    semear(&mut db, &origem, "vizinho");
    (db, origem)
}

// Oráculo independente: todas as colunas, inclusive posição e metadados.
// Não reutilizar leitor/validador da mutação.
fn foto(db: &Connection, tabelas: &[&str]) -> Vec<Vec<Vec<Value>>> {
    tabelas
        .iter()
        .map(|tabela| {
            let mut stmt = db
                .prepare(&format!(
                    "SELECT * FROM {tabela} ORDER BY origem,cenario,tipo,4,5"
                ))
                .unwrap();
            let n = stmt.column_count();
            stmt.query_map([], |row| (0..n).map(|i| row.get::<_, Value>(i)).collect())
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        })
        .collect()
}

const AUX: &[&str] = &[
    "sim_bloco_pagina",
    "sim_bloco_linha",
    "sim_bloco_detalhe",
    "sim_bloco_item",
    "sim_bloco_cadastro_sintetico",
];
const DESTINOS: &[&str] = &["sim_bloco_destino_sintetico"];

fn enviado(mut cadastro: Cadastro, d: &Destino) -> Cadastro {
    cadastro.descricao = cadastro.descricao.replace('\n', "\r\n");
    cadastro.destinos.push(d.clone());
    cadastro
}

#[test]
fn formulario_obsoleto_preserva_a_e_lacuna_de_posicao() {
    let (db, origem) = banco();
    let anterior = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    let aux_antes = foto(&db, AUX);
    let destinos_antes = foto(&db, DESTINOS);
    let a = destino("7", "Destino A");
    let b = destino("8", "Destino B");
    assert_eq!(
        confirmar(
            &db,
            &origem,
            "teste",
            NUMERO,
            &enviado(anterior.clone(), &a),
            &a
        )
        .unwrap(),
        Confirmacao::Acrescentado
    );
    let mut esperado = destinos_antes;
    // A ordenação SQL tem cenario 'teste' antes de 'vizinho'.
    esperado[0].insert(
        2,
        vec![
            Value::Text(ORIGEM.into()),
            Value::Text("teste".into()),
            Value::Text("assinatura".into()),
            Value::Text(NUMERO.into()),
            Value::Integer(3),
            Value::Text("7".into()),
            Value::Text("Destino A".into()),
        ],
    );
    assert_eq!(foto(&db, DESTINOS), esperado);
    assert_eq!(foto(&db, AUX), aux_antes);
    let delta = db.total_changes();
    assert_eq!(
        confirmar(&db, &origem, "teste", NUMERO, &enviado(anterior, &b), &b).unwrap(),
        Confirmacao::FormularioObsoleto
    );
    assert_eq!(db.total_changes(), delta);
    assert_eq!(foto(&db, DESTINOS), esperado);
    assert_eq!(foto(&db, AUX), aux_antes);
}

#[test]
fn prefixo_alterado_duplicata_candidato_divergente_e_fk_off_nao_gravam() {
    let (db, origem) = banco();
    let anterior = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    let a = destino("7", "Destino A");
    let antes = foto(&db, DESTINOS);
    let aux_antes = foto(&db, AUX);
    let delta = db.total_changes();
    let mut renomeado = enviado(anterior.clone(), &a);
    // Mutante: a projeção pública aparada não é um snapshot de escrita.
    assert_eq!(anterior.destinos[0].nome, "  Anterior &\u{a0}B  ");
    renomeado.destinos[0].nome = anterior.destinos[0].nome.trim().to_owned();
    assert_eq!(
        confirmar(&db, &origem, "teste", NUMERO, &renomeado, &a).unwrap(),
        Confirmacao::FormularioObsoleto
    );
    let duplicado = destino("007", "Outro rótulo");
    assert_eq!(
        confirmar(
            &db,
            &origem,
            "teste",
            NUMERO,
            &enviado(anterior.clone(), &duplicado),
            &duplicado
        )
        .unwrap(),
        Confirmacao::DestinoInvalido
    );
    assert_eq!(
        confirmar(
            &db,
            &origem,
            "teste",
            NUMERO,
            &enviado(anterior.clone(), &a),
            &destino("8", "Destino B")
        )
        .unwrap(),
        Confirmacao::DestinoInvalido
    );
    db.execute_batch("PRAGMA foreign_keys=OFF;").unwrap();
    assert_eq!(
        confirmar(&db, &origem, "teste", NUMERO, &enviado(anterior, &a), &a).unwrap(),
        Confirmacao::CadastroIndisponivel
    );
    assert_eq!(db.total_changes(), delta);
    assert_eq!(foto(&db, DESTINOS), antes);
    assert_eq!(foto(&db, AUX), aux_antes);
}

#[test]
fn formulario_anterior_a_mudanca_de_estado_nao_acrescenta_destino() {
    let (db, origem) = banco();
    let anterior = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    let novo = destino("7", "Destino novo");
    let pedido = enviado(anterior.clone(), &novo);
    let destinos = foto(&db, DESTINOS);
    for estado in ["Disponibilizado", "Retornado", "Recebido", "Concluído"] {
        assert_eq!(
            db.execute(
                "UPDATE sim_bloco_linha SET estado=?1 WHERE cenario='teste' AND numero=?2",
                params![estado, NUMERO],
            )
            .unwrap(),
            1
        );
        let aux = foto(&db, AUX);
        let delta = db.total_changes();
        // GET conserva a fotografia mesmo quando a escrita está vedada.
        assert_eq!(
            ler(&db, &origem, "teste", NUMERO).unwrap(),
            Some(anterior.clone())
        );
        assert_eq!(
            confirmar(&db, &origem, "teste", NUMERO, &pedido, &novo).unwrap(),
            Confirmacao::EstadoNaoGerado
        );
        assert_eq!(db.total_changes(), delta);
        assert_eq!(foto(&db, DESTINOS), destinos);
        assert_eq!(foto(&db, AUX), aux);
    }
    assert_eq!(
        db.execute(
            "UPDATE sim_bloco_linha SET estado='Gerado' WHERE cenario='teste' AND numero=?1",
            [NUMERO],
        )
        .unwrap(),
        1
    );
    let fresco = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    let aux = foto(&db, AUX);
    assert_eq!(
        confirmar(
            &db,
            &origem,
            "teste",
            NUMERO,
            &enviado(fresco, &novo),
            &novo
        )
        .unwrap(),
        Confirmacao::Acrescentado
    );
    assert_eq!(foto(&db, AUX), aux);
    assert_eq!(
        ler(&db, &origem, "vizinho", NUMERO).unwrap(),
        Some(anterior)
    );
}

#[test]
fn alterar_descricao_com_ou_sem_novo_destino() {
    let (db, origem) = banco();
    let mut pedido = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    pedido.descricao = "  Nova descrição\r\nLinha 2  ".into();
    assert_eq!(
        confirmar_alteracao(&db, &origem, "teste", NUMERO, &pedido, None).unwrap(),
        Confirmacao::Acrescentado
    );
    let apos = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    assert_eq!(apos.descricao, "  Nova descrição\nLinha 2  ");
    assert_eq!(apos.destinos, pedido.destinos);
    assert_eq!(
        confirmar_alteracao(&db, &origem, "teste", NUMERO, &apos, None).unwrap(),
        Confirmacao::FormularioObsoleto
    );
    let novo = destino("7", "Destino A");
    let mut com_destino = apos.clone();
    com_destino.descricao = "Final".into();
    com_destino.destinos.push(novo.clone());
    assert_eq!(
        confirmar_alteracao(&db, &origem, "teste", NUMERO, &com_destino, Some(&novo)).unwrap(),
        Confirmacao::Acrescentado
    );
    let final_lido = ler(&db, &origem, "teste", NUMERO).unwrap().unwrap();
    assert_eq!(final_lido.descricao, "Final");
    assert_eq!(final_lido.destinos.last(), Some(&novo));
}
