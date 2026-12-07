use super::*;

#[test]
fn autocomplete_recusa_coorte_inteira_com_identidade_ou_rotulo_invalido() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    banco_cassettes::guardar(
        &mut banco,
        "c",
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    for termo in ["Valido", "Misto", "Vazio", "Tab", "Lf", "Cr", "Crlf"] {
        banco
            .execute(
                "INSERT INTO pesquisa_contato_consulta VALUES (?1,'c','TESTE',?2)",
                rusqlite::params![instalacao.url_base(), termo],
            )
            .unwrap();
    }
    for (termo, posicao, id, rotulo) in [
        ("Valido", 0, "00 7", "Pessoa & João"),
        ("Misto", 0, "007", "Pessoa"),
        ("Misto", 1, "7", "Pessoa\tA"),
        ("Tab", 0, "00\t7", "Pessoa"),
        ("Lf", 0, "00\n7", "Pessoa"),
        ("Cr", 0, "00\r7", "Pessoa"),
        ("Crlf", 0, "00\r\n7", "Pessoa"),
    ] {
        banco
            .execute(
                "INSERT INTO pesquisa_contato_item VALUES (?1,'c','TESTE',?2,?3,?4,?5)",
                rusqlite::params![instalacao.url_base(), termo, posicao, id, rotulo],
            )
            .unwrap();
    }
    let consultar = |termo: &str| {
        super::super::contato::autocompletar(
            "POST",
            "/sei/controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa",
            &format!("palavras_pesquisa={termo}"),
            &banco,
            &instalacao,
            "c",
        )
    };
    let valido = consultar("Valido");
    assert_eq!(valido.estado, Estado::Ok);
    assert_eq!(
        valido.corpo,
        "<itens><item id='00 7' descricao='Pessoa &amp; João'/></itens>"
    );
    let vazio = consultar("Vazio");
    assert_eq!(vazio.estado, Estado::Ok);
    assert_eq!(vazio.corpo, "<itens></itens>");
    for termo in ["Misto", "Tab", "Lf", "Cr", "Crlf"] {
        let resposta = consultar(termo);
        assert_eq!(resposta.estado, Estado::DadosInsuficientes, "{termo}");
        assert!(!resposta.corpo.contains("<item"), "{termo}");
    }
}

#[test]
fn coorte_processual_contraditoria_recusa_ambas_as_paginas() {
    use iesei::pesquisa_processo::{Criterios, Pagina, registrar_pagina, registrar_sem_resultado};

    for zero_primeiro in [true, false] {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let unidade = UnidadeExibida::nova("TESTE").unwrap();
        let criterios = Criterios {
            tipo_id: "",
            de: "01/01/2026",
            ate: "",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        };
        if zero_primeiro {
            registrar_sem_resultado(&banco, &instalacao, "c", &unidade, criterios).unwrap();
        }
        registrar_pagina(
            &mut banco,
            &instalacao,
            "c",
            &unidade,
            criterios,
            &Pagina {
                numero: 2,
                inicio: 3,
                fim: 4,
                total: 4,
                ids: vec![],
            },
        )
        .unwrap();
        if !zero_primeiro {
            registrar_sem_resultado(&banco, &instalacao, "c", &unidade, criterios).unwrap();
        }
        for inicio in [0, 2] {
            let corpo = format!(
                "txtDataInicio=01%2F01%2F2026&txtDataFim=&selTipoProcedimentoPesquisa=&hdnInicio={inicio}&txtProtocoloPesquisa=&q=&chkSinConsiderarDocumentos=&selOrgaoPesquisa%5B%5D=0&hdnIdAssunto=&hdnIdUnidade=&hdnIdContato=&hdnIdAssinante=&hdnIdUsuarioGerador1=&hdnIdUsuarioGerador2=&hdnIdUsuarioGerador3="
            );
            let resposta = periodo_processual(&corpo, &banco, &instalacao, "c", &unidade);
            assert_eq!(resposta.estado, Estado::DadosInsuficientes);
            assert!(!resposta.corpo.contains("pesquisaSemResultado"));
            assert!(!resposta.corpo.contains("pesquisaTituloRegistro"));
        }
    }
}

#[test]
fn texto_processual_nao_herda_zero_do_periodo() {
    use iesei::pesquisa_processo::{Criterios, registrar_sem_resultado};

    let banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let criterios = Criterios {
        tipo_id: "",
        de: "01/01/2026",
        ate: "",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    registrar_sem_resultado(&banco, &instalacao, "c", &unidade, criterios).unwrap();
    let base = "txtDataInicio=01%2F01%2F2026&hdnInicio=0&selOrgaoPesquisa%5B%5D=0";
    for (extra, esperado) in [
        ("", Estado::Ok),
        ("&txtDescricaoPesquisa=&txtObservacaoPesquisa=", Estado::Ok),
        ("&txtDescricaoPesquisa=contrato", Estado::DadosInsuficientes),
        (
            "&txtObservacaoPesquisa=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtDescricaoPesquisa=&txtDescricaoPesquisa",
            Estado::RequisicaoInvalida,
        ),
        ("&txtObservacaoPesquisa", Estado::RequisicaoInvalida),
    ] {
        let resposta = periodo_processual(
            &format!("{base}{extra}"),
            &banco,
            &instalacao,
            "c",
            &unidade,
        );
        assert_eq!(resposta.estado, esperado, "{extra}");
    }
}

#[test]
fn contato_incompleto_nao_herda_zero_do_periodo() {
    use iesei::pesquisa_processo::{Criterios, registrar_sem_resultado};

    let banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let criterios = Criterios {
        tipo_id: "",
        de: "01/01/2026",
        ate: "",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    registrar_sem_resultado(&banco, &instalacao, "c", &unidade, criterios).unwrap();
    let base = "txtDataInicio=01%2F01%2F2026&hdnInicio=0&selOrgaoPesquisa%5B%5D=0";
    for (extra, esperado) in [
        ("", Estado::Ok),
        (
            "&txtContato=&hdnIdContato=&chkSinInteressado=S&chkSinRemetente=S&chkSinDestinatario=S",
            Estado::Ok,
        ),
        (
            "&txtContato=Pessoa&hdnIdContato=&chkSinInteressado=S",
            Estado::RequisicaoInvalida,
        ),
        ("&txtContato=Pessoa", Estado::RequisicaoInvalida),
        ("&txtContato=&txtContato=", Estado::RequisicaoInvalida),
        ("&txtContato", Estado::RequisicaoInvalida),
        ("&hdnIdContato=007", Estado::RequisicaoInvalida),
    ] {
        let resposta = periodo_processual(
            &format!("{base}{extra}"),
            &banco,
            &instalacao,
            "c",
            &unidade,
        );
        assert_eq!(resposta.estado, esperado, "{extra}");
        assert_eq!(
            resposta.corpo.contains("pesquisaSemResultado"),
            esperado == Estado::Ok,
            "{extra}"
        );
    }
}

#[test]
fn contato_distingue_coortes_e_papel() {
    use iesei::pesquisa_processo::{Criterios, registrar_sem_resultado};
    let banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for id in ["007", "7"] {
        banco
            .execute(
                "INSERT OR IGNORE INTO pesquisa_contato_consulta VALUES (?1,'c','TESTE','Pessoa')",
                [instalacao.url_base()],
            )
            .unwrap();
        banco
            .execute(
                "INSERT INTO pesquisa_contato_item VALUES (?1,'c','TESTE','Pessoa',?2,?3,'Pessoa')",
                rusqlite::params![instalacao.url_base(), if id == "007" { 0 } else { 1 }, id],
            )
            .unwrap();
    }
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "c",
        &unidade,
        Criterios {
            tipo_id: "",
            de: "",
            ate: "",
            id_contato: "007",
            papel: "interessado",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    let base = "hdnInicio=0&selOrgaoPesquisa%5B%5D=0&txtContato=Pessoa";
    for (extra, estado) in [
        ("&hdnIdContato=007&chkSinInteressado=S", Estado::Ok),
        (
            "&hdnIdContato=7&chkSinInteressado=S",
            Estado::DadosInsuficientes,
        ),
        (
            "&hdnIdContato=007&chkSinRemetente=S",
            Estado::DadosInsuficientes,
        ),
        (
            "&hdnIdContato=007&chkSinInteressado=S&chkSinDestinatario=S",
            Estado::DadosInsuficientes,
        ),
        (
            "&hdnIdContato=007&hdnIdContato=7&chkSinInteressado=S",
            Estado::RequisicaoInvalida,
        ),
    ] {
        let resposta = periodo_processual(
            &format!("{base}{extra}"),
            &banco,
            &instalacao,
            "c",
            &unidade,
        );
        assert_eq!(resposta.estado, estado, "{extra}");
        if estado == Estado::Ok {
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
            assert!(resposta.corpo.contains("pesquisaSemResultado"));
        } else {
            assert!(!resposta.corpo.contains("pesquisaSemResultado"));
        }
    }
}

#[test]
fn nomes_codificados_na_pesquisa_processual_preservam_a_coorte() {
    use iesei::pesquisa_processo::{Criterios, registrar_sem_resultado};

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
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "c",
        &unidade,
        Criterios {
            tipo_id: "",
            de: "01/01/2026",
            ate: "",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    for (radio, data, extra, esperado) in [
        ("rdoPesquisarEm=P", "txtDataInicio", "", Estado::Ok),
        ("%72doPesquisarEm=P", "%74xtDataInicio", "", Estado::Ok),
        ("%72doPesquisarEm=%50", "%74xtDataInicio", "", Estado::Ok),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&selData=%49&chkSinRemetente=%53&chkSinDestinatario=%53",
            Estado::Ok,
        ),
        (
            "rdoPesquisarEm=%50",
            "txtDataInicio",
            "&selData=%47",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&selData=%49&selData=I",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&chkSinRemetente=%2553",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&%74xtDescricaoPesquisa=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&%74xtObservacaoPesquisa=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&%63hkSinTramitacao=S",
            Estado::DadosInsuficientes,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&%68dnIdContato=007",
            Estado::RequisicaoInvalida,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&txtDescricaoPesquisa=&%74xtDescricaoPesquisa",
            Estado::RequisicaoInvalida,
        ),
        (
            "rdoPesquisarEm=P",
            "txtDataInicio",
            "&%72doPesquisarEm=D",
            Estado::RequisicaoInvalida,
        ),
    ] {
        let corpo =
            format!("{radio}&{data}=01%2F01%2F2026&hdnInicio=0&selOrgaoPesquisa%5B%5D=0{extra}");
        let resposta = responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &corpo,
            &banco,
            &instalacao,
            "c",
        );
        assert_eq!(resposta.estado, esperado, "{corpo}");
        assert_eq!(
            resposta.corpo.contains("pesquisaSemResultado"),
            esperado == Estado::Ok,
            "{corpo}"
        );
    }
}

#[test]
fn valores_enumerados_nao_recodificam_texto_ou_identidade() {
    let corpo = "%72doPesquisarEm=%44&selData=%47&chkSinRemetente=%53&txtDescricaoPesquisa=A%26B&hdnIdContato=%30%30%37&txtObservacaoPesquisa=%2553&selOrgaoPesquisa%5B%5D=0";
    assert_eq!(
        avancada::normalizar_nomes_pesquisa(corpo).as_deref(),
        Some(
            "rdoPesquisarEm=D&selData=G&chkSinRemetente=S&txtDescricaoPesquisa=A%26B&hdnIdContato=%30%30%37&txtObservacaoPesquisa=%2553&selOrgaoPesquisa%5B%5D=0"
        )
    );
}
