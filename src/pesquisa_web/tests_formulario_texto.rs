use super::*;

// Hipótese sintética: número próprio independente em ambos os POSTs.
#[test]
fn numero_proprio_preserva_identidade_nas_duas_paginas() {
    let url = url_servida();
    let campo =
        "<input type='text' name='txtNumeroDocumentoPesquisa' maxlength='50' value='antigo'>";
    let html = HtmlServido::de_teste(&observado().replace("</form>", &format!("{campo}</form>")));
    let mut tela = tela_iso(&url, &html);
    tela.codificacao = crate::formulario_web::CodificacaoDaTela::Utf8;
    for (numero, esperado) in [
        ("007", "txtNumeroDocumentoPesquisa=007"),
        ("7", "txtNumeroDocumentoPesquisa=7"),
        ("12/2026", "txtNumeroDocumentoPesquisa=12%2F2026"),
        ("é +&", "txtNumeroDocumentoPesquisa=%C3%A9+%2B%26"),
    ] {
        let filtros = FiltrosDaPesquisa {
            texto: Some("contrato"),
            numero_documento: Some(numero),
            ..Default::default()
        };
        let inicial = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", "001"),
            filtros,
        )
        .unwrap();
        let seguinte = derivar_pagina_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", "001"),
            10,
            filtros,
        )
        .unwrap();
        for (envio, inicio) in [(inicial, "hdnInicio=0"), (seguinte, "hdnInicio=10")] {
            let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
            let pares: Vec<_> = corpo.split('&').collect();
            let numeros: Vec<_> = pares
                .iter()
                .copied()
                .filter(|par| par.starts_with("txtNumeroDocumentoPesquisa="))
                .collect();
            assert_eq!(numeros, [esperado]);
            assert!(pares.contains(&"txtProtocoloPesquisa=001"));
            assert!(pares.contains(&"q=contrato"));
            assert!(pares.contains(&inicio));
        }
    }
}

// Hipótese sintética: controle do número próprio validado antes de enviar.
#[test]
fn numero_proprio_recusa_controles_ausentes_ambiguos_ou_invalidos() {
    let url = url_servida();
    let campo = "<input type='text' name='txtNumeroDocumentoPesquisa' maxlength='50'>";
    for controles in [
        String::new(),
        format!("{campo}{campo}"),
        campo.replace("type='text'", "type='hidden'"),
        campo.replace("maxlength='50'", "maxlength='50' disabled"),
        campo.replace("maxlength='50'", "maxlength='50' readonly"),
        campo.replace("maxlength='50'", "maxlength='x'"),
        campo.replace("maxlength='50'", "maxlength='1'"),
    ] {
        let html =
            HtmlServido::de_teste(&observado().replace("</form>", &format!("{controles}</form>")));
        let filtros = FiltrosDaPesquisa {
            numero_documento: Some("007"),
            ..Default::default()
        };
        assert!(
            derivar_pesquisa_em_filtrada(
                PesquisarEm::Documentos,
                &instalacao(),
                &tela_iso(&url, &html),
                ("UNIDADE TESTE", "001"),
                filtros,
            )
            .is_err(),
            "controle aceito: {controles}"
        );
    }
    let html = HtmlServido::de_teste(&observado().replace("</form>", &format!("{campo}</form>")));
    assert!(
        derivar_pesquisa_em_filtrada(
            PesquisarEm::Processos,
            &instalacao(),
            &tela_iso(&url, &html),
            ("UNIDADE TESTE", "001"),
            FiltrosDaPesquisa {
                numero_documento: Some("007"),
                ..Default::default()
            },
        )
        .is_err()
    );
}

// Hipótese sintética: o controle q já consta da fixture estrutural.
#[test]
fn texto_livre_e_protocolo_sao_controles_distintos() {
    let url = url_servida();
    let html = HtmlServido::de_teste(&observado());
    let filtros = FiltrosDaPesquisa {
        texto: Some("contrato"),
        ..Default::default()
    };
    for termo in ["", "0001"] {
        let envio = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela_iso(&url, &html),
            ("UNIDADE TESTE", termo),
            filtros,
        )
        .unwrap();
        let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
        assert!(corpo.split('&').any(|par| par == "q=contrato"));
        assert!(
            corpo
                .split('&')
                .any(|par| par.split_once('=') == Some(("txtProtocoloPesquisa", termo)))
        );
    }
}

#[test]
fn texto_livre_permanece_no_post_da_pagina_em_iso() {
    let url = url_servida();
    let html = HtmlServido::de_teste(&observado());
    let filtros = FiltrosDaPesquisa {
        texto: Some("licitação + contrato"),
        ..Default::default()
    };
    let envio = derivar_pagina_em_filtrada(
        PesquisarEm::Documentos,
        &instalacao(),
        &tela_iso(&url, &html),
        ("UNIDADE TESTE", ""),
        10,
        filtros,
    )
    .unwrap();
    let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
    let pares: Vec<_> = corpo.split('&').collect();
    assert!(pares.contains(&"q=licita%E7%E3o+%2B+contrato"));
    assert!(pares.contains(&"txtProtocoloPesquisa="));
    assert!(pares.contains(&"hdnInicio=10"));
    assert!(!pares.iter().any(|par| par.starts_with("sbmPesquisar=")));
}

#[test]
fn texto_livre_nao_sai_se_a_tela_nao_publica_q() {
    let url = url_servida();
    let html = HtmlServido::de_teste(&observado().replace("name='q'", "name='outro'"));
    let filtros = FiltrosDaPesquisa {
        texto: Some("contrato"),
        ..Default::default()
    };
    let erro = derivar_pesquisa_em_filtrada(
        PesquisarEm::Documentos,
        &instalacao(),
        &tela_iso(&url, &html),
        ("UNIDADE TESTE", ""),
        filtros,
    )
    .unwrap_err();
    assert!(matches!(
        erro,
        ErroPesquisaProtocolo::Submissao(
            ErroSubmissaoFormulario::CampoNaoPublicadoPeloFormulario { campo }
        ) if campo == "q"
    ));
}

#[test]
fn texto_livre_utf8_preserva_identidade_nas_duas_paginas() {
    let url = url_servida();
    let html = HtmlServido::de_teste(&observado());
    let mut tela = tela_iso(&url, &html);
    tela.codificacao = crate::formulario_web::CodificacaoDaTela::Utf8;
    // As duas sequências Unicode são distintas, mesmo se uma delas parecer
    // texto mal decodificado. O simulador anuncia UTF-8.
    for (texto, esperado) in [
        ("é +&", "q=%C3%A9+%2B%26"),
        ("Ã© +&", "q=%C3%83%C2%A9+%2B%26"),
    ] {
        let filtros = FiltrosDaPesquisa {
            texto: Some(texto),
            ..Default::default()
        };
        let inicial = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", ""),
            filtros,
        )
        .unwrap();
        let seguinte = derivar_pagina_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", ""),
            10,
            filtros,
        )
        .unwrap();
        for (envio, inicio) in [(inicial, "hdnInicio=0"), (seguinte, "hdnInicio=10")] {
            let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
            let pares: Vec<_> = corpo
                .split('&')
                .filter(|par| par.starts_with("q="))
                .collect();
            assert_eq!(pares, [esperado]);
            assert!(corpo.split('&').any(|par| par == inicio));
            assert!(corpo.split('&').any(|par| par == "txtProtocoloPesquisa="));
        }
    }
}

// Hipótese sintética: nome na árvore independente em ambos os POSTs.
#[test]
fn nome_na_arvore_preserva_identidade_nas_duas_paginas() {
    let url = url_servida();
    let campo =
        "<input type='text' name='txtNomeArvoreDocumentoPesquisa' maxlength='50' value='antigo'>";
    let html = HtmlServido::de_teste(&observado().replace("</form>", &format!("{campo}</form>")));
    let mut tela = tela_iso(&url, &html);
    tela.codificacao = crate::formulario_web::CodificacaoDaTela::Utf8;
    for (numero, esperado) in [
        ("007", "txtNomeArvoreDocumentoPesquisa=007"),
        ("7", "txtNomeArvoreDocumentoPesquisa=7"),
        ("12/2026", "txtNomeArvoreDocumentoPesquisa=12%2F2026"),
        ("é +&", "txtNomeArvoreDocumentoPesquisa=%C3%A9+%2B%26"),
    ] {
        let filtros = FiltrosDaPesquisa {
            texto: Some("contrato"),
            nome_na_arvore: Some(numero),
            ..Default::default()
        };
        let inicial = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", "001"),
            filtros,
        )
        .unwrap();
        let seguinte = derivar_pagina_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela,
            ("UNIDADE TESTE", "001"),
            10,
            filtros,
        )
        .unwrap();
        for (envio, inicio) in [(inicial, "hdnInicio=0"), (seguinte, "hdnInicio=10")] {
            let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
            let pares: Vec<_> = corpo.split('&').collect();
            let numeros: Vec<_> = pares
                .iter()
                .copied()
                .filter(|par| par.starts_with("txtNomeArvoreDocumentoPesquisa="))
                .collect();
            assert_eq!(numeros, [esperado]);
            assert!(pares.contains(&"txtProtocoloPesquisa=001"));
            assert!(pares.contains(&"q=contrato"));
            assert!(pares.contains(&inicio));
        }
    }
}

// Hipótese sintética: controle do nome na árvore validado antes de enviar.
#[test]
fn nome_na_arvore_recusa_controles_ausentes_ambiguos_ou_invalidos() {
    let url = url_servida();
    let campo = "<input type='text' name='txtNomeArvoreDocumentoPesquisa' maxlength='50'>";
    for controles in [
        String::new(),
        format!("{campo}{campo}"),
        campo.replace("type='text'", "type='hidden'"),
        campo.replace("maxlength='50'", "maxlength='50' disabled"),
        campo.replace("maxlength='50'", "maxlength='50' readonly"),
        campo.replace("maxlength='50'", "maxlength='x'"),
        campo.replace("maxlength='50'", "maxlength='1'"),
    ] {
        let html =
            HtmlServido::de_teste(&observado().replace("</form>", &format!("{controles}</form>")));
        let filtros = FiltrosDaPesquisa {
            nome_na_arvore: Some("007"),
            ..Default::default()
        };
        assert!(
            derivar_pesquisa_em_filtrada(
                PesquisarEm::Documentos,
                &instalacao(),
                &tela_iso(&url, &html),
                ("UNIDADE TESTE", "001"),
                filtros,
            )
            .is_err(),
            "controle aceito: {controles}"
        );
    }
    let html = HtmlServido::de_teste(&observado().replace("</form>", &format!("{campo}</form>")));
    assert!(
        derivar_pesquisa_em_filtrada(
            PesquisarEm::Processos,
            &instalacao(),
            &tela_iso(&url, &html),
            ("UNIDADE TESTE", "001"),
            FiltrosDaPesquisa {
                nome_na_arvore: Some("007"),
                ..Default::default()
            },
        )
        .is_err()
    );
}

#[test]
fn tipo_documental_distingue_caixas_e_confere_eco_na_pagina() {
    use crate::pesquisa_web::filtros::TipoDocumental;
    let url = url_servida();
    for (tipo, gerados, externos) in [
        (TipoDocumental::Gerados, true, false),
        (TipoDocumental::Externos, false, true),
        (TipoDocumental::Ambos, true, true),
    ] {
        let filtros = FiltrosDaPesquisa {
            tipo_documental: Some(tipo),
            texto: Some("contrato"),
            ..Default::default()
        };
        let original = observado();
        let eco = original
            .replace(
                "name='chkSinDocumentosGerados' value='S' checked",
                if gerados {
                    "name='chkSinDocumentosGerados' value='S' checked"
                } else {
                    "name='chkSinDocumentosGerados' value='S'"
                },
            )
            .replace(
                "name='chkSinDocumentosRecebidos' value='S' checked",
                if externos {
                    "name='chkSinDocumentosRecebidos' value='S' checked"
                } else {
                    "name='chkSinDocumentosRecebidos' value='S'"
                },
            );
        let html = HtmlServido::de_teste(&original);
        let pagina = HtmlServido::de_teste(&eco);
        let inicial = derivar_pesquisa_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela_iso(&url, &html),
            ("UNIDADE TESTE", ""),
            filtros,
        )
        .unwrap();
        let seguinte = derivar_pagina_em_filtrada(
            PesquisarEm::Documentos,
            &instalacao(),
            &tela_iso(&url, &pagina),
            ("UNIDADE TESTE", ""),
            10,
            filtros,
        )
        .unwrap();
        for envio in [inicial, seguinte] {
            let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
            let pares: Vec<_> = corpo.split('&').collect();
            assert_eq!(pares.contains(&"chkSinDocumentosGerados=S"), gerados);
            assert_eq!(pares.contains(&"chkSinDocumentosRecebidos=S"), externos);
            assert!(pares.contains(&"q=contrato"));
        }
        if tipo != TipoDocumental::Ambos {
            assert!(
                derivar_pagina_em_filtrada(
                    PesquisarEm::Documentos,
                    &instalacao(),
                    &tela_iso(&url, &html),
                    ("UNIDADE TESTE", ""),
                    10,
                    filtros,
                )
                .is_err()
            );
        }
    }
}

// Hipótese sintética: frase exata no modo P, sem inferir resultados do SEI.
#[test]
fn frase_exata_processual_preserva_q_e_caixa_nos_dois_posts() {
    use crate::pesquisa_web::filtros::palavras_da_pesquisa;

    let url = url_servida();
    let html = HtmlServido::de_teste(&observado());
    for (codificacao, esperado) in [
        (
            crate::formulario_web::CodificacaoDaTela::Utf8,
            "q=%22A%C3%A7%C3%A3o+%2B+%26%22",
        ),
        (
            tela_iso(&url, &html).codificacao,
            "q=%22A%E7%E3o+%2B+%26%22",
        ),
    ] {
        for texto in ["Ação + &", "\"Ação + &\""] {
            let frase = palavras_da_pesquisa(texto, true);
            let filtros = FiltrosDaPesquisa {
                considerar_documentos: true,
                texto: Some(frase.as_ref()),
                ..Default::default()
            };
            let mut tela = tela_iso(&url, &html);
            tela.codificacao = codificacao;
            let inicial = derivar_pesquisa_em_filtrada(
                PesquisarEm::Processos,
                &instalacao(),
                &tela,
                ("UNIDADE TESTE", ""),
                filtros,
            )
            .unwrap();
            let seguinte = derivar_pagina_em_filtrada(
                PesquisarEm::Processos,
                &instalacao(),
                &tela,
                ("UNIDADE TESTE", ""),
                10,
                filtros,
            )
            .unwrap();
            for (envio, inicio, botao) in [
                (inicial, "hdnInicio=0", true),
                (seguinte, "hdnInicio=10", false),
            ] {
                let corpo = String::from_utf8(envio.corpo().to_vec()).unwrap();
                let pares: Vec<_> = corpo.split('&').collect();
                for (nome, valor) in [
                    ("q=", esperado),
                    ("rdoPesquisarEm=", "rdoPesquisarEm=P"),
                    (
                        "chkSinConsiderarDocumentos=",
                        "chkSinConsiderarDocumentos=S",
                    ),
                    ("hdnInicio=", inicio),
                ] {
                    let encontrados: Vec<_> = pares
                        .iter()
                        .copied()
                        .filter(|par| par.starts_with(nome))
                        .collect();
                    assert_eq!(encontrados, [valor]);
                }
                assert_eq!(pares.contains(&"sbmPesquisar=Pesquisar"), botao);
            }
        }
    }
}
