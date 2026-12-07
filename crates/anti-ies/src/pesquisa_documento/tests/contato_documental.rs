use super::*;
use iesei::pesquisa_documento::PaginaObservada;
use iesei::pesquisa_documento::contato::{Criterios, registrar_pagina, registrar_sem_resultado};

const PAPEIS: [(&str, &str); 7] = [
    ("interessado", "&chkSinInteressado=S"),
    ("remetente", "&chkSinRemetente=S"),
    ("destinatario", "&chkSinDestinatario=S"),
    (
        "interessado,remetente",
        "&chkSinRemetente=S&chkSinInteressado=S",
    ),
    (
        "interessado,destinatario",
        "&chkSinInteressado=S&chkSinDestinatario=S",
    ),
    (
        "remetente,destinatario",
        "&chkSinDestinatario=S&chkSinRemetente=S",
    ),
    (
        "interessado,remetente,destinatario",
        "&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
    ),
];

#[test]
fn contato_documental_isola_papeis_ids_paginacao_e_zero() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    banco_cassettes::guardar(
        &mut banco,
        "c",
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: unidade.clone(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    banco
        .execute(
            "INSERT INTO pesquisa_contato_consulta VALUES (?1,'c','TESTE','Pessoa')",
            [instalacao.url_base()],
        )
        .unwrap();
    for (posicao, id) in [(0, "007"), (1, "7")] {
        banco
            .execute(
                "INSERT INTO pesquisa_contato_item VALUES (?1,'c','TESTE','Pessoa',?2,?3,'Pessoa')",
                rusqlite::params![instalacao.url_base(), posicao, id],
            )
            .unwrap();
    }
    let base = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "",
        observacao: "",
        id_contato: "007",
        papel: "interessado",
    };
    for (indice, (papel, _)) in PAPEIS.iter().enumerate() {
        let total = 20 + u64::try_from(indice).unwrap();
        for (pagina, inicio, fim) in [(1, 1, 10), (2, 11, 20)] {
            registrar_pagina(
                &mut banco,
                &instalacao,
                "c",
                &unidade,
                Criterios { papel, ..base },
                &PaginaObservada {
                    pagina,
                    inicio,
                    fim,
                    total_declarado: total,
                    linhas: vec![],
                },
            )
            .unwrap();
        }
    }
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "c",
        &unidade,
        Criterios {
            id_contato: "7",
            ..base
        },
    )
    .unwrap();
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "c",
        &unidade,
        Criterios {
            descricao: "Contrato",
            ..base
        },
    )
    .unwrap();
    // Zero processual não é zero documental.
    iesei::pesquisa_processo::registrar_sem_resultado(
        &banco,
        &instalacao,
        "c",
        &unidade,
        iesei::pesquisa_processo::Criterios {
            tipo_id: "",
            de: "",
            ate: "",
            id_contato: "7",
            papel: "remetente",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    let buscar = |id: &str, caixas: &str, inicio: u64, extra: &str| {
        responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&selData=I&selOrgaoPesquisa%5B%5D=0&txtProtocoloPesquisa=&txtContato=Pessoa&hdnIdContato={id}&hdnInicio={inicio}{caixas}{extra}"
            ),
            &banco,
            &instalacao,
            "c",
        )
    };
    for (indice, (papel, caixas)) in PAPEIS.iter().enumerate() {
        for (offset, faixa) in [(0, "1 - 10"), (10, "11 - 20")] {
            let resposta = buscar("007", caixas, offset, "");
            assert_eq!(resposta.estado, Estado::Ok, "{papel}/{offset}");
            assert!(
                resposta
                    .corpo
                    .contains(&format!("Exibindo {faixa} de {}", 20 + indice))
            );
            assert!(
                resposta
                    .corpo
                    .contains("name=\"hdnIdContato\" value=\"007\"")
            );
            assert!(
                resposta
                    .corpo
                    .contains("name=\"txtContato\" value=\"Pessoa\"")
            );
            for (nome, controle) in [
                ("interessado", "chkSinInteressado"),
                ("remetente", "chkSinRemetente"),
                ("destinatario", "chkSinDestinatario"),
            ] {
                let campo = format!("name=\"{controle}\" id=\"{controle}\" value=\"S\"");
                assert!(resposta.corpo.contains(&campo));
                assert_eq!(
                    resposta.corpo.contains(&format!("{campo} checked")),
                    papel.split(',').any(|p| p == nome)
                );
            }
        }
    }
    let vazio = buscar("7", "&chkSinInteressado=S", 0, "");
    assert_eq!(vazio.estado, Estado::Ok);
    assert!(vazio.corpo.contains("pesquisaSemResultado"));
    let descricao = buscar(
        "007",
        "&chkSinInteressado=S",
        0,
        "&txtDescricaoPesquisa=Contrato",
    );
    assert_eq!(descricao.estado, Estado::Ok);
    assert!(descricao.corpo.contains("pesquisaSemResultado"));
    assert!(
        descricao
            .corpo
            .contains("id=\"txtDescricaoPesquisa\" maxlength=\"250\" value=\"Contrato\"")
    );
    for (id, caixas, offset, extra) in [
        ("7", "&chkSinRemetente=S", 0, ""),
        ("7", "&chkSinInteressado=S", 10, ""),
        ("007", "&chkSinInteressado=S", 20, ""),
        (
            "007",
            "&chkSinInteressado=S",
            0,
            "&txtObservacaoPesquisa=Contrato",
        ),
        (
            "007",
            "&chkSinInteressado=S",
            0,
            "&txtDataInicio=01%2F01%2F2026",
        ),
        (
            "007",
            "&chkSinInteressado=S",
            0,
            "&selOrgaoPesquisa%5B%5D=1",
        ),
        ("007", "", 0, ""),
        ("007", "&chkSinInteressado=S", 0, "&hdnIdContato=7"),
    ] {
        let resposta = buscar(id, caixas, offset, extra);
        assert_eq!(
            resposta.estado,
            Estado::DadosInsuficientes,
            "{id}/{caixas}/{offset}/{extra}"
        );
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }

    // A contradição em outra página invalida a coorte inteira, não as vizinhas.
    for total in [21, 20] {
        assert_eq!(
            banco
                .execute(
                    "UPDATE pesquisa_documento_contato_pagina SET total=?1
                     WHERE id_contato='007' AND papel='interessado' AND pagina=2",
                    [total],
                )
                .unwrap(),
            1
        );
        let esperado = if total == 21 {
            Estado::DadosInsuficientes
        } else {
            Estado::Ok
        };
        for offset in [0, 10] {
            assert_eq!(
                buscar("007", "&chkSinInteressado=S", offset, "").estado,
                esperado
            );
            assert_eq!(
                buscar("007", "&chkSinRemetente=S", offset, "").estado,
                Estado::Ok
            );
        }
        assert_eq!(
            buscar("7", "&chkSinInteressado=S", 0, "").estado,
            Estado::Ok
        );
    }
}
