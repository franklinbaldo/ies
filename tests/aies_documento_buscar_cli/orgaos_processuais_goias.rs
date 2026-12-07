//! POSTs originais e listas observadas para os órgãos geradores em Goiás.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_processo::{
    Criterios, CriteriosComOrgaos, Orgao, Pagina, registrar_orgaos, registrar_pagina_com_orgaos,
    registrar_sem_resultado_com_orgaos,
};

#[path = "orgaos_processuais/goias.rs"]
mod goias;

#[derive(Clone, Copy)]
pub(super) enum Caso {
    Cge,
    Abc,
    Conjunto,
    CgeInclusao,
    AbcInclusao,
}

struct Gravacao {
    orgaos: &'static [&'static str],
    post: &'static [&'static str],
    total: u64,
    faixas: &'static [(u64, u64)],
    processos: &'static [&'static [u64]],
}

impl Caso {
    fn gravacao(self) -> Gravacao {
        match self {
            Self::Cge | Self::CgeInclusao => Gravacao {
                orgaos: &[goias::CGE_ID],
                post: &[goias::POST_CGE_P1, goias::POST_CGE_P2],
                total: goias::TOTAL_CGE,
                faixas: &goias::FAIXAS_CGE,
                processos: &goias::PROCESSOS_CGE,
            },
            Self::Abc | Self::AbcInclusao => Gravacao {
                orgaos: &[goias::ABC_ID],
                post: &[goias::POST_ABC_P1],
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
    for caso in [Caso::Cge, Caso::Abc, Caso::Conjunto] {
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
        if gravacao.total == 0 {
            registrar_sem_resultado_com_orgaos(banco, instalacao, CENARIO, &unidade, criterios)
                .unwrap();
        }
        for (indice, (&(inicio, fim), ids)) in
            gravacao.faixas.iter().zip(gravacao.processos).enumerate()
        {
            registrar_pagina_com_orgaos(
                banco,
                instalacao,
                CENARIO,
                &unidade,
                criterios,
                &Pagina {
                    numero: u32::try_from(indice + 1).unwrap(),
                    inicio,
                    fim,
                    total: gravacao.total,
                    ids: ids.iter().map(ToString::to_string).collect(),
                },
            )
            .unwrap();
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
    if matches!(caso, Caso::CgeInclusao | Caso::AbcInclusao) {
        let datas: Vec<_> = form_urlencoded::parse(corpo)
            .filter(|(nome, _)| nome == "selData")
            .map(|(_, valor)| valor)
            .collect();
        assert_eq!(datas, [goias::TIPO_DATA]);
    }
    assert_eq!(
        avancada::filtro_efetivo(corpo),
        avancada::filtro_efetivo(esperado.as_bytes())
    );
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
        Caso::Cge | Caso::CgeInclusao => &[goias::CGE][..],
        Caso::Abc | Caso::AbcInclusao => &[goias::ABC_ID][..],
        Caso::Conjunto => &[goias::CGE, goias::ABC_ID][..],
    } {
        args.extend(["--orgao-gerador", indicador]);
    }
    if matches!(caso, Caso::CgeInclusao | Caso::AbcInclusao) {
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
fn goias_aceita_post_saneado_e_recusa_combinacao_nao_gravada() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::OrgaosProcessuaisGoias(Caso::Cge),
    );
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
    for caso in [Caso::Cge, Caso::Abc, Caso::Conjunto] {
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
}
