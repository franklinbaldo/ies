//! Reimportação de versões não pode recuperar identidades retiradas.
use iesei::banco_cassettes::iniciar;
use iesei::documento_versoes as versoes;
use iesei::documentos_simulados as docs;
use iesei::instalacao::Instalacao;
use iesei::processos;
use rusqlite::Connection;
use std::num::NonZeroU32;

#[test]
fn reimportacao_recusa_id_numero_e_atualizacao_separadamente() {
    let mut banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    banco.pragma_update(None, "foreign_keys", true).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let cena = "reimportacao-reserva";
    let nup = "00001.000001/2026-01";
    processos::guardar(
        &mut banco,
        &origem,
        cena,
        &processos::ProcessoSimulado {
            id: "10".into(),
            numero: nup.into(),
            unidade_origem: "U".into(),
            aberto_em: vec!["U".into()],
            anotacao_origem: None,
            destinos: vec![],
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
    let a = docs::criar(&banco, &origem, cena, "10", "291", "A").unwrap();
    let b = docs::criar(&banco, &origem, cena, "10", "291", "B").unwrap();
    let original = versoes::DocumentoSimulado {
        instalacao: origem.clone(),
        id_documento: a.id.to_string(),
        id_procedimento: "10".into(),
        numero_processo: nup.into(),
        numero: a.numero_sei.clone(),
        tipo: a.tipo.clone(),
        revisoes: vec![versoes::Revisao {
            versao: NonZeroU32::MIN,
            usuario: "U".into(),
            unidade: "U".into(),
            modificacao: "08/12/2026".into(),
            html_corpo: "<p>A</p>".into(),
        }],
    };
    versoes::guardar(&mut banco, cena, &original).unwrap();
    assert!(docs::exclusao::aplicar(&banco, &origem, cena, "10", &b.id.to_string()).unwrap());

    let numero_retirado = format!("000{}", b.numero_sei);
    let candidatos = [
        (b.id.to_string(), "9999999".to_owned()),
        ("90".to_owned(), numero_retirado.clone()),
        (a.id.to_string(), numero_retirado),
    ];
    for (id, numero) in candidatos {
        let mut candidato = original.clone();
        candidato.id_documento = id;
        candidato.numero = numero;
        candidato.revisoes[0].html_corpo = "<p>B</p>".into();
        let erro = versoes::guardar(&mut banco, cena, &candidato).unwrap_err();
        assert!(matches!(erro, versoes::ErroDocumentoVersoes::Sqlite(_)));
        assert_eq!(
            versoes::ler(&banco, &origem, cena, &original.id_documento).unwrap(),
            Some(original.clone())
        );
        assert!(
            versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, &b.numero_sei)
                .unwrap()
                .is_empty()
        );
        assert!(
            versoes::ler(&banco, &origem, cena, "90")
                .unwrap()
                .is_none()
        );
        assert!(
            versoes::ler(&banco, &origem, cena, &b.id.to_string())
                .unwrap()
                .is_none()
        );
    }

    // Uma atualização legítima de conteúdo e uma identidade em outro cenário
    // continuam permitidas, sem apagar a reserva original.
    let mut atual = original;
    atual.revisoes[0].html_corpo = "<p>C</p>".into();
    versoes::guardar(&mut banco, cena, &atual).unwrap();
    assert_eq!(
        versoes::ler(&banco, &origem, cena, &atual.id_documento).unwrap(),
        Some(atual.clone())
    );
    atual.id_documento = b.id.to_string();
    atual.numero = b.numero_sei;
    versoes::guardar(&mut banco, "vizinho", &atual).unwrap();
    assert_eq!(
        versoes::ler(&banco, &origem, "vizinho", &atual.id_documento).unwrap(),
        Some(atual)
    );
    let retirados: i64 = banco
        .query_row("SELECT COUNT(*) FROM documento_excluido", [], |r| r.get(0))
        .unwrap();
    assert_eq!(retirados, 1);
}
