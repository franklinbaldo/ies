use super::*;

#[test]
fn criar_assinatura_atomica_preserva_homonimo_e_reverte_falha() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let mut foto = Pagina {
        tipo: Tipo::Assinatura,
        total: 1,
        faixa: Some((1, 1)),
        linhas: vec![Linha {
            numero: "41".into(),
            estado: "Gerado".into(),
            descricao: "Mesmo texto".into(),
        }],
    };
    guardar(&mut banco, &origem, "teste", &foto).unwrap();
    guardar(&mut banco, &origem, "outro", &foto).unwrap();
    assert_eq!(
        acrescentar_assinatura(&banco, &origem, "teste", "Mesmo texto").unwrap(),
        "42"
    );
    foto.total = 2;
    foto.faixa = Some((1, 2));
    foto.linhas.push(Linha {
        numero: "42".into(),
        estado: "Gerado".into(),
        descricao: "Mesmo texto".into(),
    });
    assert_eq!(
        ler(&banco, &origem, "teste", Tipo::Assinatura).unwrap(),
        Some(foto.clone())
    );
    let detalhe = crate::bloco_detalhe::ler(&banco, &origem, "teste", Tipo::Assinatura, "42")
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 0);
    assert_eq!(detalhe.faixa, None);
    assert!(detalhe.itens.is_empty());
    for cenario in ["teste", "outro"] {
        assert_eq!(
            crate::bloco_detalhe::ler(&banco, &origem, cenario, Tipo::Assinatura, "41")
                .unwrap(),
            None
        );
    }
    for tabela in ["sim_bloco_linha", "sim_bloco_detalhe"] {
        banco
            .execute_batch(&format!(
                "CREATE TRIGGER falhar_bloco BEFORE INSERT ON {tabela}
                 BEGIN SELECT RAISE(ABORT, 'falha de teste'); END;"
            ))
            .unwrap();
        assert!(acrescentar_assinatura(&banco, &origem, "teste", "Outro").is_err());
        assert_eq!(
            ler(&banco, &origem, "teste", Tipo::Assinatura).unwrap(),
            Some(foto.clone())
        );
        assert_eq!(
            crate::bloco_detalhe::ler(&banco, &origem, "teste", Tipo::Assinatura, "43").unwrap(),
            None
        );
        banco.execute_batch("DROP TRIGGER falhar_bloco;").unwrap();
    }
    assert_eq!(
        ler(&banco, &origem, "outro", Tipo::Assinatura)
            .unwrap()
            .unwrap()
            .total,
        1
    );
}

#[test]
fn pagina_persiste_sem_inferir_totalidade_e_sem_contaminar_cenarios() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let pagina = Pagina {
        tipo: Tipo::Assinatura,
        total: 11,
        faixa: Some((5, 6)),
        linhas: vec![
            Linha {
                numero: "2195".into(),
                estado: "Gerado".into(),
                descricao: "Teste A".into(),
            },
            Linha {
                numero: "2196".into(),
                estado: "Disponibilizado".into(),
                descricao: "Teste B".into(),
            },
        ],
    };
    guardar(&mut banco, &instalacao, "um", &pagina).unwrap();
    guardar(&mut banco, &instalacao, "um", &pagina).unwrap();
    assert_eq!(
        ler(&banco, &instalacao, "um", Tipo::Assinatura).unwrap(),
        Some(pagina)
    );
    assert_eq!(
        ler(&banco, &instalacao, "outro", Tipo::Assinatura).unwrap(),
        None
    );
    assert_eq!(ler(&banco, &instalacao, "um", Tipo::Interno).unwrap(), None);
}

#[test]
fn duas_paginas_distintas_e_pagina_ausente_nao_e_vazia() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let pagina = |inicio: usize, numero: usize| Pagina {
        tipo: Tipo::Interno,
        total: 4,
        faixa: Some((inicio, inicio + 1)),
        linhas: [numero, numero + 1]
            .into_iter()
            .map(|n| Linha {
                numero: n.to_string(),
                estado: "Gerado".into(),
                descricao: "Teste".into(),
            })
            .collect(),
    };
    let primeira = pagina(1, 1001);
    let segunda = pagina(3, 1003);
    guardar_na_pagina(&mut banco, &instalacao, "um", 1, &primeira).unwrap();
    guardar_na_pagina(&mut banco, &instalacao, "um", 2, &segunda).unwrap();
    guardar_na_pagina(&mut banco, &instalacao, "um", 2, &segunda).unwrap();
    assert_eq!(
        paginas_observadas(&banco, &instalacao, "um", Tipo::Interno).unwrap(),
        vec![1, 2]
    );
    assert_eq!(
        ler(&banco, &instalacao, "um", Tipo::Interno).unwrap(),
        Some(primeira)
    );
    assert_eq!(
        ler_pagina(&banco, &instalacao, "um", Tipo::Interno, 2).unwrap(),
        Some(segunda)
    );
    assert_eq!(
        ler_pagina(&banco, &instalacao, "um", Tipo::Interno, 3).unwrap(),
        None
    );
    assert!(ler_pagina(&banco, &instalacao, "um", Tipo::Interno, 0).is_err());
    assert!(guardar_na_pagina(&mut banco, &instalacao, "um", 0, &pagina(1, 1001)).is_err());
    assert_eq!(
        paginas_observadas(&banco, &instalacao, "outro", Tipo::Interno).unwrap(),
        Vec::<usize>::new()
    );
}

#[test]
fn vazio_observado_e_ausencia_de_observacao_sao_estados_distintos() {
    let mut banco = Connection::open_in_memory().unwrap();
    crate::banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let vazio = Pagina {
        tipo: Tipo::Assinatura,
        total: 0,
        faixa: None,
        linhas: vec![],
    };
    assert_eq!(
        ler(&banco, &instalacao, "um", Tipo::Assinatura).unwrap(),
        None
    );
    guardar(&mut banco, &instalacao, "um", &vazio).unwrap();
    assert_eq!(
        ler(&banco, &instalacao, "um", Tipo::Assinatura).unwrap(),
        Some(vazio)
    );
    let nao_conferido = Pagina {
        tipo: Tipo::Assinatura,
        total: 10,
        faixa: Some((2, 4)),
        linhas: vec![],
    };
    assert!(guardar(&mut banco, &instalacao, "um", &nao_conferido).is_err());
}
