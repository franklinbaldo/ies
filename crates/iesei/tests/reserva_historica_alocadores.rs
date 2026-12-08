//! Reservas históricas cruzadas no SQLite descartável, sem oferta Web nova.
use iesei::banco_cassettes::iniciar;
use iesei::documento_versoes::ids_da_pesquisa_por_numero;
use iesei::documentos_simulados as docs;
use iesei::instalacao::Instalacao;
use iesei::pdf_externo as pdf;
use rusqlite::{Connection, params};

fn preparar() -> (Connection, Instalacao) {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    banco.pragma_update(None, "foreign_keys", true).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let processo = docs::Processo {
        id: "10".into(),
        nup: "00001.000001/2026-01".into(),
        unidade: "U".into(),
    };
    for cena in ["alvo", "vizinho"] {
        pdf::semear(
            &banco,
            &origem,
            cena,
            &processo,
            &pdf::TipoExterno {
                id: "292".into(),
                nome: "Anexo".into(),
                limite_bytes: 1024,
            },
        )
        .unwrap();
        docs::registrar_tipo(
            &banco,
            &origem,
            cena,
            "10",
            &docs::Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
    }
    (banco, origem)
}

// Projeção de uma identidade importada e depois retirada, sem simular oferta
// de exclusão de uma cópia ou de PDF na interface.
fn retirar(banco: &Connection, origem: &Instalacao, cena: &str, id: &str, numero: &str) {
    banco
        .execute(
            "INSERT INTO documento_simulado
             (origem, cenario, id_documento, id_procedimento, numero_processo, numero, tipo)
             VALUES (?1, ?2, ?3, '10', '00001.000001/2026-01', ?4, 'Despacho')",
            params![origem.url_base(), cena, id, numero],
        )
        .unwrap();
    assert_eq!(
        banco
            .execute(
                "DELETE FROM documento_simulado
                 WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
                params![origem.url_base(), cena, id],
            )
            .unwrap(),
        1
    );
}

#[test]
fn criacao_nativa_salta_id_e_numero_retirados_independentemente() {
    let (banco, origem) = preparar();
    retirar(&banco, &origem, "alvo", "1", "900");
    retirar(&banco, &origem, "alvo", "90", "0001000002");
    retirar(&banco, &origem, "vizinho", "3", "1000003");

    let criado = docs::criar(&banco, &origem, "alvo", "10", "291", "Novo").unwrap();
    assert_eq!(criado.id, 3);
    assert_eq!(criado.numero_sei, "1000003");
    assert_eq!(
        ids_da_pesquisa_por_numero(&banco, &origem, "alvo", "1000003").unwrap(),
        ["3"]
    );
    for antigo in ["900", "1000002"] {
        assert!(
            ids_da_pesquisa_por_numero(&banco, &origem, "alvo", antigo)
                .unwrap()
                .is_empty()
        );
    }
    assert!(
        ids_da_pesquisa_por_numero(&banco, &origem, "vizinho", "1000003")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn cadastro_pdf_salta_id_publico_e_numero_retirados_independentemente() {
    let (banco, origem) = preparar();
    retirar(&banco, &origem, "alvo", "8000000000001", "900");
    retirar(&banco, &origem, "alvo", "90", "00050000002");
    retirar(&banco, &origem, "vizinho", "8000000000003", "050000003");

    let bytes = b"%PDF-1.4\nNovo";
    let upload = pdf::receber_conteudo(&banco, &origem, "alvo", "10", "novo.pdf", bytes).unwrap();
    let criado = pdf::cadastrar(&banco, &origem, "alvo", "10", "292", upload.id).unwrap();
    assert_eq!(criado.id, 3);
    assert_eq!(criado.numero_sei, "050000003");
    assert_eq!(
        ids_da_pesquisa_por_numero(&banco, &origem, "alvo", "50000003").unwrap(),
        [criado.id_publico()]
    );
    assert_eq!(
        pdf::conteudo_do_anexo(&banco, &origem, "alvo", &criado.id.to_string())
            .unwrap()
            .as_deref(),
        Some(bytes.as_slice())
    );
    for antigo in ["900", "50000002"] {
        assert!(
            ids_da_pesquisa_por_numero(&banco, &origem, "alvo", antigo)
                .unwrap()
                .is_empty()
        );
    }
    assert!(
        pdf::processo_do_documento_publico(&banco, &origem, "vizinho", &criado.id_publico())
            .unwrap()
            .is_none()
    );
}
