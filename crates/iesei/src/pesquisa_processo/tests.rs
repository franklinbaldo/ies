use super::*;

#[test]
fn negativo_nao_vaza_para_outro_periodo_ou_unidade() {
    let banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let periodo = Criterios {
        tipo_id: "",
        de: "01/01/2026",
        ate: "31/01/2026",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    assert_eq!(
        coorte(&banco, &origem, "c", &unidade, periodo).unwrap(),
        Coorte::Desconhecida
    );
    registrar_sem_resultado(&banco, &origem, "c", &unidade, periodo).unwrap();
    assert_eq!(
        coorte(&banco, &origem, "c", &unidade, periodo).unwrap(),
        Coorte::Vazia
    );
    for outro in [
        Criterios {
            tipo_id: "73",
            ..periodo
        },
        Criterios { de: "", ..periodo },
        Criterios {
            ate: "30/01/2026",
            ..periodo
        },
    ] {
        assert_eq!(
            coorte(&banco, &origem, "c", &unidade, outro).unwrap(),
            Coorte::Desconhecida
        );
    }
    assert_eq!(
        coorte(
            &banco,
            &origem,
            "c",
            &UnidadeExibida::nova("OUTRA").unwrap(),
            periodo
        )
        .unwrap(),
        Coorte::Desconhecida
    );
}

#[test]
fn pagina_parcial_preserva_faixa_e_identidade() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let criterios = Criterios {
        tipo_id: "73",
        de: "01/01/2026",
        ate: "31/01/2026",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    let fora_sqlite = Pagina {
        numero: 1,
        inicio: 1,
        fim: 1,
        total: u64::MAX,
        ids: vec![],
    };
    assert!(registrar_pagina(&mut banco, &origem, "c", &unidade, criterios, &fora_sqlite).is_err());
    assert!(consultar_pagina(&banco, &origem, "c", &unidade, criterios, u64::MAX).is_err());
    assert!(
        consultar_pagina(
            &banco,
            &origem,
            "c",
            &unidade,
            criterios,
            i64::MAX.unsigned_abs()
        )
        .is_err()
    );
    let pagina = Pagina {
        numero: 1,
        inicio: 1,
        fim: 2,
        total: 4,
        ids: vec!["7".into()],
    };
    assert!(registrar_pagina(&mut banco, &origem, "c", &unidade, criterios, &pagina).is_err());
    assert!(
        consultar_pagina(&banco, &origem, "c", &unidade, criterios, 0)
            .unwrap()
            .is_none()
    );
    crate::documentos_simulados::registrar_processo(
        &banco,
        &origem,
        "c",
        &crate::documentos_simulados::Processo {
            id: "7".into(),
            nup: "00001.000007/2026-00".into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
    registrar_pagina(&mut banco, &origem, "c", &unidade, criterios, &pagina).unwrap();
    assert_eq!(
        consultar_pagina(&banco, &origem, "c", &unidade, criterios, 0).unwrap(),
        Some(pagina)
    );
    assert!(
        consultar_pagina(&banco, &origem, "c", &unidade, criterios, 2)
            .unwrap()
            .is_none()
    );
    assert!(registrar_sem_resultado(&banco, &origem, "c", &unidade, criterios).is_err());
    assert_eq!(
        coorte(&banco, &origem, "c", &unidade, criterios).unwrap(),
        Coorte::Positiva
    );
}

#[test]
fn coorte_contraditoria_preserva_observacoes_e_isola_chave() {
    for zero_primeiro in [true, false] {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let unidade = UnidadeExibida::nova("TESTE").unwrap();
        let criterios = Criterios {
            tipo_id: "73",
            de: "01/01/2026",
            ate: "31/01/2026",
            id_contato: "",
            papel: "",
            descricao: "",
            observacao: "",
        };
        let pagina = Pagina {
            numero: 2,
            inicio: 3,
            fim: 4,
            total: 4,
            ids: vec![],
        };
        if zero_primeiro {
            registrar_sem_resultado(&banco, &origem, "c", &unidade, criterios).unwrap();
        }
        registrar_pagina(&mut banco, &origem, "c", &unidade, criterios, &pagina).unwrap();
        if !zero_primeiro {
            registrar_sem_resultado(&banco, &origem, "c", &unidade, criterios).unwrap();
        }
        assert_eq!(
            coorte(&banco, &origem, "c", &unidade, criterios).unwrap(),
            Coorte::Contraditoria
        );
        assert_eq!(
            consultar_pagina(&banco, &origem, "c", &unidade, criterios, 2).unwrap(),
            Some(pagina)
        );
        for (o, c, u, crit) in [
            (
                Instalacao::interpretar("https://outro.test/sei").unwrap(),
                "c",
                unidade.clone(),
                criterios,
            ),
            (origem.clone(), "outro", unidade.clone(), criterios),
            (
                origem.clone(),
                "c",
                UnidadeExibida::nova("OUTRA").unwrap(),
                criterios,
            ),
            (
                origem.clone(),
                "c",
                unidade.clone(),
                Criterios {
                    tipo_id: "74",
                    ..criterios
                },
            ),
            (
                origem.clone(),
                "c",
                unidade.clone(),
                Criterios {
                    de: "",
                    ..criterios
                },
            ),
            (
                origem.clone(),
                "c",
                unidade.clone(),
                Criterios {
                    ate: "",
                    ..criterios
                },
            ),
        ] {
            assert_eq!(
                coorte(&banco, &o, c, &u, crit).unwrap(),
                Coorte::Desconhecida
            );
        }
    }
}

#[test]
fn texto_processual_distingue_chave_exata_e_campos() {
    let banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let criterio = Criterios {
        tipo_id: "",
        de: "",
        ate: "",
        id_contato: "",
        papel: "",
        descricao: "  Contrato & revisão  ",
        observacao: "",
    };
    registrar_sem_resultado(&banco, &origem, "c", &unidade, criterio).unwrap();
    for (chave, esperado) in [
        (criterio, Coorte::Vazia),
        (
            Criterios {
                descricao: "Contrato & revisão",
                ..criterio
            },
            Coorte::Desconhecida,
        ),
        (
            Criterios {
                descricao: "",
                observacao: criterio.descricao,
                ..criterio
            },
            Coorte::Desconhecida,
        ),
        (
            Criterios {
                observacao: "Nota",
                ..criterio
            },
            Coorte::Desconhecida,
        ),
    ] {
        assert_eq!(
            coorte(&banco, &origem, "c", &unidade, chave).unwrap(),
            esperado
        );
    }
}

#[test]
fn orgaos_isolam_zero_e_paginas_sem_normalizar_ids() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let catalogo = ["0", "01", "1"]
        .into_iter()
        .map(|id| Orgao {
            id: id.into(),
            nome: id.into(),
            selecionado: id == "0",
        })
        .collect::<Vec<_>>();
    registrar_orgaos(&mut banco, &origem, "c", &unidade, &catalogo).unwrap();
    let base = Criterios {
        tipo_id: "",
        de: "",
        ate: "",
        id_contato: "",
        papel: "",
        descricao: "",
        observacao: "",
    };
    let selecionado = CriteriosComOrgaos {
        base,
        orgaos: &["01", "1"],
    };
    let invertido = CriteriosComOrgaos {
        base,
        orgaos: &["1", "01"],
    };
    let outro = CriteriosComOrgaos {
        base,
        orgaos: &["1"],
    };
    registrar_sem_resultado_com_orgaos(&banco, &origem, "c", &unidade, selecionado).unwrap();
    assert_eq!(
        coorte_com_orgaos(&banco, &origem, "c", &unidade, invertido).unwrap(),
        Coorte::Vazia
    );
    assert_eq!(
        coorte_com_orgaos(&banco, &origem, "c", &unidade, outro).unwrap(),
        Coorte::Desconhecida
    );
    let pagina = Pagina {
        numero: 2,
        inicio: 3,
        fim: 4,
        total: 4,
        ids: vec![],
    };
    registrar_pagina_com_orgaos(&mut banco, &origem, "c", &unidade, outro, &pagina).unwrap();
    assert_eq!(
        consultar_pagina_com_orgaos(&banco, &origem, "c", &unidade, outro, 2).unwrap(),
        Some(pagina)
    );
    assert!(
        consultar_pagina_com_orgaos(&banco, &origem, "c", &unidade, selecionado, 2)
            .unwrap()
            .is_none()
    );
}
