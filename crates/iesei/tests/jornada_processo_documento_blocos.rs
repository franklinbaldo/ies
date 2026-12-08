//! Jornada sintética de estado compartilhado, sem CLI, HTTP ou replay original.
use iesei::{
    banco_cassettes::iniciar, bloco_detalhe as bd, blocos, criacao_processo as cp,
    documentos_simulados as ds, instalacao::Instalacao, processo_excluido as pe,
};
use rusqlite::{Connection, params};

#[test]
fn processo_documento_e_dois_blocos_preservam_identidades_ate_exclusao() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
    iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let c = "jornada-processo-documento-blocos";
    let unidade = "U1";
    let tipo = cp::TipoDeProcesso {
        id: "17".into(),
        nome: "Tipo sintético".into(),
        id_assunto: "01".into(),
        assunto: "Assunto sintético".into(),
    };
    cp::registrar(&banco, &origem, c, &tipo).unwrap();
    let p = cp::criar(&banco, &origem, c, &tipo.id, "Alvo", unidade).unwrap();
    let vizinho = cp::criar(&banco, &origem, c, &tipo.id, "Vizinho", unidade).unwrap();
    let id = p.id_procedimento.as_str();
    let outro = vizinho.id_procedimento.as_str();
    assert_ne!(id, outro);
    assert_ne!(p.nup, vizinho.nup);
    let serie = ds::Tipo {
        id: "291".into(),
        nome: "Despacho".into(),
    };
    for processo in [&p, &vizinho] {
        let alvo = processo.id_procedimento.as_str();
        assert_eq!(
            ds::ids_por_nup(&banco, &origem, c, &processo.nup).unwrap(),
            [alvo]
        );
        ds::conferir_abertura(&banco, &origem, c, alvo).unwrap();
        assert!(ds::tipos(&banco, &origem, c, alvo).unwrap().is_empty());
        assert!(matches!(
            ds::criar(&banco, &origem, c, alvo, &serie.id, "Sem oferta"),
            Err(ds::ErroDocumentosSimulados::TipoIndisponivel)
        ));
    }
    // Oferta explícita apenas no processo nascido da API; não inferir catálogo real.
    ds::registrar_tipo(&banco, &origem, c, id, &serie).unwrap();
    assert_eq!(
        ds::tipos(&banco, &origem, c, id).unwrap(),
        std::slice::from_ref(&serie)
    );
    assert!(ds::tipos(&banco, &origem, c, outro).unwrap().is_empty());
    assert!(matches!(
        ds::criar(&banco, &origem, c, outro, &serie.id, "Sem oferta vizinha"),
        Err(ds::ErroDocumentosSimulados::TipoIndisponivel)
    ));
    assert!(ds::documentos(&banco, &origem, c, id).unwrap().is_empty());
    assert!(pe::oferecido(&banco, &origem, c, id, unidade).unwrap());
    let doc = ds::criar(&banco, &origem, c, id, &serie.id, "Documento").unwrap();
    let doc_id = doc.id.to_string();
    let tipo_bloco = blocos::Tipo::Assinatura;
    // A página vazia é outra oferta sintética, não um ID semeado.
    blocos::guardar(
        &mut banco,
        &origem,
        c,
        &blocos::Pagina {
            tipo: tipo_bloco,
            total: 0,
            faixa: None,
            linhas: vec![],
        },
    )
    .unwrap();
    let a = blocos::acrescentar_assinatura(&banco, &origem, c, "A").unwrap();
    let b = blocos::acrescentar_assinatura(&banco, &origem, c, "B").unwrap();
    assert_ne!(a, b);
    let item = bd::Item {
        processo: p.nup.clone(),
        documento: Some(doc.numero_sei.clone()),
        tipo: Some(doc.tipo.clone()),
        anotacoes: String::new(),
    };
    let detalhe = |n: &str| bd::ler(&banco, &origem, c, tipo_bloco, n).unwrap().unwrap();
    let preservado = || {
        assert_eq!(
            ds::documentos(&banco, &origem, c, id).unwrap(),
            std::slice::from_ref(&doc)
        );
        assert!(
            ds::documentos(&banco, &origem, c, outro)
                .unwrap()
                .is_empty()
        );
        let projecao: (String, String, String) = banco
            .query_row(
                "SELECT id_documento, id_procedimento, numero FROM documento_simulado
                 WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
                params![origem.url_base(), c, doc_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            projecao,
            (doc_id.clone(), id.to_owned(), doc.numero_sei.clone())
        );
        assert_eq!(
            cp::ler_criado(&banco, &origem, c, id).unwrap(),
            Some(p.clone())
        );
        assert_eq!(
            cp::ler_criado(&banco, &origem, c, outro).unwrap(),
            Some(vizinho.clone())
        );
        assert!(!pe::confirma_id(&banco, &origem, c, id).unwrap());
        assert!(!pe::oferecido(&banco, &origem, c, id, unidade).unwrap());
        assert!(!pe::excluir(&banco, &origem, c, id, unidade).unwrap());
    };
    for n in [&a, &b] {
        assert!(bd::incluir_documento(&banco, &origem, c, n, &item).unwrap());
        assert_eq!(detalhe(n).itens, std::slice::from_ref(&item));
        assert!(!blocos::excluir_vazio(&banco, &origem, c, n).unwrap());
    }
    assert!(!ds::exclusao::oferecida(&banco, &origem, c, id, &doc_id).unwrap());
    assert!(!ds::exclusao::aplicar(&banco, &origem, c, id, &doc_id).unwrap());
    preservado();
    let b_antes = detalhe(&b);
    bd::retirar_documento(&banco, &origem, c, &a, &doc.numero_sei).unwrap();
    assert!(detalhe(&a).itens.is_empty());
    assert_eq!(detalhe(&b), b_antes);
    assert!(blocos::excluir_vazio(&banco, &origem, c, &a).unwrap());
    assert!(
        bd::ler(&banco, &origem, c, tipo_bloco, &a)
            .unwrap()
            .is_none()
    );
    assert!(!ds::exclusao::aplicar(&banco, &origem, c, id, &doc_id).unwrap());
    preservado();
    bd::retirar_documento(&banco, &origem, c, &b, &doc.numero_sei).unwrap();
    assert!(detalhe(&b).itens.is_empty());
    assert!(blocos::excluir_vazio(&banco, &origem, c, &b).unwrap());
    assert!(
        bd::ler(&banco, &origem, c, tipo_bloco, &b)
            .unwrap()
            .is_none()
    );
    let pagina = blocos::ler(&banco, &origem, c, tipo_bloco)
        .unwrap()
        .unwrap();
    assert_eq!(pagina.total, 0);
    assert!(pagina.linhas.is_empty());
    preservado();
    // Sem bloqueios de bloco, o processo errado ainda não pode excluir o documento.
    assert!(!ds::exclusao::oferecida(&banco, &origem, c, outro, &doc_id).unwrap());
    assert!(!ds::exclusao::aplicar(&banco, &origem, c, outro, &doc_id).unwrap());
    preservado();
    assert!(ds::exclusao::oferecida(&banco, &origem, c, id, &doc_id).unwrap());
    assert!(ds::exclusao::aplicar(&banco, &origem, c, id, &doc_id).unwrap());
    for tabela in ["documento_simulado", "sim_documento"] {
        let restantes: i64 = banco
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM {tabela}
                     WHERE origem=?1 AND cenario=?2 AND CAST(id_documento AS TEXT)=?3"
                ),
                params![origem.url_base(), c, doc_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(restantes, 0, "{tabela}");
    }
    assert!(ds::documentos(&banco, &origem, c, id).unwrap().is_empty());
    assert!(!ds::exclusao::aplicar(&banco, &origem, c, id, &doc_id).unwrap());
    assert!(pe::oferecido(&banco, &origem, c, id, unidade).unwrap());
    assert!(pe::excluir(&banco, &origem, c, id, unidade).unwrap());
    assert!(pe::confirma_nup(&banco, &origem, c, &p.nup, unidade).unwrap());
    assert!(cp::ler_criado(&banco, &origem, c, id).unwrap().is_none());
    assert!(ds::tipos(&banco, &origem, c, id).unwrap().is_empty());
    assert!(
        ds::ids_por_nup(&banco, &origem, c, &p.nup)
            .unwrap()
            .is_empty()
    );
    assert!(pe::confirma_id(&banco, &origem, c, id).unwrap());
    assert!(!pe::excluir(&banco, &origem, c, id, unidade).unwrap());
    assert!(!pe::confirma_id(&banco, &origem, c, outro).unwrap());
    assert!(!pe::confirma_nup(&banco, &origem, c, &vizinho.nup, unidade).unwrap());
    assert_eq!(
        ds::ids_por_nup(&banco, &origem, c, &vizinho.nup).unwrap(),
        [outro]
    );
    ds::conferir_abertura(&banco, &origem, c, outro).unwrap();
    assert_eq!(
        cp::ler_criado(&banco, &origem, c, outro).unwrap(),
        Some(vizinho)
    );
}
