//! Pesquisa documental observada em Goiás, com zero explícito no SQLite.
use anti_ies::{Estado, pesquisa_documento::responder_pesquisa};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_avancada_documental::{Criterios, guardar_zero};
use iesei::pesquisa_processo::{Orgao, registrar_orgaos};
use rusqlite::Connection;

const ALVO: &str = "/sei/controlador.php?acao=protocolo_pesquisar";
const CENARIO: &str = "go-documental-observada";
const CORPO: &str =
    include_str!("../../../tests/fixtures/pesquisa-avancada-go-documentos-gerados.form");
const DERIVADO: &str = concat!(
    "hdnInfraTipoPagina=1&sbmPesquisar=Pesquisar&rdoPesquisarEm=D",
    "&chkSinDocumentosGerados=S&selOrgaoPesquisa%5B%5D=28&chkSinRestringirOrgao=S",
    "&hdnIdUnidade=&hdnIdAssunto=&hdnIdAssinante=&hdnIdContato=&txtProtocoloPesquisa=",
    "&hdnIdUsuarioGerador1=&hdnIdUsuarioGerador2=&hdnIdUsuarioGerador3=&q=contrato",
    "&txtDataInicio=01%2F12%2F2026&txtDataFim=06%2F12%2F2026&selData=G&hdnInicio=0",
);

#[test]
fn reproduz_zero_e_ecoa_so_a_coorte_documental_gravada_em_goias() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let controle = ControleResumido {
        instalacao: Instalacao::interpretar("https://seitreinamento.go.gov.br/sei").unwrap(),
        unidade: UnidadeExibida::nova("CGE/GETEC-18153").unwrap(),
        recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
    };
    banco_cassettes::guardar(&mut banco, CENARIO, &controle).unwrap();
    registrar_orgaos(
        &mut banco,
        &controle.instalacao,
        CENARIO,
        &controle.unidade,
        &[
            Orgao {
                id: "0".into(),
                nome: "Todos".into(),
                selecionado: true,
            },
            Orgao {
                id: "28".into(),
                nome: "ABC".into(),
                selecionado: false,
            },
        ],
    )
    .unwrap();
    let responder = |metodo: &str, corpo: &str| {
        responder_pesquisa(metodo, ALVO, corpo, &banco, &controle.instalacao, CENARIO)
    };
    assert!(!responder("GET", "").corpo.contains("chkSinRestringirOrgao"));
    assert_eq!(responder("POST", CORPO).estado, Estado::DadosInsuficientes);
    let escopo = Escopo {
        instalacao: &controle.instalacao,
        cenario: CENARIO,
        unidade: &controle.unidade,
    };
    let criterios = Criterios {
        orgaos: &["28"],
        q: "contrato",
        de: "01/12/2026",
        ate: "06/12/2026",
        restringe: true,
        descricao: "",
        observacao: "",
    };
    guardar_zero(&banco, escopo, criterios).unwrap();
    guardar_zero(&banco, escopo, criterios).unwrap();

    let formulario = responder("GET", "");
    assert_eq!(formulario.estado, Estado::Ok);
    assert!(
        formulario
            .corpo
            .contains(r#"value="0" selected="selected">Todos"#)
    );
    assert!(formulario.corpo.contains(r#"value="28">ABC"#));
    assert!(
        formulario
            .corpo
            .contains(r#"name="chkSinRestringirOrgao" value="S"/>"#)
    );
    assert!(formulario.corpo.contains(r#"value="I" selected>Inclusão"#));

    for corpo in [CORPO, DERIVADO] {
        let resultado = responder("POST", corpo);
        assert_eq!(resultado.estado, Estado::Ok);
        for esperado in [
            "class='pesquisaSemResultado'",
            r#"value="28" selected="selected">ABC"#,
            r#"name="chkSinRestringirOrgao" value="S" checked"#,
            r#"name="rdoPesquisarEm" value="D" checked"#,
            r#"name="chkSinDocumentosGerados" value="S" checked"#,
            r#"name="chkSinDocumentosRecebidos" value="S"/>"#,
            r#"name="q" value="contrato""#,
            r#"id="txtDataInicio" value="01/12/2026""#,
            r#"id="txtDataFim" value="06/12/2026""#,
            r#"value="G" selected>Geração"#,
        ] {
            assert!(resultado.corpo.contains(esperado), "{esperado}");
        }
        assert!(!resultado.corpo.contains("class='pesquisaResultado'"));
    }

    for (de, para) in [
        ("q=contrato", "q=contratos"),
        ("selOrgaoPesquisa%5B%5D=28", "selOrgaoPesquisa%5B%5D=0"),
        ("&chkSinRestringirOrgao=S", ""),
        ("chkSinDocumentosGerados=S", "chkSinDocumentosRecebidos=S"),
        (
            "chkSinDocumentosGerados=S",
            "chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S",
        ),
        ("txtDataInicio=01", "txtDataInicio=02"),
        ("txtDataFim=06", "txtDataFim=05"),
        ("selData=G", "selData=I"),
        ("hdnInicio=0", "hdnInicio=10"),
        ("hdnIdAssinante=", "hdnIdAssinante=7"),
    ] {
        let resposta = responder("POST", &CORPO.replace(de, para));
        assert_eq!(resposta.estado, Estado::DadosInsuficientes, "{de}");
        assert!(!resposta.corpo.contains("pesquisaSemResultado"));
    }
}

#[test]
fn total_divergente_na_terceira_pagina_invalida_coorte_avancada() {
    use iesei::pesquisa_avancada_documental::{consultar_pagina, guardar_pagina};
    use iesei::pesquisa_documento::PaginaObservada;

    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let controle = ControleResumido {
        instalacao: Instalacao::interpretar("https://sei.test/sei").unwrap(),
        unidade: UnidadeExibida::nova("TESTE").unwrap(),
        recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
    };
    banco_cassettes::guardar(&mut banco, CENARIO, &controle).unwrap();
    registrar_orgaos(
        &mut banco,
        &controle.instalacao,
        CENARIO,
        &controle.unidade,
        &[
            Orgao {
                id: "0".into(),
                nome: "Todos".into(),
                selecionado: true,
            },
            Orgao {
                id: "28".into(),
                nome: "ABC".into(),
                selecionado: false,
            },
        ],
    )
    .unwrap();
    let escopo = Escopo {
        instalacao: &controle.instalacao,
        cenario: CENARIO,
        unidade: &controle.unidade,
    };
    let base = Criterios {
        orgaos: &["28"],
        q: "contrato",
        de: "01/12/2026",
        ate: "06/12/2026",
        restringe: true,
        descricao: "007",
        observacao: "",
    };
    let vizinho = Criterios {
        descricao: "7",
        ..base
    };
    let zero = Criterios {
        descricao: "zero",
        ..base
    };
    guardar_zero(&banco, escopo, zero).unwrap();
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
    for filtros in [base, vizinho] {
        for numero in [1, 2, 3] {
            guardar_pagina(&mut banco, escopo, filtros, &pagina(numero, 30)).unwrap();
        }
    }
    for total in [30, 31, 30] {
        guardar_pagina(&mut banco, escopo, base, &pagina(3, total)).unwrap();
        for descricao in ["007", "7", "zero", "desconhecido"] {
            for offset in [0, 10, 20, 30] {
                let mut corpo = format!("{DERIVADO}&txtDescricaoPesquisa={descricao}");
                if offset != 0 {
                    corpo = corpo
                        .replace("&sbmPesquisar=Pesquisar", "")
                        .replace("hdnInicio=0", &format!("hdnInicio={offset}"));
                }
                let resposta = responder_pesquisa(
                    "POST",
                    ALVO,
                    &corpo,
                    &banco,
                    &controle.instalacao,
                    CENARIO,
                );
                let positivo = offset < 30
                    && (descricao == "7" || (descricao == "007" && total == 30));
                let vazio = descricao == "zero" && offset == 0;
                assert_eq!(
                    resposta.estado,
                    if positivo || vazio {
                        Estado::Ok
                    } else {
                        Estado::DadosInsuficientes
                    },
                    "{descricao}/{offset}/{total}"
                );
                assert_eq!(resposta.corpo.contains("pesquisaSemResultado"), vazio);
                assert_eq!(resposta.corpo.contains("pesquisaResultado"), positivo);
            }
        }
        for offset in [0, 10, 20] {
            let observado = consultar_pagina(&banco, escopo, base, offset)
                .unwrap()
                .unwrap();
            assert_eq!(
                observado.total_declarado,
                if offset == 20 { total } else { 30 }
            );
        }
    }
}
