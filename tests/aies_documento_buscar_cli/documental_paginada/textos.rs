use super::*;

#[path = "goias_texto.rs"]
mod goias_texto;
#[path = "pen3_texto.rs"]
mod pen3_texto;

#[derive(Clone, Copy)]
pub(crate) enum Caso {
    GoiasDescricao,
    GoiasObservacao,
    GoiasCgeDescricao,
    GoiasCgeObservacao,
    Pen3Descricao,
    Pen3Observacao,
    Pen3Ambos,
}

fn zero(base: Gravacao, post: &'static [&'static str]) -> Gravacao {
    Gravacao {
        post,
        total: 0,
        faixas: &[],
        processos: &[],
        ..base
    }
}

pub(super) fn gravacao(caso: Caso) -> Gravacao {
    let goias = Gravacao {
        texto: "",
        periodo_geracao: Some((goias_texto::DE, goias_texto::ATE)),
        ..InstalacaoGravada::Goias.gravacao()
    };
    let cge = InstalacaoGravada::GoiasRestrito.gravacao();
    let pen3 = Gravacao {
        texto: "",
        ..InstalacaoGravada::Pen3.gravacao()
    };
    match caso {
        Caso::GoiasDescricao => Gravacao {
            descricao: goias_texto::DESCRICAO,
            deslocamento_identidades: 200,
            post: &[
                goias_texto::POST_DESCRICAO_P1,
                goias_texto::POST_DESCRICAO_P2,
            ],
            total: goias_texto::TOTAL_DESCRICAO,
            faixas: &goias_texto::FAIXAS_DESCRICAO,
            processos: &goias_texto::PROCESSOS_DESCRICAO,
            ..goias
        },
        Caso::GoiasObservacao => zero(
            Gravacao {
                observacao: goias_texto::OBSERVACAO,
                ..goias
            },
            &[goias_texto::POST_OBSERVACAO_ZERO],
        ),
        Caso::GoiasCgeDescricao => zero(
            Gravacao {
                descricao: goias_texto::DESCRICAO,
                ..cge
            },
            &[goias_texto::POST_CGE_DESCRICAO_ZERO],
        ),
        Caso::GoiasCgeObservacao => zero(
            Gravacao {
                observacao: goias_texto::OBSERVACAO,
                ..cge
            },
            &[goias_texto::POST_CGE_OBSERVACAO_ZERO],
        ),
        Caso::Pen3Descricao => Gravacao {
            descricao: pen3_texto::DESCRICAO,
            deslocamento_identidades: 300,
            post: &[pen3_texto::POST_DESCRICAO_P1],
            total: pen3_texto::TOTAL_DESCRICAO,
            faixas: pen3_texto::FAIXAS_DESCRICAO,
            processos: pen3_texto::PROCESSOS_DESCRICAO,
            ..pen3
        },
        Caso::Pen3Observacao => zero(
            Gravacao {
                observacao: pen3_texto::OBSERVACAO,
                ..pen3
            },
            &[pen3_texto::POST_OBSERVACAO_ZERO],
        ),
        Caso::Pen3Ambos => zero(
            Gravacao {
                descricao: pen3_texto::DESCRICAO,
                observacao: pen3_texto::OBSERVACAO,
                ..pen3
            },
            &[pen3_texto::POST_DESCRICAO_OBSERVACAO_ZERO],
        ),
    }
}

#[test]
fn goias_descricao_preserva_o_filtro_e_a_faixa_da_segunda_pagina() {
    let origem = InstalacaoGravada::Texto(Caso::GoiasDescricao);
    conferir_cli(origem, 0);
    conferir_cli(origem, 1);
}

#[test]
fn goias_observacao_e_filtros_cge_conferem_zero_explicito() {
    for caso in [
        Caso::GoiasObservacao,
        Caso::GoiasCgeDescricao,
        Caso::GoiasCgeObservacao,
    ] {
        conferir_cli(InstalacaoGravada::Texto(caso), 0);
    }
}

#[test]
fn pen3_descricao_e_observacao_preservam_resultados_diferentes() {
    for caso in [Caso::Pen3Descricao, Caso::Pen3Observacao, Caso::Pen3Ambos] {
        conferir_cli(InstalacaoGravada::Texto(caso), 0);
    }
}

#[test]
fn posts_originais_isolam_os_campos_no_mesmo_sqlite() {
    for (base, grupo) in [
        (
            InstalacaoGravada::GoiasRestrito,
            &[
                Caso::GoiasDescricao,
                Caso::GoiasObservacao,
                Caso::GoiasCgeDescricao,
                Caso::GoiasCgeObservacao,
            ][..],
        ),
        (
            InstalacaoGravada::Pen3,
            &[Caso::Pen3Descricao, Caso::Pen3Observacao, Caso::Pen3Ambos][..],
        ),
    ] {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(base.gravacao().origem).unwrap();
        preparar_estado(
            &mut banco,
            &instalacao,
            EstadoDeBusca::DocumentalGravada(base),
        );
        for caso in grupo {
            preparar(&mut banco, &instalacao, InstalacaoGravada::Texto(*caso));
        }
        let buscar = |corpo: &str| {
            anti_ies::pesquisa_documento::responder_pesquisa(
                "POST",
                "/sei/controlador.php?acao=protocolo_pesquisar",
                corpo,
                &banco,
                &instalacao,
                CENARIO,
            )
        };
        for caso in grupo {
            let gravado = gravacao(*caso);
            for (indice, &post) in gravado.post.iter().enumerate() {
                let resposta = buscar(post);
                assert_eq!(resposta.estado, anti_ies::Estado::Ok);
                if gravado.total == 0 {
                    assert!(resposta.corpo.contains("class='pesquisaSemResultado'"));
                } else {
                    assert_eq!(
                        resposta
                            .corpo
                            .matches("class='pesquisaTituloRegistro'")
                            .count(),
                        gravado.processos[indice].len(),
                    );
                    if matches!(caso, Caso::GoiasDescricao) && indice == 1 {
                        for deslocamento in goias_texto::OFFSETS_DESCRICAO_P2 {
                            assert!(
                                resposta
                                    .corpo
                                    .contains(&format!("javascript:navegar('{deslocamento}')"))
                            );
                        }
                    }
                }
                let divergente = post.replace("Pesquisa=teste", "Pesquisa=diferente-do-gravado");
                assert_ne!(divergente, post);
                assert_eq!(
                    buscar(&divergente).estado,
                    anti_ies::Estado::DadosInsuficientes
                );
            }
        }
    }
}

#[test]
fn periodo_de_geracao_sem_texto_isola_paginacao_e_zero_sinteticos() {
    let origem = InstalacaoGravada::GoiasRestrito;
    let gravada = origem.gravacao();
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(gravada.origem).unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::DocumentalGravada(origem),
    );
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let escopo = Escopo {
        instalacao: &instalacao,
        cenario: CENARIO,
        unidade: &unidade,
    };
    let ids = [goias_cge::ORGAO_ID];
    let (de, ate) = gravada.periodo_geracao.unwrap();
    let original = pesquisa_avancada_documental::Criterios {
        orgaos: &ids,
        q: gravada.texto,
        de,
        ate,
        restringe: true,
        descricao: "",
        observacao: "",
    };
    let sem_texto = pesquisa_avancada_documental::Criterios { q: "", ..original };
    let post = |indice: usize| gravada.post[indice].replace("q=oficio", "q=");
    let buscar = |banco: &Connection, corpo: &str| {
        anti_ies::pesquisa_documento::responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            corpo,
            banco,
            &instalacao,
            CENARIO,
        )
    };
    assert_eq!(
        buscar(&banco, &post(0)).estado,
        anti_ies::Estado::DadosInsuficientes
    );
    // Dados sintéticos distintos da observação original: mesma identidade
    // de documentos, uma coorte nova de apenas onze resultados.
    for inicio in [0, 10] {
        let mut pagina =
            pesquisa_avancada_documental::consultar_pagina(&banco, escopo, original, inicio)
                .unwrap()
                .unwrap();
        pagina.total_declarado = 11;
        if inicio == 10 {
            pagina.fim = 11;
            pagina.linhas.truncate(1);
        }
        pesquisa_avancada_documental::guardar_pagina(&mut banco, escopo, sem_texto, &pagina)
            .unwrap();
    }
    for (indice, linhas) in [(0, 10), (1, 1)] {
        let resposta = buscar(&banco, &post(indice));
        assert_eq!(resposta.estado, anti_ies::Estado::Ok);
        assert_eq!(
            resposta
                .corpo
                .matches("class='pesquisaTituloRegistro'")
                .count(),
            linhas
        );
    }
    let ampla = pesquisa_avancada_documental::Criterios {
        restringe: false,
        ..sem_texto
    };
    pesquisa_avancada_documental::guardar_zero(&banco, escopo, ampla).unwrap();
    let sem_caixa = post(0).replace("&chkSinRestringirOrgao=S", "");
    let resposta = buscar(&banco, &sem_caixa);
    assert_eq!(resposta.estado, anti_ies::Estado::Ok);
    assert!(resposta.corpo.contains("class='pesquisaSemResultado'"));
    assert_eq!(
        buscar(&banco, &post(0).replace("07%2F12%2F2026", "06%2F12%2F2026")).estado,
        anti_ies::Estado::DadosInsuficientes
    );
    assert_eq!(
        buscar(&banco, gravada.post[1])
            .corpo
            .matches("class='pesquisaTituloRegistro'")
            .count(),
        10
    );
}

#[test]
fn migracao_periodo_preserva_paginas_de_descricao_e_observacao() {
    let migracao =
        include_str!("../../../crates/iesei/migrations/0070_pesquisa_documental_periodo.sql");
    let banco = Connection::open_in_memory().unwrap();
    let (esquema_anterior, _) = banco_cassettes::ESQUEMA.split_once(migracao).unwrap();
    banco.execute_batch(esquema_anterior).unwrap();
    banco
        .execute_batch(
            "INSERT INTO pesquisa_avancada_documental_pagina
                (chave, origem, cenario, unidade, orgaos, restringe, q, data_inicio,
                 data_fim, descricao, observacao, pagina, inicio, fim, total)
             VALUES
                (101, 'origem', 'cenario', 'unidade', 'orgao', 1, '',
                 '01/01/2026', '07/12/2026', 'D', '', 1, 1, 1, 1),
                (102, 'origem', 'cenario', 'unidade', 'orgao', 1, '',
                 '01/01/2026', '07/12/2026', '', 'O', 1, 1, 1, 1);
             INSERT INTO pesquisa_avancada_documental_linha
                (chave, posicao, id_documento, rotulo)
             VALUES (101, 0, '007', 'D'), (102, 0, '7', 'O');",
        )
        .unwrap();
    banco.execute_batch(migracao).unwrap();
    let preservadas: i64 = banco
        .query_row(
            "SELECT count(*) FROM pesquisa_avancada_documental_pagina p
             JOIN pesquisa_avancada_documental_linha l USING (chave)
             WHERE (p.chave=101 AND p.descricao='D' AND p.observacao=''
                    AND l.id_documento='007')
                OR (p.chave=102 AND p.descricao='' AND p.observacao='O'
                    AND l.id_documento='7')",
            [],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(preservadas, 2);
}
