use super::*;

pub(super) fn preparar_estado(
    banco: &mut Connection,
    instalacao: &Instalacao,
    estado: EstadoDeBusca,
) {
    banco_cassettes::guardar(
        banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    if matches!(estado, EstadoDeBusca::OrgaosProcessuaisGoias(_)) {
        orgaos_processuais_goias::preparar(banco, instalacao);
        return;
    }
    if matches!(estado, EstadoDeBusca::OrgaosProcessuais { .. }) {
        orgaos_processuais::preparar(banco, instalacao);
        return;
    }
    if let EstadoDeBusca::DocumentalGravada(origem) = estado {
        documental_paginada::preparar(banco, instalacao, origem);
        return;
    }
    if matches!(estado, EstadoDeBusca::ExternoUnico) {
        externo_unico::preparar(banco, instalacao);
        return;
    }
    if matches!(estado, EstadoDeBusca::AvancadaDocumental) {
        avancada_documental::preparar(banco, instalacao);
        return;
    }
    if let EstadoDeBusca::Avancada(caso) | EstadoDeBusca::CatalogoAssunto(caso) = estado {
        avancada::preparar(banco, instalacao, caso);
        return;
    }
    if matches!(estado, EstadoDeBusca::ContatoDocumental(_)) {
        contato_documental::preparar(banco, instalacao);
        return;
    }
    if matches!(estado, EstadoDeBusca::PaginasComContatoDocumental) {
        preparar_paginas(banco, instalacao);
        contato_documental::preparar(banco, instalacao);
        return;
    }
    if matches!(estado, EstadoDeBusca::ContatoProcessual(_)) {
        contato_processual::preparar(banco, instalacao);
        return;
    }
    if matches!(estado, EstadoDeBusca::TextoProcessual(..)) {
        return;
    }
    if matches!(estado, EstadoDeBusca::DocumentoExato) {
        // A identidade e as revisões já pertencem ao mesmo SQLite do anti-IES.
        documento_versoes::guardar(
            banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: "42".into(),
                id_procedimento: "7".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: TERMO_EXATO.into(),
                tipo: "Ofício".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Usuário sintético".into(),
                    unidade: "TESTE".into(),
                    modificacao: "01/11/2026".into(),
                    html_corpo: "<p>Conteúdo de teste</p>".into(),
                }],
            },
        )
        .unwrap();
    } else if matches!(estado, EstadoDeBusca::SemResultado) {
        // Zero explicitamente observado; ausência de registro seria desconhecido.
        iesei::pesquisa_documento::registrar_sem_resultado(
            banco,
            instalacao,
            CENARIO,
            &UnidadeExibida::nova("TESTE").unwrap(),
            Criterios {
                termo: TERMO,
                q: "",
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            },
        )
        .unwrap();
    } else if let EstadoDeBusca::CoorteContraditoria { negativo_primeiro } = estado {
        let negativo = |banco: &Connection| {
            pesquisa_documento::registrar_sem_resultado(
                banco,
                instalacao,
                CENARIO,
                &UnidadeExibida::nova("TESTE").unwrap(),
                Criterios {
                    termo: TERMO_PAGINADO,
                    q: "",
                    numero_proprio: "",
                    nome_na_arvore: "",
                    tipo_documental: "ambos",
                    descricao: "",
                    observacao: "",
                },
            )
            .unwrap();
        };
        if negativo_primeiro {
            negativo(banco);
        }
        preparar_paginas(banco, instalacao);
        if !negativo_primeiro {
            negativo(banco);
        }
    } else if matches!(estado, EstadoDeBusca::TextoDocumental(..)) {
        preparar_paginas(banco, instalacao);
        texto_documental::preparar(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::NumeroDocumental(..)) {
        preparar_paginas(banco, instalacao);
        texto_documental::preparar(banco, instalacao);
        numero_documental::preparar(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::NomeDocumental(..)) {
        preparar_paginas(banco, instalacao);
        texto_documental::preparar(banco, instalacao);
        numero_documental::preparar(banco, instalacao);
        nome_documental::preparar(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::TipoDocumental(..)) {
        preparar_paginas(banco, instalacao);
        tipo_documental::preparar(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::PeriodoProcessual) {
        preparar_periodo_processual(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::PaginasProcessuais) {
        processos::preparar_paginas(banco, instalacao);
    } else if matches!(estado, EstadoDeBusca::PaginasComProcessoDocumental) {
        preparar_paginas(banco, instalacao);
        iesei::documentos_simulados::registrar_processo(
            banco,
            instalacao,
            CENARIO,
            &iesei::documentos_simulados::Processo {
                id: "2011".into(),
                nup: "00002.000011/2026-00".into(),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
    } else if matches!(estado, EstadoDeBusca::TotaisProcessuaisContraditorios) {
        processos::preparar_paginas(banco, instalacao);
        assert_eq!(
            banco
                .execute(
                    "UPDATE pesquisa_processo_pagina SET total=7 WHERE pagina=2 AND descricao=''",
                    [],
                )
                .unwrap(),
            1
        );
    } else if let EstadoDeBusca::CoorteProcessualContraditoria(zero_primeiro) = estado {
        processos::preparar_coorte_contraditoria(banco, instalacao, zero_primeiro);
    } else {
        preparar_paginas(banco, instalacao);
    }
}

fn preparar_periodo_processual(banco: &mut Connection, instalacao: &Instalacao) {
    // Hipótese sintética, não resposta original do SEI.
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for (id, nome) in [("73", "Administrativo"), ("74", "Judicial")] {
        iesei::pesquisa_processo::registrar_tipo(banco, instalacao, CENARIO, &unidade, id, nome)
            .unwrap();
    }
    iesei::pesquisa_processo::registrar_sem_resultado(
        banco,
        instalacao,
        CENARIO,
        &UnidadeExibida::nova("TESTE").unwrap(),
        iesei::pesquisa_processo::Criterios {
            tipo_id: "",
            de: "01/01/2026",
            ate: "31/01/2026",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    for criterios in [
        iesei::pesquisa_processo::Criterios {
            tipo_id: "73",
            de: "",
            ate: "",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        },
        iesei::pesquisa_processo::Criterios {
            tipo_id: "73",
            de: "01/01/2026",
            ate: "31/01/2026",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        },
    ] {
        iesei::pesquisa_processo::registrar_sem_resultado(
            banco, instalacao, CENARIO, &unidade, criterios,
        )
        .unwrap();
    }
}

fn preparar_paginas(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let mut linhas = Vec::new();
    for posicao in 1..=11 {
        let id_documento = (3000 + posicao).to_string();
        documento_versoes::guardar(
            banco,
            CENARIO,
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: id_documento.clone(),
                id_procedimento: (2000 + posicao).to_string(),
                numero_processo: format!("00002.{posicao:06}/2026-00"),
                numero: format!("{:07}", 5000 + posicao),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Pessoa de teste".into(),
                    unidade: "TESTE".into(),
                    modificacao: "12/10/2026".into(),
                    html_corpo: "<p>Registro sintético</p>".into(),
                }],
            },
        )
        .unwrap();
        linhas.push(LinhaPaginada {
            id_documento,
            rotulo: format!("Despacho {posicao}"),
            unidade: Some("TESTE".into()),
            inclusao: Some("12/10/2026".into()),
            id_anexo: None,
        });
    }
    // Goiás, pesquisa-paginas-go#3/#4: total 27.338 e faixa 11–20,
    // com uma linha na segunda página (replay do acervo em 04/11).
    // Números de documentos e conteúdo são sintéticos: isto não é
    // confronto independente dos corpos originais da cassette.
    for pagina in [
        PaginaObservada {
            pagina: 1,
            inicio: 1,
            fim: 10,
            total_declarado: 27_338,
            linhas: linhas[..10].to_vec(),
        },
        PaginaObservada {
            pagina: 2,
            inicio: 11,
            fim: 20,
            total_declarado: 27_338,
            linhas: linhas[10..].to_vec(),
        },
    ] {
        pesquisa_documento::registrar_pagina(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                termo: TERMO_PAGINADO,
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
}
