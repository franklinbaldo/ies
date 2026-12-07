use super::*;

#[test]
fn coorte_contraditoria_respeita_todas_as_dimensoes_da_chave() {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let outra_origem = Instalacao::interpretar("https://outro.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let outra_unidade = UnidadeExibida::nova("OUTRA").unwrap();
    for negativo_primeiro in [true, false] {
        for numero in [1, 2] {
            let mut banco = Connection::open_in_memory().unwrap();
            crate::banco_cassettes::iniciar(&banco).unwrap();
            let negativo = |banco: &Connection| {
                registrar_sem_resultado(
                    banco,
                    &origem,
                    "cenario",
                    &unidade,
                    Criterios {
                        termo: "termo",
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
                negativo(&banco);
            }
            let inicio = u64::from(numero - 1) * 10 + 1;
            registrar_pagina(
                &mut banco,
                &origem,
                "cenario",
                &unidade,
                Criterios {
                    termo: "termo",
                    q: "",
                    numero_proprio: "",
                    nome_na_arvore: "",
                    tipo_documental: "ambos",
                    descricao: "",
                    observacao: "",
                },
                &PaginaObservada {
                    pagina: numero,
                    inicio,
                    fim: inicio + 9,
                    total_declarado: 20,
                    linhas: vec![],
                },
            )
            .unwrap();
            if !negativo_primeiro {
                negativo(&banco);
            }
            assert!(matches!(
                consultar(
                    &banco,
                    &origem,
                    "cenario",
                    &unidade,
                    Criterios {
                        termo: "termo",
                        q: "",
                        numero_proprio: "",
                        nome_na_arvore: "",
                        tipo_documental: "ambos",
                        descricao: "",
                        observacao: "",
                    }
                ),
                Err(ErroPesquisaDocumento::CoorteContraditoria)
            ));
            for (o, c, u, t) in [
                (&outra_origem, "cenario", &unidade, "termo"),
                (&origem, "outro", &unidade, "termo"),
                (&origem, "cenario", &outra_unidade, "termo"),
                (&origem, "cenario", &unidade, "outro"),
            ] {
                registrar_sem_resultado(
                    &banco,
                    o,
                    c,
                    u,
                    Criterios {
                        termo: t,
                        q: "",
                        numero_proprio: "",
                        nome_na_arvore: "",
                        tipo_documental: "ambos",
                        descricao: "",
                        observacao: "",
                    },
                )
                .unwrap();
                assert_eq!(
                    consultar(
                        &banco,
                        o,
                        c,
                        u,
                        Criterios {
                            termo: t,
                            q: "",
                            numero_proprio: "",
                            nome_na_arvore: "",
                            tipo_documental: "ambos",
                            descricao: "",
                            observacao: "",
                        }
                    )
                    .unwrap(),
                    Some(Resultado::SemResultado)
                );
            }
        }
    }
}

#[test]
fn registro_idempotente_e_ausencia_nao_inferida() {
    let banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    assert!(
        consultar(
            &banco,
            &origem,
            "cenario",
            &unidade,
            Criterios {
                termo: "sem",
                q: "",
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            }
        )
        .unwrap()
        .is_none()
    );
    registrar_sem_resultado(
        &banco,
        &origem,
        "cenario",
        &unidade,
        Criterios {
            termo: "sem",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    registrar_sem_resultado(
        &banco,
        &origem,
        "cenario",
        &unidade,
        Criterios {
            termo: "sem",
            q: "",
            numero_proprio: "",
            nome_na_arvore: "",
            tipo_documental: "ambos",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    assert_eq!(
        consultar(
            &banco,
            &origem,
            "cenario",
            &unidade,
            Criterios {
                termo: "sem",
                q: "",
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            }
        )
        .unwrap(),
        Some(Resultado::SemResultado)
    );
    assert!(
        consultar(
            &banco,
            &origem,
            "cenario",
            &unidade,
            Criterios {
                termo: "outro",
                q: "",
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            }
        )
        .unwrap()
        .is_none()
    );
    assert!(
        consultar(
            &banco,
            &origem,
            "cenario",
            &UnidadeExibida::nova("OUTRA").unwrap(),
            Criterios {
                termo: "sem",
                q: "",
                numero_proprio: "",
                nome_na_arvore: "",
                tipo_documental: "ambos",
                descricao: "",
                observacao: "",
            }
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn texto_documental_isola_descricao_observacao_e_pagina() {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let base = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "007",
        observacao: "",
    };
    let outro = Criterios {
        descricao: "",
        observacao: "007",
        ..base
    };
    let combinado = Criterios {
        observacao: "007",
        ..base
    };
    let lexical = Criterios {
        descricao: "7",
        ..base
    };
    registrar_sem_resultado(&banco, &origem, "c", &unidade, outro).unwrap();
    registrar_pagina(
        &mut banco,
        &origem,
        "c",
        &unidade,
        base,
        &PaginaObservada {
            pagina: 2,
            inicio: 11,
            fim: 20,
            total_declarado: 20,
            linhas: vec![],
        },
    )
    .unwrap();
    for (criterios, esperado) in [
        (base, Coorte::Positiva),
        (outro, Coorte::Vazia),
        (combinado, Coorte::Desconhecida),
        (lexical, Coorte::Desconhecida),
    ] {
        assert_eq!(
            coorte(&banco, &origem, "c", &unidade, criterios).unwrap(),
            esperado
        );
        assert_eq!(
            consultar_por_inicio(&banco, &origem, "c", &unidade, criterios, 10)
                .unwrap()
                .is_some(),
            esperado == Coorte::Positiva
        );
    }
    assert!(
        consultar_pagina(&banco, &origem, "c", &unidade, base, 1)
            .unwrap()
            .is_none()
    );
}

// Cervo R509: candidato test-only para anexar a
// crates/iesei/src/pesquisa_documento/testes_coorte.rs, blob 92d0121a.
// Sintético: não é replay de SEI real.
#[test]
fn texto_documental_regrava_so_as_linhas_da_pagina_exata() {
    use crate::documento_versoes::{self, DocumentoSimulado, Revisao};
    use std::num::NonZeroU32;

    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    banco.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    let base = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: "",
        tipo_documental: "ambos",
        descricao: "007",
        observacao: "A & B",
    };
    let chaves = [
        base,
        Criterios {
            descricao: "7",
            ..base
        },
        Criterios {
            observacao: "B & A",
            ..base
        },
        Criterios {
            descricao: "A & B",
            observacao: "007",
            ..base
        },
    ];
    let mut linhas = Vec::new();
    for posicao in 1..=17 {
        let id_documento = format!("{posicao:04}");
        documento_versoes::guardar(
            &mut banco,
            "c",
            &DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: id_documento.clone(),
                id_procedimento: posicao.to_string(),
                numero_processo: format!("00002.{posicao:06}/2026-00"),
                numero: format!("{:07}", 5000 + posicao),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "Pessoa de ensaio".into(),
                    unidade: "TESTE".into(),
                    modificacao: "07/12/2026".into(),
                    html_corpo: "<p>Documento sintético</p>".into(),
                }],
            },
        )
        .unwrap();
        linhas.push(LinhaPaginada {
            id_documento,
            rotulo: format!("Despacho {posicao}"),
            unidade: Some("TESTE".into()),
            inclusao: Some("07/12/2026".into()),
            id_anexo: None,
        });
    }

    let mut esperadas = Vec::new();
    for criterios in chaves {
        for numero in [1_u32, 2] {
            let inicio = u64::from(numero - 1) * 10 + 1;
            let indice = esperadas.len() * 2;
            let pagina = PaginaObservada {
                pagina: numero,
                inicio,
                fim: inicio + 9,
                total_declarado: 20,
                linhas: vec![linhas[indice + 1].clone(), linhas[indice].clone()],
            };
            registrar_pagina(&mut banco, &origem, "c", &unidade, criterios, &pagina).unwrap();
            esperadas.push((criterios, pagina));
        }
    }

    let conferir = |banco: &Connection, esperadas: &[(Criterios<'_>, PaginaObservada)]| {
        for (criterios, pagina) in esperadas {
            assert_eq!(
                consultar_pagina(banco, &origem, "c", &unidade, *criterios, pagina.pagina)
                    .unwrap()
                    .as_ref(),
                Some(pagina)
            );
            assert_eq!(
                consultar_por_inicio(banco, &origem, "c", &unidade, *criterios, pagina.inicio - 1)
                    .unwrap()
                    .as_ref(),
                Some(pagina)
            );
        }
    };
    conferir(&banco, &esperadas);

    // Menos linhas que antes: não basta sobrescrever a posição zero.
    esperadas[0].1.linhas = vec![linhas[16].clone()];
    registrar_pagina(&mut banco, &origem, "c", &unidade, base, &esperadas[0].1).unwrap();
    conferir(&banco, &esperadas);

    // A segunda linha órfã falha depois de apagar a página e inserir a primeira.
    // O rollback deve restituir cabeçalho e linhas, sem afetar as sete vizinhas.
    let mut invalida = esperadas[0].1.clone();
    invalida.total_declarado = 21;
    invalida.linhas = vec![
        linhas[0].clone(),
        LinhaPaginada {
            id_documento: "999999".into(),
            ..linhas[1].clone()
        },
    ];
    assert!(matches!(
        registrar_pagina(&mut banco, &origem, "c", &unidade, base, &invalida),
        Err(ErroPesquisaDocumento::Sqlite(_))
    ));
    conferir(&banco, &esperadas);
}

#[test]
fn coorte_documental_recusa_totais_distintos_sem_apagar_paginas() {
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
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
        for numero in [1, 2] {
            registrar_pagina(
                &mut banco,
                &origem,
                "c",
                &unidade,
                criterios,
                &pagina(numero, 20),
            )
            .unwrap();
        }
    }
    for total in [21, 20] {
        registrar_pagina(
            &mut banco,
            &origem,
            "c",
            &unidade,
            base,
            &pagina(2, total),
        )
        .unwrap();
        let estado = coorte(&banco, &origem, "c", &unidade, base);
        if total == 21 {
            assert!(matches!(
                estado,
                Err(ErroPesquisaDocumento::CoorteContraditoria)
            ));
        } else {
            assert_eq!(estado.unwrap(), Coorte::Positiva);
        }
        assert_eq!(
            coorte(&banco, &origem, "c", &unidade, vizinho).unwrap(),
            Coorte::Positiva
        );
        for numero in [1, 2] {
            let esperado = if numero == 1 { 20 } else { total };
            assert_eq!(
                consultar_pagina(&banco, &origem, "c", &unidade, base, numero)
                    .unwrap()
                    .unwrap()
                    .total_declarado,
                esperado
            );
        }
    }
}
