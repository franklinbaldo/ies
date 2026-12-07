use super::*;

#[test]
fn pagina_documental_exige_ancora_na_primeira_posicao() {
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

    for (termo, inicio, total, esperado_zero, esperado_dez) in [
        ("integra", 1, 20, Estado::Ok, Estado::Ok),
        (
            "deslocada",
            2,
            20,
            Estado::DadosInsuficientes,
            Estado::DadosInsuficientes,
        ),
        (
            "divergente",
            1,
            21,
            Estado::DadosInsuficientes,
            Estado::DadosInsuficientes,
        ),
    ] {
        for pagina in [
            PaginaObservada {
                pagina: 1,
                inicio,
                fim: 10,
                total_declarado: total,
                linhas: vec![],
            },
            PaginaObservada {
                pagina: 2,
                inicio: 11,
                fim: 20,
                total_declarado: 20,
                linhas: vec![],
            },
        ] {
            registrar_pagina(
                &mut banco,
                &instalacao,
                "cenario",
                &unidade,
                Criterios {
                    termo,
                    q: "",
                    numero_proprio: "",
                    nome_na_arvore: "",
                    tipo_documental: "ambos",
                    descricao: "",
                    observacao: "",
                },
                &pagina,
            )
            .unwrap();
        }
        for (offset, esperado) in [(0, esperado_zero), (10, esperado_dez)] {
            let resposta = responder_pesquisa(
                "POST",
                "/sei/controlador.php?acao=protocolo_pesquisar",
                &format!(
                    "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa={termo}&hdnInicio={offset}"
                ),
                &banco,
                &instalacao,
                "cenario",
            );
            assert_eq!(resposta.estado, esperado, "{termo}/{offset}");
            assert!(!resposta.corpo.contains("pesquisaSemResultado"));
        }
    }

    // Critérios exclusivos de processo não podem herdar uma página documental.
    for deslocamento in [0, 10] {
        verificar_filtros_processuais(&banco, &instalacao, "integra", deslocamento, false);
    }
    iesei::pesquisa_documento::registrar_sem_resultado(
        &banco,
        &instalacao,
        "cenario",
        &unidade,
        iesei::pesquisa_documento::Criterios {
            termo: "vazia",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    verificar_filtros_processuais(&banco, &instalacao, "vazia", 0, true);
}

fn verificar_filtros_processuais(
    banco: &Connection,
    instalacao: &Instalacao,
    termo: &str,
    deslocamento: u64,
    vazio: bool,
) {
    let base = format!(
        "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa={termo}&hdnInicio={deslocamento}"
    );
    for (extra, esperado) in [
        ("", Estado::Ok),
        ("&txtNumeroDocumentoPesquisa=", Estado::Ok),
        ("&txtNomeArvoreDocumentoPesquisa=", Estado::Ok),
        (
            "&txtNumeroDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
            Estado::Ok,
        ),
        (
            "&txtNumeroDocumentoPesquisa=007",
            Estado::DadosInsuficientes,
        ),
        ("&txtNumeroDocumentoPesquisa=+", Estado::DadosInsuficientes),
        (
            "&txtNumeroDocumentoPesquisa=%00",
            Estado::DadosInsuficientes,
        ),
        ("&txtNumeroDocumentoPesquisa", Estado::DadosInsuficientes),
        (
            "&txtNumeroDocumentoPesquisa=%ZZ",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=&txtNumeroDocumentoPesquisa",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=&txtNumeroDocumentoPesquisa=",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=contrato",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=+",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=%ZZ",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=&txtNomeArvoreDocumentoPesquisa=",
            Estado::DadosInsuficientes,
        ),
        ("&txtDescricaoPesquisa=", Estado::Ok),
        ("&txtObservacaoPesquisa=", Estado::Ok),
        ("&txtDescricaoPesquisa=&txtObservacaoPesquisa=", Estado::Ok),
        ("&txtDescricaoPesquisa=contrato", Estado::DadosInsuficientes),
        (
            "&txtObservacaoPesquisa=contrato",
            Estado::DadosInsuficientes,
        ),
        ("&txtDescricaoPesquisa=+", Estado::DadosInsuficientes),
        ("&txtObservacaoPesquisa=%20", Estado::DadosInsuficientes),
        (
            "&txtDescricaoPesquisa=&txtDescricaoPesquisa",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtObservacaoPesquisa=&txtObservacaoPesquisa=",
            Estado::DadosInsuficientes,
        ),
        ("&txtDescricaoPesquisa", Estado::DadosInsuficientes),
        ("&txtObservacaoPesquisa=%ZZ", Estado::DadosInsuficientes),
    ] {
        let resposta = responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!("{base}{extra}"),
            banco,
            instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, esperado, "{termo}/{deslocamento}/{extra}");
        assert_eq!(
            resposta.corpo.contains("pesquisaSemResultado"),
            vazio && esperado == Estado::Ok,
            "{termo}/{deslocamento}/{extra}"
        );
    }
}

#[test]
fn nome_na_arvore_e_numero_proprio_nao_compartilham_coorte_negativa() {
    use iesei::pesquisa_documento::{Criterios, registrar_sem_resultado};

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
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "cenario",
        &unidade,
        Criterios {
            termo: "",
            q: "",
            numero_proprio: "007",
            nome_na_arvore: "Parecer",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();

    let base = "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=&selOrgaoPesquisa%5B%5D=0&hdnInicio=0";
    for (extra, esperado) in [
        (
            "&txtNumeroDocumentoPesquisa=007&txtNomeArvoreDocumentoPesquisa=Parecer",
            Estado::Ok,
        ),
        (
            "&txtNumeroDocumentoPesquisa=007",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNomeArvoreDocumentoPesquisa=Parecer",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=7&txtNomeArvoreDocumentoPesquisa=Parecer",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=007&txtNomeArvoreDocumentoPesquisa=Parecer&txtNomeArvoreDocumentoPesquisa=",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=007&txtNomeArvoreDocumentoPesquisa=%00",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtNumeroDocumentoPesquisa=007&txtNomeArvoreDocumentoPesquisa=%ZZ",
            Estado::DadosInsuficientes,
        ),
    ] {
        let resposta = responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!("{base}{extra}"),
            &banco,
            &instalacao,
            "cenario",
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
fn coorte_parcial_nao_redireciona_para_documento_exato() {
    use iesei::documento_versoes::{DocumentoSimulado, Revisao, guardar};
    use iesei::pesquisa_documento::{Criterios, PaginaObservada, registrar_pagina};
    use std::num::NonZeroU32;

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
    guardar(
        &mut banco,
        "cenario",
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "21".into(),
            id_procedimento: "10".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: "007".into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "TESTE".into(),
                unidade: "TESTE".into(),
                modificacao: "06/12/2026".into(),
                html_corpo: "Teste".into(),
            }],
        },
    )
    .unwrap();

    let buscar = |banco: &Connection, offset: u64| {
        responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=007&hdnInicio={offset}"
            ),
            banco,
            &instalacao,
            "cenario",
        )
    };
    let criterios = Criterios {
        termo: "007",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "",
        observacao: "",
    };
    let pagina = PaginaObservada {
        pagina: 2,
        inicio: 11,
        fim: 20,
        total_declarado: 20,
        linhas: vec![],
    };
    // Uma coorte em outro escopo não elimina o fallback legado.
    registrar_pagina(
        &mut banco,
        &instalacao,
        "cenario",
        &unidade,
        Criterios {
            tipo_documental: "gerados",
            descricao: "",
            observacao: "",
            ..criterios
        },
        &pagina,
    )
    .unwrap();
    let exato = buscar(&banco, 0);
    assert_eq!(exato.estado, Estado::Redirecionamento);
    assert!(exato.localizacao.unwrap().contains("id_documento=21&"));

    // A mesma coorte já tem uma lista observada, mas não sua primeira página.
    registrar_pagina(
        &mut banco,
        &instalacao,
        "cenario",
        &unidade,
        criterios,
        &pagina,
    )
    .unwrap();
    for offset in [0, 10] {
        let resposta = buscar(&banco, offset);
        assert_eq!(resposta.estado, Estado::DadosInsuficientes);
        assert!(resposta.localizacao.is_none());
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }
    registrar_pagina(
        &mut banco,
        &instalacao,
        "cenario",
        &unidade,
        criterios,
        &PaginaObservada {
            pagina: 1,
            inicio: 1,
            fim: 10,
            ..pagina
        },
    )
    .unwrap();
    for offset in [0, 10] {
        assert_eq!(buscar(&banco, offset).estado, Estado::Ok);
    }
}

#[test]
fn descricao_e_observacao_documentais_preservam_eco_e_isolamento() {
    use iesei::pesquisa_documento::{Criterios, registrar_sem_resultado};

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
    registrar_sem_resultado(
        &banco,
        &instalacao,
        "cenario",
        &unidade,
        Criterios {
            termo: "",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "007",
            observacao: "A & B",
        },
    )
    .unwrap();
    let base = "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=&selOrgaoPesquisa%5B%5D=0&hdnInicio=0";
    for (filtros, esperado) in [
        (
            "&txtDescricaoPesquisa=007&txtObservacaoPesquisa=A+%26+B",
            Estado::Ok,
        ),
        ("&txtDescricaoPesquisa=007", Estado::DadosInsuficientes),
        (
            "&txtDescricaoPesquisa=7&txtObservacaoPesquisa=A+%26+B",
            Estado::DadosInsuficientes,
        ),
        (
            "&txtDescricaoPesquisa=A+%26+B&txtObservacaoPesquisa=007",
            Estado::DadosInsuficientes,
        ),
    ] {
        let resposta = responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!("{base}{filtros}"),
            &banco,
            &instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, esperado, "{filtros}");
        assert_eq!(
            resposta.corpo.contains("pesquisaSemResultado"),
            esperado == Estado::Ok
        );
        if esperado == Estado::Ok {
            assert!(resposta.corpo.contains(
                "name=\"txtDescricaoPesquisa\" id=\"txtDescricaoPesquisa\" maxlength=\"250\" value=\"007\""
            ));
            assert!(resposta.corpo.contains(
                "name=\"txtObservacaoPesquisa\" id=\"txtObservacaoPesquisa\" maxlength=\"250\" value=\"A &amp; B\""
            ));
        }
    }
}

// R513: acrescentar ao módulo tests/ancora_documental.rs (candidato não compilado).
#[test]
fn texto_documental_preserva_eco_nas_duas_paginas_positivas() {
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
    let criterios = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "007",
        observacao: "A & B",
    };
    for (pagina, inicio, fim) in [(1, 1, 10), (2, 11, 20)] {
        registrar_pagina(
            &mut banco,
            &instalacao,
            "cenario",
            &unidade,
            criterios,
            &PaginaObservada {
                pagina,
                inicio,
                fim,
                total_declarado: 20,
                linhas: vec![],
            },
        )
        .unwrap();
    }

    for (offset, faixa) in [(0, "Exibindo 1 - 10 de 20"), (10, "Exibindo 11 - 20 de 20")] {
        let resposta = responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            &format!(
                "rdoPesquisarEm=D&chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S&txtProtocoloPesquisa=&selOrgaoPesquisa%5B%5D=0&txtDescricaoPesquisa=007&txtObservacaoPesquisa=A+%26+B&hdnInicio={offset}"
            ),
            &banco,
            &instalacao,
            "cenario",
        );
        assert_eq!(resposta.estado, Estado::Ok, "{offset}");
        assert!(resposta.corpo.contains(faixa), "{offset}");
        assert!(!resposta.corpo.contains("pesquisaSemResultado"), "{offset}");
        assert!(
            resposta.corpo.contains(
                "name=\"txtDescricaoPesquisa\" id=\"txtDescricaoPesquisa\" maxlength=\"250\" value=\"007\""
            ),
            "{offset}"
        );
        assert!(
            resposta.corpo.contains(
                "name=\"txtObservacaoPesquisa\" id=\"txtObservacaoPesquisa\" maxlength=\"250\" value=\"A &amp; B\""
            ),
            "{offset}"
        );
    }
}
