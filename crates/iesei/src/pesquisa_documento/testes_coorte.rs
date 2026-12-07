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
