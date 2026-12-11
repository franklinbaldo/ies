//! CLI real e respostas projetadas do SQLite, com oráculos de treinamento.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_avancada::{self, Escopo, Seletor, Sugestao};
use iesei::pesquisa_processo::{Orgao, Pagina, registrar_orgaos};
use quick_xml::{Reader, XmlVersion, events::Event};
use std::collections::BTreeMap;

#[path = "avancada/goias.rs"]
mod goias;
#[path = "avancada/pen3.rs"]
mod pen3;

#[derive(Clone, Copy)]
pub(super) struct Caso {
    seletor: Seletor,
    termo: &'static str,
    id: &'static str,
    rotulo: &'static str,
    de: &'static str,
    ate: &'static str,
    ajax: &'static str,
    xml: &'static str,
    busca: &'static str,
    pagina_2: Option<&'static str>,
    total: u64,
    faixas: &'static [(u64, u64)],
    linhas: &'static [usize],
}

const PEN3_UNIDADE: Caso = Caso {
    seletor: Seletor::Unidade,
    termo: pen3::UNIDADE,
    id: pen3::UNIDADE_ID,
    rotulo: pen3::UNIDADE_ROTULO,
    de: "",
    ate: "",
    ajax: pen3::POST_AUTOCOMPLETAR_UNIDADE,
    xml: pen3::XML_UNIDADE,
    busca: pen3::POST_BUSCA_UNIDADE,
    pagina_2: Some(pen3::POST_PAGINA_2_UNIDADE),
    total: pen3::UNIDADE_TOTAL,
    faixas: &pen3::UNIDADE_FAIXAS,
    linhas: &pen3::UNIDADE_LINHAS,
};

pub(super) const PEN3_ASSUNTO: Caso = Caso {
    seletor: Seletor::Assunto,
    termo: pen3::ASSUNTO,
    id: pen3::ASSUNTO_ID,
    rotulo: pen3::ASSUNTO_ROTULO,
    de: "",
    ate: "",
    ajax: pen3::POST_AUTOCOMPLETAR_ASSUNTO,
    xml: pen3::XML_ASSUNTO,
    busca: pen3::POST_BUSCA_ASSUNTO,
    pagina_2: None,
    total: pen3::ASSUNTO_TOTAL,
    faixas: &[],
    linhas: &[],
};

const GO_UNIDADE: Caso = Caso {
    seletor: Seletor::Unidade,
    termo: goias::UNIDADE,
    id: goias::UNIDADE_ID,
    rotulo: goias::UNIDADE_ROTULO,
    de: goias::DE,
    ate: goias::ATE,
    ajax: goias::POST_UNIDADE_AUTOCOMPLETE,
    xml: goias::XML_UNIDADE,
    busca: goias::POST_UNIDADE_PAGINA_1,
    pagina_2: Some(goias::POST_UNIDADE_PAGINA_2),
    total: goias::FAIXA_UNIDADE_PAGINA_1.2,
    faixas: &[
        (
            goias::FAIXA_UNIDADE_PAGINA_1.0,
            goias::FAIXA_UNIDADE_PAGINA_1.1,
        ),
        (
            goias::FAIXA_UNIDADE_PAGINA_2.0,
            goias::FAIXA_UNIDADE_PAGINA_2.1,
        ),
    ],
    linhas: &[10, 1],
};

const GO_ASSUNTO: Caso = Caso {
    seletor: Seletor::Assunto,
    termo: goias::ASSUNTO,
    id: goias::ASSUNTO_ID,
    rotulo: goias::ASSUNTO_ROTULO,
    de: goias::DE,
    ate: goias::ATE,
    ajax: goias::POST_ASSUNTO_AUTOCOMPLETE,
    xml: goias::XML_ASSUNTO,
    busca: goias::POST_ASSUNTO,
    pagina_2: None,
    total: goias::LINHAS_ASSUNTO as u64,
    faixas: &[(1, goias::LINHAS_ASSUNTO as u64)],
    linhas: &[goias::LINHAS_ASSUNTO],
};

impl Caso {
    fn acao(self) -> &'static str {
        match self.seletor {
            Seletor::Unidade => "unidade_auto_completar_todas",
            Seletor::Assunto => "assunto_auto_completar_RI1223",
        }
    }

    fn flag(self) -> &'static str {
        match self.seletor {
            Seletor::Unidade => "--unidade-geradora",
            Seletor::Assunto => "--assunto",
        }
    }
}

fn itens(xml: &str) -> Vec<Sugestao> {
    let mut reader = Reader::from_str(xml);
    let mut resultados = Vec::new();
    loop {
        match reader.read_event().unwrap() {
            Event::Empty(tag) if tag.name().as_ref() == "item" => {
                let atributo = |nome| {
                    tag.try_get_attribute(nome)
                        .unwrap()
                        .unwrap()
                        .normalized_value(XmlVersion::Implicit1_0)
                        .unwrap()
                        .into_owned()
                };
                resultados.push(Sugestao {
                    id: atributo("id"),
                    rotulo: atributo("descricao"),
                });
            }
            Event::Eof => return resultados,
            _ => {}
        }
    }
}

fn orgaos(caso: Caso) -> Vec<String> {
    form_urlencoded::parse(caso.busca.as_bytes())
        .filter(|(nome, _)| nome == "selOrgaoPesquisa[]")
        .map(|(_, id)| id.into_owned())
        .collect()
}

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao, caso: Caso) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let escopo = Escopo {
        instalacao,
        cenario: CENARIO,
        unidade: &unidade,
    };
    let orgaos = orgaos(caso);
    let catalogo: Vec<_> = orgaos
        .iter()
        .map(|id| Orgao {
            id: id.clone(),
            nome: format!("Órgão {id}"),
            selecionado: true,
        })
        .collect();
    registrar_orgaos(banco, instalacao, CENARIO, &unidade, &catalogo).unwrap();
    let orgaos: Vec<_> = orgaos.iter().map(String::as_str).collect();
    let (unidade_geradora, assunto, orgaos_ajax) = match caso.seletor {
        Seletor::Unidade => (caso.id, "", orgaos.join(",")),
        Seletor::Assunto => ("", caso.id, String::new()),
    };
    pesquisa_avancada::guardar_sugestoes(
        banco,
        escopo,
        caso.seletor,
        &orgaos_ajax,
        caso.termo,
        &itens(caso.xml),
    )
    .unwrap();
    let criterios = pesquisa_avancada::Criterios {
        orgaos: &orgaos,
        unidade_geradora,
        assunto,
        de: caso.de,
        ate: caso.ate,
        restringe_orgao: false,
    };
    if caso.total == 0 {
        pesquisa_avancada::guardar_pagina(
            banco,
            escopo,
            criterios,
            &Pagina {
                numero: 1,
                inicio: 1,
                fim: 0,
                total: 0,
                ids: vec![],
            },
        )
        .unwrap();
    }
    for (indice, (&(inicio, fim), &linhas)) in caso.faixas.iter().zip(caso.linhas).enumerate() {
        let ids = (inicio..=fim).map(|id| id.to_string()).collect::<Vec<_>>();
        assert_eq!(ids.len(), linhas);
        for id in &ids {
            let n = id.parse::<u64>().unwrap();
            registrar_processo(
                banco,
                instalacao,
                CENARIO,
                &Processo {
                    id: id.clone(),
                    nup: format!("00009.{n:06}/2026-00"),
                    unidade: "TESTE".into(),
                },
            )
            .unwrap();
        }
        pesquisa_avancada::guardar_pagina(
            banco,
            escopo,
            criterios,
            &Pagina {
                numero: u32::try_from(indice + 1).unwrap(),
                inicio,
                fim,
                total: caso.total,
                ids,
            },
        )
        .unwrap();
    }
}

pub(super) fn filtro_efetivo(corpo: &[u8]) -> BTreeMap<String, Vec<String>> {
    let em_processos = form_urlencoded::parse(corpo)
        .any(|(campo, valor)| campo == "rdoPesquisarEm" && valor == "P");
    let mut campos = BTreeMap::<String, Vec<String>>::new();
    for (chave, valor) in form_urlencoded::parse(corpo) {
        // As telas gravadas usam Windows-1252. Os rótulos usam a comparação
        // UTF-8 separada abaixo. IDs e os demais critérios são comparados aqui.
        if matches!(chave.as_ref(), "txtUnidade" | "txtAssunto") || valor.is_empty() {
            continue;
        }
        // Sem contato, as caixas de papel ficam inativas.
        if matches!(
            (chave.as_ref(), valor.as_ref()),
            ("selData", "I")
                | (
                    "chkSinInteressado" | "chkSinRemetente" | "chkSinDestinatario",
                    "S"
                )
        ) {
            continue;
        }
        if em_processos
            && matches!(
                (chave.as_ref(), valor.as_ref()),
                ("chkSinDocumentosGerados" | "chkSinDocumentosRecebidos", "S")
            )
        {
            continue;
        }
        campos
            .entry(chave.into_owned())
            .or_default()
            .push(valor.into_owned());
    }
    campos
}

pub(super) fn verificar_wire(caso: Caso, indice: usize, cabecalho: &str, corpo: &[u8]) {
    if indice < 2 {
        return;
    }
    if indice == 2 {
        assert!(cabecalho.starts_with("POST /sei/controlador_ajax.php?"));
        assert!(cabecalho.contains(&format!("acao_ajax={}", caso.acao())));
        assert_eq!(filtro_efetivo(corpo), filtro_efetivo(caso.ajax.as_bytes()));
        return;
    }
    let original = if indice == 3 {
        caso.busca
    } else {
        caso.pagina_2.unwrap()
    };
    assert!(cabecalho.starts_with("POST /sei/controlador.php?"));
    assert!(cabecalho.contains("acao=protocolo_pesquisar"));
    assert_eq!(filtro_efetivo(corpo), filtro_efetivo(original.as_bytes()));
    let campo = match caso.seletor {
        Seletor::Unidade => "txtUnidade",
        Seletor::Assunto => "txtAssunto",
    };
    let rotulos: Vec<_> = form_urlencoded::parse(corpo)
        .filter(|(nome, _)| nome == campo)
        .map(|(_, valor)| valor)
        .collect();
    assert_eq!(rotulos, [caso.rotulo]);
}

fn conferir_cli(caso: Caso, pagina: Option<usize>) {
    let pasta = Pasta::nova();
    let mut argumentos = vec!["--json", "processo", "buscar", caso.flag(), caso.termo];
    if !caso.de.is_empty() {
        argumentos.extend(["--de", caso.de, "--ate", caso.ate]);
    }
    let numero = pagina.map(|p| (p + 1).to_string());
    if let Some(numero) = numero.as_deref() {
        argumentos.extend(["--pagina", numero]);
    }
    let saida = executar_com_estado(&pasta, &argumentos, EstadoDeBusca::Avancada(caso));
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["total_declarado"], caso.total);
    if let Some(indice) = pagina {
        assert_eq!(json["resultado"], "lista");
        let (inicio, fim) = caso.faixas[indice];
        assert_eq!(json["faixa_observada"]["inicio"], inicio);
        assert_eq!(json["faixa_observada"]["fim"], fim);
        let processos = json["processos"].as_array().unwrap();
        assert_eq!(processos.len(), caso.linhas[indice]);
        for (n, processo) in (inicio..=fim).zip(processos) {
            assert_eq!(processo["numero"], format!("00009.{n:06}/2026-00"));
        }
    } else {
        assert_eq!(json["resultado"], "sem_resultado");
    }
}

#[test]
fn pesquisa_avancada_pen3_cli_unidade_pagina_dois() {
    conferir_cli(PEN3_UNIDADE, Some(0));
    conferir_cli(PEN3_UNIDADE, Some(1));
}

#[test]
fn pesquisa_avancada_pen3_cli_assunto_zero() {
    conferir_cli(PEN3_ASSUNTO, None);
}

#[test]
fn pesquisa_avancada_pen3_aceita_corpo_original_saneado_e_recusa_outro_filtro() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(pen3::ORIGEM).unwrap();
    preparar_estado(
        &mut banco,
        &instalacao,
        EstadoDeBusca::Avancada(PEN3_ASSUNTO),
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
    let original = buscar(pen3::POST_BUSCA_ASSUNTO);
    assert_eq!(original.estado, anti_ies::Estado::Ok);
    assert!(original.corpo.contains("pesquisaSemResultado"));
    for diferente in [
        pen3::POST_BUSCA_ASSUNTO.replace("hdnIdAssunto=054", "hdnIdAssunto=54"),
        pen3::POST_BUSCA_ASSUNTO.replace("hdnInicio=0", "hdnInicio=10"),
        pen3::POST_BUSCA_ASSUNTO.replace("selData=I", "selData=G"),
        pen3::POST_BUSCA_ASSUNTO.replace("txtDescricaoPesquisa=", "txtDescricaoPesquisa=outro"),
    ] {
        assert_eq!(
            buscar(&diferente).estado,
            anti_ies::Estado::DadosInsuficientes
        );
    }
}

#[test]
fn pesquisa_avancada_goias_cli_unidade_pagina_dois() {
    assert_eq!(orgaos(GO_UNIDADE), goias::ORGAOS);
    conferir_cli(GO_UNIDADE, Some(0));
    conferir_cli(GO_UNIDADE, Some(1));
}

#[test]
fn pesquisa_avancada_goias_cli_assunto() {
    conferir_cli(GO_ASSUNTO, Some(0));
}

#[test]
fn pesquisa_avancada_goias_isola_orgaos_em_cada_pagina() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap();
    preparar_estado(&mut banco, &instalacao, EstadoDeBusca::Avancada(GO_UNIDADE));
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
    for (original, barra) in [
        (goias::POST_UNIDADE_PAGINA_1, "Exibindo 1 - 10 de 11"),
        (goias::POST_UNIDADE_PAGINA_2, "11 resultados"),
    ] {
        let resposta = buscar(original);
        assert_eq!(resposta.estado, anti_ies::Estado::Ok);
        let barra = format!("<div class='pesquisaBarraD'>{barra}</div>");
        assert!(resposta.corpo.contains(&barra));
        let incompleto =
            original.replace(&format!("&selOrgaoPesquisa%5B%5D={}", goias::ORGAO_ABC), "");
        assert_eq!(
            buscar(&incompleto).estado,
            anti_ies::Estado::DadosInsuficientes
        );
    }
}

#[test]
fn cli_catalogo_assunto_lista_sem_submeter_a_pesquisa() {
    let caso = PEN3_ASSUNTO;
    let saida = executar_com_estado(
        &Pasta::nova(),
        &[
            "assunto",
            "buscar",
            caso.termo,
            "--unidade",
            "TESTE",
            "--json",
        ],
        EstadoDeBusca::CatalogoAssunto(caso),
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["requisicoes"], 3);
    let candidatos = json["sugestoes"].as_array().unwrap();
    let originais = itens(caso.xml);
    assert_eq!(candidatos.len(), originais.len());
    for (candidato, original) in candidatos.iter().zip(originais) {
        assert_eq!(candidato["id"], original.id);
        assert_eq!(candidato["rotulo"], original.rotulo);
    }
}

#[test]
fn cli_catalogo_assunto_reusa_o_autocomplete_na_segunda_consulta() {
    let caso = PEN3_ASSUNTO;
    let args = [
        "assunto",
        "buscar",
        caso.termo,
        "--unidade",
        "TESTE",
        "--json",
    ];
    let medir = |indice| {
        let pasta = Pasta::nova_com_indice();
        let primeira = executar_requisicoes(
            &pasta,
            &args,
            EstadoDeBusca::CatalogoAssunto(caso),
            3,
            Abertura::Catalogo {
                indice,
                quente: false,
            },
        );
        let segunda = executar_requisicoes(
            &pasta,
            &args,
            EstadoDeBusca::CatalogoAssunto(caso),
            if indice { 1 } else { 3 },
            Abertura::Catalogo {
                indice,
                quente: indice,
            },
        );
        [primeira, segunda].map(|saida| {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            serde_json::from_slice::<Value>(&saida.stdout).unwrap()
        })
    };
    let desligado = medir(false);
    let inicialmente_vazio = medir(true);
    for (recibos, contagens) in [(&desligado, [3, 3]), (&inicialmente_vazio, [3, 1])] {
        for (recibo, contagem) in recibos.iter().zip(contagens) {
            assert_eq!(recibo["requisicoes"], contagem);
            assert_eq!(recibo["unidade"], "TESTE");
            assert_eq!(recibo["sugestoes"], desligado[0]["sugestoes"]);
        }
    }
    eprintln!("assunto: 3+3 sem índice; 3+1 com SQLite inicialmente vazio");
}

#[test]
fn pesquisa_avancada_goias_recusa_totais_contraditorios_em_ambas_as_paginas() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap();
    preparar_estado(&mut banco, &instalacao, EstadoDeBusca::Avancada(GO_UNIDADE));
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
    let corpos = [goias::POST_UNIDADE_PAGINA_1, goias::POST_UNIDADE_PAGINA_2];
    for corpo in corpos {
        assert_eq!(buscar(corpo).estado, anti_ies::Estado::Ok);
    }
    assert_eq!(
        banco
            .execute(
                "UPDATE pesquisa_avancada_pagina SET total=12 WHERE pagina=2",
                [],
            )
            .unwrap(),
        1
    );
    for corpo in corpos {
        assert_eq!(buscar(corpo).estado, anti_ies::Estado::DadosInsuficientes);
    }
    assert_eq!(
        banco
            .execute(
                "UPDATE pesquisa_avancada_pagina SET total=11 WHERE pagina=2",
                [],
            )
            .unwrap(),
        1
    );
    for corpo in corpos {
        assert_eq!(buscar(corpo).estado, anti_ies::Estado::Ok);
    }
}
