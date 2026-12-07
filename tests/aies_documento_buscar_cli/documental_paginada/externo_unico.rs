//! O POST do PEN3 seleciona um documento externo e responde 302.
use super::*;
use anti_ies::Estado;
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_documento::{DestinoDocumento, registrar_nome_externo_unico};

#[path = "pen3_externo_unico.rs"]
mod prova;

const PEN3: &str = "https://sei.orgao3.tramita.processoeletronico.gov.br/sei";

fn destino() -> DestinoDocumento {
    DestinoDocumento {
        id_documento: prova::ID_DOCUMENTO.into(),
        id_procedimento: prova::ID_PROCESSO.into(),
    }
}

pub(super) fn preparar(banco: &Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    let escopo = Escopo {
        instalacao,
        cenario: CENARIO,
        unidade: &unidade,
    };
    for _ in 0..2 {
        registrar_nome_externo_unico(banco, escopo, prova::TERMO, &destino()).unwrap();
    }
}

pub(super) fn verificar_wire(cabecalho: &str, corpo: &[u8]) {
    assert!(cabecalho.starts_with("POST /sei/controlador.php?"));
    assert!(cabecalho.contains("acao=protocolo_pesquisar"));
    assert_eq!(
        avancada::filtro_efetivo(corpo),
        avancada::filtro_efetivo(prova::POST.as_bytes())
    );
}

#[test]
fn nome_externo_redireciona_sem_seguir_a_arvore_na_cli() {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "documento",
        "buscar",
        "--tipo-documental",
        "externos",
        "--nome-na-arvore",
        prova::TERMO,
    ];
    let saida = executar_com_estado(&pasta, &args, EstadoDeBusca::ExternoUnico);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "documento_unico");
    assert_eq!(json["tipo_documental"], "externos");
    assert_eq!(json["nome_na_arvore"], prova::TERMO);
    assert_eq!(
        json["documento"],
        serde_json::json!({"id": prova::ID_DOCUMENTO})
    );
    assert_eq!(
        json["processo"],
        serde_json::json!({"id": prova::ID_PROCESSO})
    );
    let pagina_2 = executar_com_estado(
        &Pasta::nova(),
        &[args.as_slice(), &["--pagina", "2"]].concat(),
        EstadoDeBusca::ExternoUnico,
    );
    assert_eq!(pagina_2.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&pagina_2.stderr).contains("PaginaForaDoIntervalo"));
    assert!(pagina_2.stdout.is_empty());
}

fn banco_com_observacao() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(PEN3).unwrap();
    preparar_estado(&mut banco, &instalacao, EstadoDeBusca::DocumentoExato);
    preparar(&banco, &instalacao);
    (banco, instalacao)
}

fn buscar(banco: &Connection, instalacao: &Instalacao, corpo: &str) -> anti_ies::Resposta {
    anti_ies::pesquisa_documento::responder_pesquisa(
        "POST",
        "/sei/controlador.php?acao=protocolo_pesquisar",
        corpo,
        banco,
        instalacao,
        CENARIO,
    )
}

#[test]
fn nome_externo_reproduz_o_302_gravado_com_chave_exata() {
    let (banco, instalacao) = banco_com_observacao();
    let resposta = buscar(&banco, &instalacao, prova::POST);
    assert_eq!(resposta.estado.codigo_http(), prova::STATUS);
    assert_eq!(resposta.tipo_conteudo, prova::TIPO_RESPOSTA);
    assert_eq!(resposta.corpo.as_bytes(), prova::CORPO);
    assert!(resposta.corpo_binario.is_none());
    // O caminho, a ordem e as identidades são comparáveis. Os valores do
    // contexto e da assinatura são próprios da bancada e do oráculo.
    let forma = |location: &str| {
        let (caminho, query) = location.split_once('?').unwrap();
        let parametros = query
            .split('&')
            .map(|par| {
                let (nome, valor) = par.split_once('=').unwrap();
                let valor = match nome {
                    "infra_sistema" | "infra_unidade_atual" => {
                        assert!(valor.bytes().all(|b| b.is_ascii_digit()) && !valor.is_empty());
                        ""
                    }
                    "infra_hash" => {
                        assert!(valor.len() == 64 && valor.bytes().all(|b| b.is_ascii_hexdigit()));
                        ""
                    }
                    _ => valor,
                };
                (nome.to_owned(), valor.to_owned())
            })
            .collect::<Vec<_>>();
        (caminho.to_owned(), parametros)
    };
    assert_eq!(
        forma(resposta.localizacao.as_deref().unwrap()),
        forma(prova::LOCATION)
    );

    let com_protocolo = prova::POST.replace(
        "&txtProtocoloPesquisa=",
        &format!("&txtProtocoloPesquisa={TERMO_EXATO}"),
    );
    let sem_nome = prova::POST.replace(
        "txtNomeArvoreDocumentoPesquisa=teste",
        "txtNomeArvoreDocumentoPesquisa=",
    );
    for (caso, diferente) in [
        (
            "outro nome",
            prova::POST.replace(
                "txtNomeArvoreDocumentoPesquisa=teste",
                "txtNomeArvoreDocumentoPesquisa=outro",
            ),
        ),
        (
            "gerados",
            prova::POST.replace("chkSinDocumentosRecebidos=S", "chkSinDocumentosGerados=S"),
        ),
        ("texto livre", sem_nome.replace("&q=&", "&q=teste&")),
        (
            "número próprio",
            sem_nome.replace(
                "&txtNumeroDocumentoPesquisa=&",
                "&txtNumeroDocumentoPesquisa=teste&",
            ),
        ),
        (
            "segunda página",
            prova::POST.replace("hdnInicio=0", "hdnInicio=10"),
        ),
        (
            "assinante sem seleção",
            prova::POST.replace("&txtAssinante=", "&txtAssinante=outro"),
        ),
        ("protocolo concomitante", com_protocolo.clone()),
    ] {
        assert_ne!(diferente, prova::POST, "{caso}");
        let resposta = buscar(&banco, &instalacao, &diferente);
        assert_eq!(resposta.estado, Estado::DadosInsuficientes, "{caso}");
        assert!(resposta.localizacao.is_none(), "{caso}");
    }
    let protocolo_apenas = com_protocolo
        .replace(
            "txtNomeArvoreDocumentoPesquisa=teste",
            "txtNomeArvoreDocumentoPesquisa=",
        )
        .replace(
            "&chkSinDocumentosRecebidos=S",
            "&chkSinDocumentosRecebidos=S&chkSinDocumentosGerados=S",
        );
    let conhecido = buscar(&banco, &instalacao, &protocolo_apenas);
    assert_eq!(conhecido.estado, Estado::Redirecionamento);
    assert!(conhecido.localizacao.unwrap().contains("id_documento=42&"));
}

#[test]
fn nome_externo_redirecionado_recusa_resultados_contraditorios() {
    let criterios = Criterios {
        termo: "",
        q: "",
        numero_proprio: "",
        nome_na_arvore: prova::TERMO,
        tipo_documental: "externos",
        descricao: "",
        observacao: "",
    };
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for contradicao_e_pagina in [false, true] {
        let (mut banco, instalacao) = banco_com_observacao();
        if contradicao_e_pagina {
            pesquisa_documento::registrar_pagina(
                &mut banco,
                &instalacao,
                CENARIO,
                &unidade,
                criterios,
                &PaginaObservada {
                    pagina: 2,
                    inicio: 11,
                    fim: 11,
                    total_declarado: 11,
                    linhas: vec![],
                },
            )
            .unwrap();
        } else {
            pesquisa_documento::registrar_sem_resultado(
                &banco,
                &instalacao,
                CENARIO,
                &unidade,
                criterios,
            )
            .unwrap();
        }
        let resposta = buscar(&banco, &instalacao, prova::POST);
        assert_eq!(resposta.estado, Estado::DadosInsuficientes);
        assert!(resposta.localizacao.is_none());
    }
}
