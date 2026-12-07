//! POSTs originais e listas observadas para os órgãos geradores em Goiás.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_avancada;
use iesei::pesquisa_processo::{
    Criterios, CriteriosComOrgaos, Orgao, Pagina, registrar_orgaos, registrar_pagina_com_orgaos,
    registrar_sem_resultado_com_orgaos,
};

#[path = "orgaos_processuais/goias.rs"]
mod goias;
#[path = "orgaos_processuais/goias_restrito.rs"]
mod goias_restrito;

#[derive(Clone, Copy)]
pub(super) enum Caso {
    Cge,
    Abc,
    Conjunto,
    CgeInclusao,
    AbcInclusao,
    CgeRestrito,
    AbcRestrito,
}

struct Gravacao {
    orgaos: &'static [&'static str],
    post: &'static [&'static str],
    total: u64,
    faixas: &'static [(u64, u64)],
    processos: &'static [&'static [u64]],
}

impl Caso {
    fn restringe(self) -> bool {
        matches!(self, Self::CgeRestrito | Self::AbcRestrito)
    }

    fn inclusao_explicita(self) -> bool {
        matches!(self, Self::CgeInclusao | Self::AbcInclusao) || self.restringe()
    }

    fn gravacao(self) -> Gravacao {
        match self {
            Self::Cge | Self::CgeInclusao | Self::CgeRestrito => Gravacao {
                orgaos: &[goias::CGE_ID],
                post: if self.restringe() {
                    &[goias_restrito::POST_CGE_P1, goias_restrito::POST_CGE_P2]
                } else {
                    &[goias::POST_CGE_P1, goias::POST_CGE_P2]
                },
                total: goias::TOTAL_CGE,
                faixas: &goias::FAIXAS_CGE,
                processos: &goias::PROCESSOS_CGE,
            },
            Self::Abc | Self::AbcInclusao | Self::AbcRestrito => Gravacao {
                orgaos: &[goias::ABC_ID],
                post: if self.restringe() {
                    &[goias_restrito::POST_ABC_P1]
                } else {
                    &[goias::POST_ABC_P1]
                },
                total: goias::TOTAL_ABC,
                faixas: &[],
                processos: &[],
            },
            Self::Conjunto => Gravacao {
                orgaos: &[goias::ABC_ID, goias::CGE_ID],
                post: &[goias::POST_CONJUNTO_P1, goias::POST_CONJUNTO_P2],
                total: goias::TOTAL_CONJUNTO,
                faixas: &goias::FAIXAS_CONJUNTO,
                processos: &goias::PROCESSOS_CONJUNTO,
            },
        }
    }
}

const CASOS_GRAVADOS: [Caso; 5] = [
    Caso::Cge,
    Caso::Abc,
    Caso::Conjunto,
    Caso::CgeRestrito,
    Caso::AbcRestrito,
];

fn nup(id: u64) -> String {
    format!("00007.{id:06}/2026-00")
}

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let catalogo = [
        (goias::ABC_ID, goias::ABC),
        ("31", "Outro"),
        (goias::CGE_ID, goias::CGE),
    ]
    .map(|(id, nome)| Orgao {
        id: id.into(),
        nome: nome.into(),
        selecionado: true,
    });
    registrar_orgaos(banco, instalacao, CENARIO, &unidade, &catalogo).unwrap();
    for &id in goias::PROCESSOS_CGE.iter().flat_map(|pagina| pagina.iter()) {
        registrar_processo(
            banco,
            instalacao,
            CENARIO,
            &Processo {
                id: id.to_string(),
                nup: nup(id),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
    }
    for caso in CASOS_GRAVADOS {
        let gravacao = caso.gravacao();
        let criterios = CriteriosComOrgaos {
            base: Criterios {
                tipo_id: "",
                de: goias::DE,
                ate: goias::ATE,
                id_contato: "",
                papel: "",
                descricao: "",
                observacao: "",
            },
            orgaos: gravacao.orgaos,
        };
        let paginas = if gravacao.total == 0 {
            vec![Pagina {
                numero: 1,
                inicio: 1,
                fim: 0,
                total: 0,
                ids: vec![],
            }]
        } else {
            gravacao
                .faixas
                .iter()
                .zip(gravacao.processos)
                .enumerate()
                .map(|(indice, (&(inicio, fim), ids))| Pagina {
                    numero: u32::try_from(indice + 1).unwrap(),
                    inicio,
                    fim,
                    total: gravacao.total,
                    ids: ids.iter().map(ToString::to_string).collect(),
                })
                .collect()
        };
        for pagina in paginas {
            if caso.restringe() {
                pesquisa_avancada::guardar_pagina(
                    banco,
                    pesquisa_avancada::Escopo {
                        instalacao,
                        cenario: CENARIO,
                        unidade: &unidade,
                    },
                    pesquisa_avancada::Criterios {
                        orgaos: gravacao.orgaos,
                        unidade_geradora: "",
                        assunto: "",
                        de: goias::DE,
                        ate: goias::ATE,
                        restringe_orgao: true,
                    },
                    &pagina,
                )
                .unwrap();
            } else if pagina.total == 0 {
                registrar_sem_resultado_com_orgaos(banco, instalacao, CENARIO, &unidade, criterios)
                    .unwrap();
            } else {
                registrar_pagina_com_orgaos(
                    banco, instalacao, CENARIO, &unidade, criterios, &pagina,
                )
                .unwrap();
            }
        }
    }
}

pub(super) fn verificar_wire(caso: Caso, indice: u32, cabecalho: &str, corpo: &[u8]) {
    if indice < 2 {
        return;
    }
    assert!(cabecalho.starts_with("POST /sei/controlador.php?"));
    assert!(cabecalho.contains("acao=protocolo_pesquisar"));
    let gravacao = caso.gravacao();
    let esperado = gravacao.post[usize::try_from(indice - 2).unwrap()];
    assert_eq!(
        avancada::filtro_efetivo(corpo),
        avancada::filtro_efetivo(esperado.as_bytes())
    );
    if caso.inclusao_explicita() {
        let datas: Vec<_> = form_urlencoded::parse(corpo)
            .filter(|(nome, _)| nome == "selData")
            .map(|(_, valor)| valor)
            .collect();
        assert_eq!(datas, [goias::TIPO_DATA]);
    }
}

fn conferir(caso: Caso, indice: usize) {
    let pasta = Pasta::nova();
    let mut args = vec![
        "--json",
        "processo",
        "buscar",
        "--de",
        goias::DE,
        "--ate",
        goias::ATE,
    ];
    for indicador in match caso {
        Caso::Cge | Caso::CgeInclusao | Caso::CgeRestrito => &[goias::CGE][..],
        Caso::Abc | Caso::AbcInclusao | Caso::AbcRestrito => &[goias::ABC_ID][..],
        Caso::Conjunto => &[goias::CGE, goias::ABC_ID][..],
    } {
        args.extend(["--orgao-gerador", indicador]);
    }
    if caso.restringe() {
        args.push("--restringir-orgao");
    }
    if caso.inclusao_explicita() {
        args.extend(["--tipo-data", "inclusao"]);
    }
    if indice == 1 {
        args.extend(["--pagina", "2"]);
    }
    let resposta = executar_com_estado(&pasta, &args, EstadoDeBusca::OrgaosProcessuaisGoias(caso));
    assert_eq!(
        resposta.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&resposta.stderr)
    );
    let json: Value = serde_json::from_slice(&resposta.stdout).unwrap();
    let gravacao = caso.gravacao();
    assert_eq!(json["total_declarado"], gravacao.total);
    assert_eq!(json["requisicoes"], if indice == 0 { 3 } else { 4 });
    if gravacao.total == 0 {
        assert_eq!(json["resultado"], "sem_resultado");
        assert!(json.get("faixa_observada").is_none());
    } else {
        assert_eq!(json["resultado"], "lista");
        let (inicio, fim) = gravacao.faixas[indice];
        assert_eq!(json["faixa_observada"]["inicio"], inicio);
        assert_eq!(json["faixa_observada"]["fim"], fim);
        let processos = json["processos"].as_array().unwrap();
        assert_eq!(processos.len(), gravacao.processos[indice].len());
        for (processo, &id) in processos.iter().zip(gravacao.processos[indice]) {
            assert_eq!(processo["numero"], nup(id));
        }
    }
}

#[test]
fn goias_orgaos_preservam_resultados_e_paginacao_com_cli() {
    for caso in [Caso::Cge, Caso::Conjunto] {
        conferir(caso, 0);
        conferir(caso, 1);
    }
    conferir(Caso::Abc, 0);
}

#[test]
fn goias_tipo_data_inclusao_explicita_na_cli() {
    conferir(Caso::CgeInclusao, 0);
    conferir(Caso::CgeInclusao, 1);
    conferir(Caso::AbcInclusao, 0);
}

#[test]
fn goias_restricao_por_orgao_preserva_resultados_e_paginacao_com_cli() {
    conferir(Caso::CgeRestrito, 0);
    conferir(Caso::CgeRestrito, 1);
    conferir(Caso::AbcRestrito, 0);
}

#[test]
fn goias_aceita_post_saneado_e_recusa_combinacao_nao_gravada() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::OrgaosProcessuaisGoias(Caso::Cge),
    );
    iesei::pesquisa_avancada_documental::guardar_zero(
        &banco,
        pesquisa_avancada::Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: &UnidadeExibida::nova("TESTE").unwrap(),
        },
        iesei::pesquisa_avancada_documental::Criterios {
            orgaos: &[goias::ABC_ID],
            q: "contrato",
            de: goias::DE,
            ate: goias::ATE,
            restringe: true,
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
    let responder = |metodo: &str, corpo: &str| {
        anti_ies::pesquisa_documento::responder_pesquisa(
            metodo,
            "/sei/controlador.php?acao=protocolo_pesquisar",
            corpo,
            &banco,
            &instalacao,
            CENARIO,
        )
    };
    let formulario = responder("GET", "");
    assert_eq!(formulario.estado, anti_ies::Estado::Ok);
    assert_eq!(formulario.corpo.matches(r#"name="selData""#).count(), 1);
    let caixa = r#"name="chkSinRestringirOrgao" value="S"/>"#;
    assert_eq!(formulario.corpo.matches(caixa).count(), 1);
    let buscar = |corpo: &str| responder("POST", corpo);
    let documental = buscar(include_str!(
        "../fixtures/pesquisa-avancada-go-documentos-gerados.form"
    ));
    assert_eq!(documental.estado, anti_ies::Estado::Ok);
    assert_eq!(documental.corpo.matches(r#"name="selData""#).count(), 1);
    assert!(
        documental
            .corpo
            .contains(r#"<option value="G" selected>Geração</option>"#)
    );
    for caso in CASOS_GRAVADOS {
        let gravacao = caso.gravacao();
        for (indice, &post) in gravacao.post.iter().enumerate() {
            assert!(post.contains(&format!("selData={}", goias::TIPO_DATA)));
            let resposta = buscar(post);
            assert_eq!(resposta.estado, anti_ies::Estado::Ok);
            assert_eq!(resposta.corpo.matches(r#"name="selData""#).count(), 1);
            assert!(
                resposta
                    .corpo
                    .contains(r#"<option value="I" selected>Inclusão</option>"#)
            );
            let caixa_marcada = r#"name="chkSinRestringirOrgao" value="S" checked"#;
            assert_eq!(resposta.corpo.contains(caixa_marcada), caso.restringe());
            if matches!(caso, Caso::CgeRestrito) && indice == 1 {
                assert!(
                    resposta
                        .corpo
                        .contains("class='pesquisaBarraD'>11 resultados")
                );
            }
            if gravacao.total == 0 {
                assert!(resposta.corpo.contains("class='pesquisaSemResultado'"));
            } else {
                assert_eq!(
                    resposta
                        .corpo
                        .matches("class='pesquisaTituloRegistro'")
                        .count(),
                    gravacao.processos[indice].len()
                );
            }
        }
    }
    let desconhecido =
        goias::POST_ABC_P1.replace("selOrgaoPesquisa%5B%5D=28", "selOrgaoPesquisa%5B%5D=31");
    assert_ne!(desconhecido, goias::POST_ABC_P1);
    assert_eq!(
        buscar(&desconhecido).estado,
        anti_ies::Estado::DadosInsuficientes
    );
    let geracao = goias::POST_CGE_P1.replace("selData=I", "selData=G");
    assert_eq!(
        buscar(&geracao).estado,
        anti_ies::Estado::DadosInsuficientes
    );
    for corpo in [
        goias::POST_CONJUNTO_P1.replace("&txtUnidade", "&chkSinRestringirOrgao=S&txtUnidade"),
        goias_restrito::POST_CGE_P1.replace("selData=I", "selData=G"),
        goias_restrito::POST_ABC_P1
            .replace("&sbmPesquisar=Pesquisar", "")
            .replace("hdnInicio=0", "hdnInicio=10"),
    ] {
        let resposta = buscar(&corpo);
        assert_eq!(resposta.estado, anti_ies::Estado::DadosInsuficientes);
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }
}

#[test]
fn zero_restrito_contraditorio_nao_vira_sem_resultado() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::OrgaosProcessuaisGoias(Caso::AbcRestrito),
    );
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let responder = |banco: &Connection, corpo: &str| {
        anti_ies::pesquisa_documento::responder_pesquisa(
            "POST",
            "/sei/controlador.php?acao=protocolo_pesquisar",
            corpo,
            banco,
            &instalacao,
            CENARIO,
        )
    };
    let zero = responder(&banco, goias_restrito::POST_ABC_P1);
    assert_eq!(zero.estado, anti_ies::Estado::Ok);
    assert!(zero.corpo.contains("pesquisaSemResultado"));

    // Contraprova sintética: a mesma chave que declarou zero tem uma página 2
    // positiva. Não atribuir essa contradição à gravação histórica de Goiás.
    pesquisa_avancada::guardar_pagina(
        &mut banco,
        pesquisa_avancada::Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: &unidade,
        },
        pesquisa_avancada::Criterios {
            orgaos: &[goias::ABC_ID],
            unidade_geradora: "",
            assunto: "",
            de: goias::DE,
            ate: goias::ATE,
            restringe_orgao: true,
        },
        &Pagina {
            numero: 2,
            inicio: 11,
            fim: 11,
            total: 11,
            ids: vec![goias::PROCESSOS_CGE[0][0].to_string()],
        },
    )
    .unwrap();
    let pagina_2 = goias_restrito::POST_ABC_P1
        .replace("&sbmPesquisar=Pesquisar", "")
        .replace("hdnInicio=0", "hdnInicio=10");
    for corpo in [goias_restrito::POST_ABC_P1, pagina_2.as_str()] {
        let resposta = responder(&banco, corpo);
        assert_eq!(resposta.estado, anti_ies::Estado::DadosInsuficientes);
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }
    let sem_restricao = responder(&banco, goias::POST_ABC_P1);
    assert_eq!(sem_restricao.estado, anti_ies::Estado::Ok);
    assert!(sem_restricao.corpo.contains("pesquisaSemResultado"));
    let outra = responder(&banco, goias_restrito::POST_CGE_P2);
    assert_eq!(outra.estado, anti_ies::Estado::Ok);
    assert!(outra.corpo.contains("11 resultados"));
}
