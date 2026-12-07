use super::*;
mod ancora_documental;
mod contato_documental;
mod coorte_processual;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::observacao::{TabelaObservada, UnidadeExibida};

#[test]
fn campo_opcional_recusa_ocorrencias_duplicadas_incompletas() {
    for (corpo, nome, esperado) in [
        ("outro=1", "q", Some("")),
        ("q=", "q", Some("")),
        ("q=a+b", "q", Some("a b")),
        ("q", "q", None),
        ("q=%", "q", None),
        ("q=&q=", "q", None),
        ("q=&q", "q", None),
        ("q&q=", "q", None),
        ("hdnInicio=10&hdnInicio", "hdnInicio", None),
        ("hdnInicio&hdnInicio=10", "hdnInicio", None),
        (
            "txtDataInicio=01%2F01%2F2026",
            "txtDataInicio",
            Some("01/01/2026"),
        ),
        (
            "txtDataInicio=01%2F01%2F2026&txtDataInicio",
            "txtDataInicio",
            None,
        ),
    ] {
        assert_eq!(
            campo_opcional(corpo, nome, "").as_deref(),
            esperado,
            "{corpo}"
        );
    }
}

#[test]
fn deslocamento_ausente_nao_equivale_a_controle_invalido() {
    for (corpo, esperado) in [
        ("q=", Some(0)),
        ("hdnInicio=0", Some(0)),
        ("hdnInicio=10", Some(10)),
        ("hdnInicio=%31%30", Some(10)),
        ("hdnInicio=", None),
        ("hdnInicio", None),
        ("hdnInicio=%ZZ", None),
        ("hdnInicio=%FF", None),
        ("hdnInicio=-1", None),
        ("hdnInicio=18446744073709551616", None),
        ("hdnInicio=10&hdnInicio=0", None),
        ("hdnInicio&hdnInicio=10", None),
    ] {
        assert_eq!(
            campo_opcional(corpo, "hdnInicio", "0").and_then(|s| s.parse::<u64>().ok()),
            esperado,
            "{corpo}"
        );
    }
}

#[test]
fn registro_negativo_na_unidade_nao_inventa_resultado_de_outro_termo() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    banco_cassettes::guardar(
        &mut banco,
        "cenario",
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: unidade.clone(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    iesei::pesquisa_documento::registrar_sem_resultado(
        &banco,
        &instalacao,
        "cenario",
        &unidade,
        iesei::pesquisa_documento::Criterios {
            termo: "DOC-NAO-ACHADO",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    let url = "/sei/controlador.php?acao=protocolo_pesquisar";
    let tela = responder_pesquisa("GET", url, "", &banco, &instalacao, "cenario");
    assert_eq!(tela.estado, Estado::Ok);
    assert!(tela.corpo.contains("frmPesquisaProtocolo"));
    assert!(tela.corpo.contains("optDocumentos"));
    assert!(tela.corpo.contains("name=\"q\""));
    let base = "rdoPesquisarEm=P&txtDataInicio=01%2F01%2F2026&hdnInicio=0&selOrgaoPesquisa%5B%5D=0";
    for extra in ["", "&q=&q", "&q&q=", "&hdnInicio", "&txtDataInicio"] {
        let resposta = responder_pesquisa(
            "POST",
            url,
            &format!("{base}{extra}"),
            &banco,
            &instalacao,
            "cenario",
        );
        assert_eq!(
            resposta.estado,
            if extra.is_empty() {
                Estado::DadosInsuficientes
            } else {
                Estado::RequisicaoInvalida
            },
            "{extra}"
        );
    }
    let buscar = |termo: &str| {
        responder_pesquisa(
            "POST",
            url,
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa={termo}"
            ),
            &banco,
            &instalacao,
            "cenario",
        )
    };
    let observado = buscar("DOC-NAO-ACHADO");
    assert_eq!(observado.estado, Estado::Ok);
    assert!(observado.corpo.contains("pesquisaSemResultado"));
    assert_eq!(buscar("OUTRO").estado, Estado::DadosInsuficientes);
    for extra in [
        "&txtContato=Ana",
        "&hdnIdContato=007",
        "&hdnIdContato=&hdnIdContato=007",
        "&txtContato",
    ] {
        let resposta = responder_pesquisa(
            "POST",
            url,
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=DOC-NAO-ACHADO{extra}"
            ),
            &banco,
            &instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, Estado::DadosInsuficientes, "{extra}");
        assert!(!resposta.corpo.contains("pesquisaSemResultado"), "{extra}");
    }
    assert_eq!(
        responder_pesquisa(
            "POST",
            url,
            "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=DOC-NAO-ACHADO&txtDataInicio=01%2F01%2F2026",
            &banco,
            &instalacao,
            "cenario",
        )
        .estado,
        Estado::DadosInsuficientes
    );
    for (orgaos, esperado) in [
        ("", Estado::Ok),
        ("&selOrgaoPesquisa%5B%5D=0", Estado::Ok),
        ("&selOrgaoPesquisa%5b%5d=0", Estado::Ok),
        ("&%73elOrgaoPesquisa%5B%5D=%30", Estado::Ok),
        ("&selOrgaoPesquisa[]=0", Estado::Ok),
        ("&selOrgaoPesquisa%5b%5d=01", Estado::DadosInsuficientes),
        (
            "&selOrgaoPesquisa%5B%5D=0&%73elOrgaoPesquisa%5B%5D=01",
            Estado::DadosInsuficientes,
        ),
        (
            "&selOrgaoPesquisa%5B%5D=0&selOrgaoPesquisa%5b%5d=0",
            Estado::DadosInsuficientes,
        ),
        ("&selOrgaoPesquisa%5b%5d", Estado::DadosInsuficientes),
        ("&selOrgaoPesquisa%5b%5d=%ZZ", Estado::DadosInsuficientes),
    ] {
        let resposta = buscar(&format!("DOC-NAO-ACHADO{orgaos}"));
        assert_eq!(resposta.estado, esperado, "{orgaos}");
        assert_eq!(
            resposta.corpo.contains("pesquisaSemResultado"),
            esperado == Estado::Ok,
            "{orgaos}"
        );
    }
    for extra in [
        "&%71=contrato",
        "&%74xtDescricaoPesquisa=contrato",
        "&%74xtObservacaoPesquisa=contrato",
        "&%68dnIdContato=007",
        "&%74xtDataInicio=01%2F01%2F2026",
        "&%68dnInicio=10",
        "&%73elSeriePesquisa=42",
        "&%63hkSinTramitacao=S",
        "&q=&%71",
    ] {
        let resposta = buscar(&format!("DOC-NAO-ACHADO{extra}"));
        assert_ne!(resposta.estado, Estado::Ok, "{extra}");
        assert!(!resposta.corpo.contains("pesquisaSemResultado"), "{extra}");
    }
    for radio in ["%72doPesquisarEm=D", "rdoPesquisarEm=D"] {
        let resposta = responder_pesquisa(
            "POST",
            url,
            &format!(
                "{radio}&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&%74xtProtocoloPesquisa=DOC-NAO-ACHADO"
            ),
            &banco,
            &instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, Estado::Ok, "{radio}");
        assert!(resposta.corpo.contains("pesquisaSemResultado"));
    }
    assert_eq!(
        buscar("DOC-NAO-ACHADO&%72doPesquisarEm=D").estado,
        Estado::RequisicaoInvalida
    );
    verificar_criterios_documentais(&banco, &instalacao, url);
    verificar_coorte_contraditoria(&mut banco, &instalacao, &unidade, url);
}

fn verificar_criterios_documentais(banco: &Connection, instalacao: &Instalacao, url: &str) {
    // A observação negativa de protocolo não prova a mesma consulta com q.
    for (criterios, esperado) in [
        ("txtProtocoloPesquisa=DOC-NAO-ACHADO&q=", Estado::Ok),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&selSeriePesquisa=42",
            Estado::DadosInsuficientes,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&selSeriePesquisa=&selSeriePesquisa",
            Estado::DadosInsuficientes,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&hdnInicio=10&hdnInicio=0",
            Estado::RequisicaoInvalida,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&hdnInicio=%ZZ",
            Estado::RequisicaoInvalida,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&q=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "txtProtocoloPesquisa=&q=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&q=licita%E7%E3o",
            Estado::DadosInsuficientes,
        ),
        (
            "txtProtocoloPesquisa=DOC-NAO-ACHADO&q=&q=contrato",
            Estado::RequisicaoInvalida,
        ),
    ] {
        let resposta = responder_pesquisa(
            "POST",
            url,
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&{criterios}"
            ),
            banco,
            instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, esperado, "{criterios}");
    }
}

fn verificar_coorte_contraditoria(
    banco: &mut Connection,
    instalacao: &Instalacao,
    unidade: &UnidadeExibida,
    url: &str,
) {
    // A segunda página contradiz o zero explícito, ainda que não haja
    // primeira página positiva. Nenhum deslocamento pode renderizá-la.
    iesei::pesquisa_documento::registrar_pagina(
        banco,
        instalacao,
        "cenario",
        unidade,
        iesei::pesquisa_documento::Criterios {
            termo: "DOC-NAO-ACHADO",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
        &iesei::pesquisa_documento::PaginaObservada {
            pagina: 2,
            inicio: 11,
            fim: 20,
            total_declarado: 20,
            linhas: vec![],
        },
    )
    .unwrap();
    for deslocamento in [0, 10] {
        let resposta = responder_pesquisa(
            "POST",
            url,
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=DOC-NAO-ACHADO&hdnInicio={deslocamento}"
            ),
            banco,
            instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, Estado::DadosInsuficientes);
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }
    assert_eq!(
        responder_pesquisa(
            "POST",
            url,
            "rdoPesquisarEm=P&txtProtocoloPesquisa=DOC-NAO-ACHADO",
            banco,
            instalacao,
            "cenario",
        )
        .estado,
        Estado::RequisicaoInvalida
    );
}

#[test]
fn total_contraditorio_em_terceira_pagina_invalida_todos_os_offsets() {
    use iesei::pesquisa_documento::{Criterios, PaginaObservada, registrar_pagina};

    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    banco_cassettes::guardar(
        &mut banco,
        "cenario",
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: unidade.clone(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    let base = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "007",
        observacao: "",
    };
    let vizinho = Criterios {
        descricao: "7",
        ..base
    };
    let pagina = |numero: u32, total| {
        let inicio = u64::from(numero - 1) * 10 + 1;
        PaginaObservada {
            pagina: numero,
            inicio,
            fim: inicio + 9,
            total_declarado: total,
            linhas: vec![],
        }
    };
    for criterios in [base, vizinho] {
        for numero in [1, 2, 3] {
            registrar_pagina(
                &mut banco,
                &instalacao,
                "cenario",
                &unidade,
                criterios,
                &pagina(numero, 30),
            )
            .unwrap();
        }
    }
    for total in [30, 31, 30] {
        registrar_pagina(
            &mut banco,
            &instalacao,
            "cenario",
            &unidade,
            base,
            &pagina(3, total),
        )
        .unwrap();
        for (descricao, offset, faixa) in [
            ("007", 0, "1 - 10"),
            ("007", 10, "11 - 20"),
            ("007", 20, "21 - 30"),
            ("7", 0, "1 - 10"),
            ("7", 10, "11 - 20"),
            ("7", 20, "21 - 30"),
            ("007", 30, ""),
            ("7", 30, ""),
        ] {
            let resposta = responder_pesquisa(
                "POST",
                "/sei/controlador.php?acao=protocolo_pesquisar",
                &format!(
                    "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=&selOrgaoPesquisa%5B%5D=0&txtDescricaoPesquisa={descricao}&hdnInicio={offset}"
                ),
                &banco,
                &instalacao,
                "cenario",
            );
            let aceita = offset < 30 && (descricao == "7" || total == 30);
            assert_eq!(
                resposta.estado,
                if aceita {
                    Estado::Ok
                } else {
                    Estado::DadosInsuficientes
                },
                "{descricao}/{offset}/{total}"
            );
            assert!(!resposta.corpo.contains("pesquisaSemResultado"));
            if aceita {
                assert!(resposta.corpo.contains(&format!("Exibindo {faixa} de 30")));
            } else {
                assert!(!resposta.corpo.contains("pesquisaResultado"));
            }
        }
    }
}
