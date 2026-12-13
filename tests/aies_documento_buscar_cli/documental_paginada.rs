//! Oráculos dos POSTs gravados e cenários sintéticos da pesquisa documental.
use super::*;
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_avancada_documental;
use iesei::pesquisa_processo::{Orgao, registrar_orgaos};

#[path = "documental_paginada/goias.rs"]
mod goias;
#[path = "documental_paginada/goias_cge.rs"]
mod goias_cge;
#[path = "documental_paginada/identificadores.rs"]
mod identificadores;
#[path = "documental_paginada/pen3.rs"]
mod pen3;
#[path = "documental_paginada/periodo_sintetico.rs"]
pub(super) mod periodo_sintetico;
#[path = "documental_paginada/textos.rs"]
mod textos;

#[derive(Clone, Copy)]
pub(super) enum InstalacaoGravada {
    Goias,
    GoiasRestrito,
    Pen3,
    Texto(textos::Caso),
    Identificador(identificadores::Caso),
    PeriodoSintetico(periodo_sintetico::Caso),
}

#[derive(Clone, Copy)]
struct Gravacao {
    origem: &'static str,
    texto: &'static str,
    numero_proprio: &'static str,
    nome_na_arvore: &'static str,
    descricao: &'static str,
    observacao: &'static str,
    periodo_geracao: Option<(&'static str, &'static str)>,
    orgao: Option<&'static str>,
    restringe: bool,
    deslocamento_identidades: u64,
    post: &'static [&'static str],
    total: u64,
    faixas: &'static [(u64, u64)],
    processos: &'static [&'static [u64]],
}

impl InstalacaoGravada {
    fn gravacao(self) -> Gravacao {
        match self {
            Self::Goias => Gravacao {
                origem: "https://seitreinamento.go.gov.br/sei",
                texto: goias::TEXTO,
                numero_proprio: "",
                nome_na_arvore: "",
                descricao: "",
                observacao: "",
                periodo_geracao: Some((goias::DE, goias::ATE)),
                orgao: None,
                restringe: goias::RESTRINGIR_ORGAO,
                deslocamento_identidades: 0,
                post: &[goias::POST_P1, goias::POST_P2],
                total: goias::FAIXA_P1.2,
                faixas: &[
                    (goias::FAIXA_P1.0, goias::FAIXA_P1.1),
                    (goias::FAIXA_P2.0, goias::FAIXA_P2.1),
                ],
                processos: &[&[1, 2, 3, 4, 4], &[]],
            },
            Self::GoiasRestrito => Gravacao {
                origem: "https://seitreinamento.go.gov.br/sei",
                texto: goias::TEXTO,
                numero_proprio: "",
                nome_na_arvore: "",
                descricao: "",
                observacao: "",
                periodo_geracao: Some((goias::DE, goias::ATE)),
                orgao: Some(goias_cge::ORGAO),
                restringe: true,
                deslocamento_identidades: 100,
                post: &[goias_cge::POST_P1, goias_cge::POST_P2],
                total: goias_cge::TOTAL,
                faixas: &goias_cge::FAIXAS,
                processos: &[
                    &goias_cge::PROCESSOS_POR_LINHA[0],
                    &goias_cge::PROCESSOS_POR_LINHA[1],
                ],
            },
            Self::Pen3 => Gravacao {
                origem: "https://sei.orgao3.tramita.processoeletronico.gov.br/sei",
                texto: pen3::TEXTO,
                numero_proprio: "",
                nome_na_arvore: "",
                descricao: "",
                observacao: "",
                periodo_geracao: None,
                orgao: None,
                restringe: false,
                deslocamento_identidades: 0,
                post: &[pen3::POST_P1, pen3::POST_P2],
                total: pen3::TOTAL,
                faixas: &pen3::FAIXAS,
                processos: &[
                    &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
                    &[11, 12, 13, 14, 15, 16, 16, 18, 19, 20],
                ],
            },
            Self::Texto(caso) => textos::gravacao(caso),
            Self::Identificador(caso) => identificadores::gravacao(caso),
            Self::PeriodoSintetico(caso) => periodo_sintetico::cenario(caso),
        }
    }
}
fn numero_documento(posicao: u64) -> String {
    format!("{:07}", posicao + 40_000)
}

fn nup_sintetico(processo: u64) -> String {
    format!("00008.{processo:06}/2026-00")
}

fn orgaos_padrao(post: &str) -> Vec<String> {
    form_urlencoded::parse(post.as_bytes())
        .filter(|(nome, _)| nome == "selOrgaoPesquisa[]")
        .map(|(_, id)| id.into_owned())
        .collect()
}

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao, origem: InstalacaoGravada) {
    let gravacao = origem.gravacao();
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let orgaos = orgaos_padrao(gravacao.post[0]);
    let padrao: &[&str] = if gravacao.periodo_geracao.is_some() {
        &goias::ORGAOS
    } else {
        &["0"]
    };
    let catalogo: Vec<_> = padrao
        .iter()
        .map(|id| Orgao {
            id: (*id).into(),
            nome: if *id == goias_cge::ORGAO_ID {
                goias_cge::ORGAO.into()
            } else {
                format!("Órgão {id}")
            },
            selecionado: true,
        })
        .collect();
    registrar_orgaos(banco, instalacao, CENARIO, &unidade, &catalogo).unwrap();
    let ids: Vec<_> = orgaos.iter().map(String::as_str).collect();
    let escopo = Escopo {
        instalacao,
        cenario: CENARIO,
        unidade: &unidade,
    };
    let criterios = Criterios {
        termo: "",
        q: gravacao.texto,
        numero_proprio: gravacao.numero_proprio,
        nome_na_arvore: gravacao.nome_na_arvore,
        tipo_documental: "gerados",
        descricao: gravacao.descricao,
        observacao: gravacao.observacao,
    };
    let criterios_avancados =
        gravacao
            .periodo_geracao
            .map(|(de, ate)| pesquisa_avancada_documental::Criterios {
                orgaos: &ids,
                q: gravacao.texto,
                de,
                ate,
                restringe: gravacao.restringe,
                descricao: gravacao.descricao,
                observacao: gravacao.observacao,
            });
    if gravacao.total == 0 {
        if let Some(criterios) = criterios_avancados {
            pesquisa_avancada_documental::guardar_zero(banco, escopo, criterios).unwrap();
        } else {
            pesquisa_documento::registrar_sem_resultado(
                banco, instalacao, CENARIO, &unidade, criterios,
            )
            .unwrap();
        }
        return;
    }
    for (indice, ((inicio, fim), processos)) in gravacao
        .faixas
        .iter()
        .copied()
        .zip(gravacao.processos.iter().copied())
        .enumerate()
    {
        let mut linhas = Vec::new();
        for (posicao, processo) in (inicio..=fim).zip(processos) {
            let posicao = posicao + gravacao.deslocamento_identidades;
            let processo = *processo + gravacao.deslocamento_identidades;
            let id_documento = posicao.to_string();
            let rotulo = format!("Documento de ensaio {posicao}");
            documento_versoes::guardar(
                banco,
                CENARIO,
                &DocumentoSimulado {
                    instalacao: instalacao.clone(),
                    id_documento: id_documento.clone(),
                    id_procedimento: processo.to_string(),
                    numero_processo: nup_sintetico(processo),
                    numero: numero_documento(posicao),
                    tipo: rotulo.clone(),
                    revisoes: vec![Revisao {
                        versao: NonZeroU32::new(1).unwrap(),
                        usuario: "Usuário de ensaio".into(),
                        unidade: "TESTE".into(),
                        modificacao: "07/12/2026".into(),
                        html_corpo: "<p>Documento de ensaio</p>".into(),
                    }],
                },
            )
            .unwrap();
            linhas.push(LinhaPaginada {
                id_documento,
                rotulo,
                unidade: Some("TESTE".into()),
                inclusao: Some("07/12/2026".into()),
                id_anexo: None,
            });
        }
        let pagina = PaginaObservada {
            pagina: u32::try_from(indice + 1).unwrap(),
            inicio,
            fim,
            total_declarado: gravacao.total,
            linhas,
        };
        if let Some(criterios) = criterios_avancados {
            pesquisa_avancada_documental::guardar_pagina(banco, escopo, criterios, &pagina)
                .unwrap();
        } else {
            pesquisa_documento::registrar_pagina(
                banco, instalacao, CENARIO, &unidade, criterios, &pagina,
            )
            .unwrap();
        }
    }
}
pub(super) fn verificar_wire(
    origem: InstalacaoGravada,
    indice: u32,
    cabecalho: &str,
    corpo: &[u8],
) {
    if indice < 2 {
        return;
    }
    assert!(cabecalho.starts_with("POST /sei/controlador.php?"));
    assert!(cabecalho.contains("acao=protocolo_pesquisar"));
    let gravacao = origem.gravacao();
    let esperado = gravacao.post[usize::try_from(indice - 2).unwrap()];
    let filtros = match origem {
        InstalacaoGravada::PeriodoSintetico(caso) => {
            avancada::filtro_efetivo(periodo_sintetico::post(caso, esperado).as_bytes())
        }
        _ => avancada::filtro_efetivo(esperado.as_bytes()),
    };
    assert_eq!(avancada::filtro_efetivo(corpo), filtros);
}

fn argumentos(gravacao: &Gravacao) -> Vec<&str> {
    let mut args = vec![
        "--json",
        "documento",
        "buscar",
        "--tipo-documental",
        "gerados",
    ];
    for (flag, valor) in [
        ("--texto", gravacao.texto),
        ("--numero-documento", gravacao.numero_proprio),
        ("--nome-na-arvore", gravacao.nome_na_arvore),
        ("--descricao", gravacao.descricao),
        ("--observacao", gravacao.observacao),
    ] {
        if !valor.is_empty() {
            args.extend([flag, valor]);
        }
    }
    if let Some((de, ate)) = gravacao.periodo_geracao {
        args.extend(["--tipo-data", "geracao", "--de", de, "--ate", ate]);
    }
    if let Some(orgao) = gravacao.orgao {
        args.extend(["--orgao-gerador", orgao]);
    }
    if gravacao.restringe {
        args.push("--restringir-orgao");
    }
    args
}

fn conferir_cli(origem: InstalacaoGravada, indice: usize) {
    let pasta = Pasta::nova();
    let gravacao = origem.gravacao();
    let mut args = argumentos(&gravacao);
    if indice == 1 {
        args.extend(["--pagina", "2"]);
    }
    let saida = executar_com_estado(&pasta, &args, EstadoDeBusca::DocumentalGravada(origem));
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["requisicoes"], if indice == 0 { 3 } else { 4 });
    if gravacao.total == 0 {
        assert_eq!(json["resultado"], "sem_resultado");
        assert_eq!(json["total_declarado"], 0);
        assert_eq!(json["documentos"].as_array().unwrap().len(), 0);
        assert!(json.get("faixa_observada").is_none());
        return;
    }
    assert_eq!(json["resultado"], "lista");
    assert_eq!(json["total_declarado"], gravacao.total);
    let (inicio, fim) = gravacao.faixas[indice];
    assert_eq!(json["faixa_observada"]["inicio"], inicio);
    assert_eq!(json["faixa_observada"]["fim"], fim);
    let documentos = json["documentos"].as_array().unwrap();
    let processos = gravacao.processos[indice];
    assert_eq!(documentos.len(), processos.len());
    assert_eq!(
        json["linhas_ausentes_da_faixa"],
        fim - inicio + 1 - processos.len() as u64
    );
    for ((posicao, processo), documento) in (inicio..=fim).zip(processos).zip(documentos) {
        assert_eq!(
            documento["numero_sei"],
            numero_documento(posicao + gravacao.deslocamento_identidades)
        );
        assert_eq!(
            documento["processo"],
            nup_sintetico(*processo + gravacao.deslocamento_identidades)
        );
        let (campo, outro) = if gravacao.periodo_geracao.is_some() {
            ("data", "inclusao")
        } else {
            ("inclusao", "data")
        };
        assert_eq!(documento[campo], "07/12/2026");
        assert!(documento.get(outro).is_none());
    }
}

#[test]
fn token_reutiliza_os_filtros_gravados_de_goias_em_outra_invocacao() {
    let pasta = Pasta::nova_com_indice();
    let origem = InstalacaoGravada::GoiasRestrito;
    let gravacao = origem.gravacao();
    let args = argumentos(&gravacao);
    let estado = EstadoDeBusca::DocumentalGravada(origem);
    let primeira = executar_requisicoes(&pasta, &args, estado, 3, Abertura::DoControle);
    assert!(primeira.status.success(), "{:?}", primeira.stderr);
    let primeira: Value = serde_json::from_slice(&primeira.stdout).unwrap();
    let token = primeira["continuacao"]
        .as_str()
        .unwrap_or_else(|| panic!("Token ausente na primeira página: {primeira}"));
    assert_eq!(token.len(), 32);
    assert_eq!(primeira["proxima_pagina"], 2);
    assert_eq!(primeira["requisicoes"], 3);

    let nova = executar_requisicoes(&pasta, &args, estado, 2, Abertura::DoIndice);
    assert!(nova.status.success(), "{:?}", nova.stderr);
    let nova: Value = serde_json::from_slice(&nova.stdout).unwrap();
    assert_eq!(nova["documentos"], primeira["documentos"]);
    assert_eq!(nova["requisicoes"], 2);

    let segunda = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "documento",
            "buscar",
            "--continuar",
            token,
            "--pagina",
            "2",
        ],
        estado,
        1,
        Abertura::DoIndice,
    );
    assert!(segunda.status.success(), "{:?}", segunda.stderr);
    let segunda: Value = serde_json::from_slice(&segunda.stdout).unwrap();
    let (inicio, fim) = gravacao.faixas[1];
    assert_eq!(
        segunda["faixa_observada"],
        serde_json::json!({"inicio": inicio, "fim": fim})
    );
    assert_eq!(segunda["requisicoes"], 1);
    assert_eq!(segunda["continuacao"], token);
    assert_eq!(segunda["proxima_pagina"], 3);

    let repetida = executar_requisicoes(
        &pasta,
        &["documento", "buscar", "--continuar", token, "--pagina", "2"],
        estado,
        3,
        Abertura::DoIndice,
    );
    assert!(repetida.status.success(), "{:?}", repetida.stderr);
    let texto = String::from_utf8(repetida.stdout).unwrap();
    assert!(texto.contains(&format!(
        "ies documento buscar --continuar {token} --pagina 3"
    )));
}

#[test]
fn pesquisa_documental_gravada_pen3_preserva_documentos_e_processos() {
    let gravacao = InstalacaoGravada::Pen3.gravacao();
    let [primeira, segunda] = pen3::POSICOES_MESMO_PROCESSO_P2;
    assert_eq!(
        gravacao.processos[1][primeira - 1],
        gravacao.processos[1][segunda - 1]
    );
    for (processos, distintos) in gravacao.processos.iter().zip(pen3::PROCESSOS_DISTINTOS) {
        assert_eq!(processos.len(), pen3::LINHAS);
        assert_eq!(
            processos
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            distintos
        );
    }
    conferir_cli(InstalacaoGravada::Pen3, 0);
    conferir_cli(InstalacaoGravada::Pen3, 1);
}

#[test]
fn pesquisa_documental_gravada_goias_preserva_faixa_com_linhas_ausentes() {
    let gravacao = InstalacaoGravada::Goias.gravacao();
    assert_eq!(orgaos_padrao(gravacao.post[0]), goias::ORGAOS);
    let campos = avancada::filtro_efetivo(gravacao.post[0].as_bytes());
    assert_eq!(campos["selData"], [goias::TIPO_DATA]);
    assert_eq!(goias::TIPO_DOCUMENTAL, "gerados");
    assert_eq!(
        gravacao
            .processos
            .iter()
            .map(|p| p.len())
            .collect::<Vec<_>>(),
        [goias::LINKS_DOCUMENTOS.0 / 2, goias::LINKS_DOCUMENTOS.1 / 2]
    );
    conferir_cli(InstalacaoGravada::Goias, 0);
    conferir_cli(InstalacaoGravada::Goias, 1);
}

#[test]
fn pesquisa_documental_gravada_goias_restringe_cge_e_preserva_as_duas_paginas() {
    let gravacao = InstalacaoGravada::GoiasRestrito.gravacao();
    assert_eq!(orgaos_padrao(gravacao.post[0]), [goias_cge::ORGAO_ID]);
    conferir_cli(InstalacaoGravada::GoiasRestrito, 0);
    conferir_cli(InstalacaoGravada::GoiasRestrito, 1);
}
#[test]
fn pesquisa_documental_gravada_aceita_post_original_e_recusa_coorte_nao_observada() {
    for origem in [
        InstalacaoGravada::Goias,
        InstalacaoGravada::GoiasRestrito,
        InstalacaoGravada::Pen3,
    ] {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let gravacao = origem.gravacao();
        let instalacao = Instalacao::interpretar(gravacao.origem).unwrap();
        preparar_estado(
            &mut banco,
            &instalacao,
            EstadoDeBusca::DocumentalGravada(origem),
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
        for (indice, post) in gravacao.post.iter().copied().enumerate() {
            let resposta = buscar(post);
            assert_eq!(resposta.estado, anti_ies::Estado::Ok);
            assert!(resposta.corpo.contains("class='pesquisaResultado'"));
            if matches!(origem, InstalacaoGravada::Goias) && indice == 1 {
                for deslocamento in goias::OFFSETS_P2 {
                    assert!(
                        resposta
                            .corpo
                            .contains(&format!("javascript:navegar('{deslocamento}')"))
                    );
                }
            }
            assert_eq!(
                resposta
                    .corpo
                    .matches("class='pesquisaTituloRegistro'")
                    .count(),
                gravacao.processos[indice].len()
            );
            let texto = post.replace(&format!("q={}", gravacao.texto), "q=nao-gravado");
            assert_ne!(texto, post);
            assert_eq!(buscar(&texto).estado, anti_ies::Estado::DadosInsuficientes);
        }
        let terceira = gravacao.post[1].replace("hdnInicio=10", "hdnInicio=20");
        assert_ne!(terceira, gravacao.post[1]);
        assert_eq!(
            buscar(&terceira).estado,
            anti_ies::Estado::DadosInsuficientes
        );
    }
}
