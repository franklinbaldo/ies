//! Links assinados: vida da geração de sessão, gravação literal, recusas
//! da URL e redação. Hashes sintéticos.
use super::tests::{instalacao, pasta};
use super::*;
use crate::acao_do_sei::AcaoDoSei;
use crate::instalacao::Instalacao;

const HASH_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HASH_B: &str = "0123456789abcdef0123456789ABCDEF0123456789abcdef0123456789abcdef";
const G1: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const G2: &str = "2222222222222222222222222222222222222222222222222222222222222222";

fn chave(geracao: &str) -> ChaveDoLink<'_> {
    ChaveDoLink {
        geracao_sessao: geracao,
        unidade: "110",
        acao: AcaoDoSei::ProcedimentoTrabalhar,
        alvo: "7",
    }
}

fn url(hash: &str) -> String {
    format!(
        "https://sei.exemplo/sei/controlador.php?acao=procedimento_trabalhar\
         &acao_origem=procedimento_controlar&id_procedimento=7\
         &infra_sistema=100000100&infra_unidade_atual=110&infra_hash={hash}"
    )
}

fn indice(nome: &str) -> IndiceLocal {
    IndiceLocal::em(pasta(nome).join(NOME_DO_ARQUIVO))
}

#[test]
fn link_volta_literal_so_na_mesma_geracao() {
    let indice = indice("link-geracao");
    let sei = instalacao();
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_B))
        .unwrap();
    let guardado = indice.link(&sei, chave(G1)).unwrap();
    assert_eq!(guardado.url(), url(HASH_B));
    assert_eq!(indice.link(&sei, chave(G2)), None);
    let outra_unidade = ChaveDoLink {
        unidade: "111",
        ..chave(G1)
    };
    assert_eq!(indice.link(&sei, outra_unidade), None);
    let outro_objeto = ChaveDoLink {
        alvo: "8",
        ..chave(G1)
    };
    assert_eq!(indice.link(&sei, outro_objeto), None);
    let outra = Instalacao::interpretar("https://sei.exemplo/outro").unwrap();
    assert_eq!(indice.link(&outra, chave(G1)), None);
    let outro_host = Instalacao::interpretar("https://outro.exemplo/sei").unwrap();
    assert_eq!(indice.link(&outro_host, chave(G1)), None);
}

#[test]
fn nova_observacao_da_mesma_chave_substitui() {
    let indice = indice("link-substitui");
    let sei = instalacao();
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_A))
        .unwrap();
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_B))
        .unwrap();
    assert_eq!(indice.link(&sei, chave(G1)).unwrap().url(), url(HASH_B));
}

#[test]
fn invalidacao_tardia_preserva_o_link_que_outro_processo_publicou() {
    let caminho = pasta("link-invalidacao-tardia").join(NOME_DO_ARQUIVO);
    let leitor = IndiceLocal::em(caminho.clone());
    let gravador = IndiceLocal::em(caminho);
    let sei = instalacao();
    let chave = chave(G1);
    gravador.registrar_link(&sei, chave, &url(HASH_A)).unwrap();
    let lido = leitor.link(&sei, chave).unwrap();

    gravador.registrar_link(&sei, chave, &url(HASH_B)).unwrap();
    leitor.esquecer_link_lido(&sei, chave, lido.url());
    let atualizado = leitor.link(&sei, chave).unwrap();
    assert!(atualizado.url() == url(HASH_B));

    leitor.esquecer_link_lido(&sei, chave, atualizado.url());
    assert_eq!(gravador.link(&sei, chave), None);
}

#[test]
fn descartar_outras_geracoes_mantem_a_atual_e_outras_instalacoes() {
    let indice = indice("link-descartar");
    let sei = instalacao();
    let outra = Instalacao::interpretar("https://sei.exemplo/outro").unwrap();
    let url_outra = url(HASH_A).replace("/sei/", "/outro/");
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_A))
        .unwrap();
    indice
        .registrar_link(&sei, chave(G2), &url(HASH_B))
        .unwrap();
    indice
        .registrar_link(&outra, chave(G1), &url_outra)
        .unwrap();
    indice.descartar_outras_geracoes(&sei, G2);
    assert_eq!(indice.link(&sei, chave(G1)), None);
    assert_eq!(indice.link(&sei, chave(G2)).unwrap().url(), url(HASH_B));
    assert_eq!(indice.link(&outra, chave(G1)).unwrap().url(), url_outra);
}

#[test]
fn esquecer_link_apaga_so_a_chave() {
    let indice = indice("link-esquecer");
    let sei = instalacao();
    let outra_acao = ChaveDoLink {
        acao: AcaoDoSei::ArvoreVisualizar,
        ..chave(G1)
    };
    let url_arvore = url(HASH_A).replace("procedimento_trabalhar", "arvore_visualizar");
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_B))
        .unwrap();
    indice
        .registrar_link(&sei, outra_acao, &url_arvore)
        .unwrap();
    indice.esquecer_link_lido(&sei, chave(G1), &url(HASH_B));
    assert_eq!(indice.link(&sei, chave(G1)), None);
    assert_eq!(indice.link(&sei, outra_acao).unwrap().url(), url_arvore);
}

/// Cada URL recusada e o fato verificável que a recusa.
fn urls_recusadas(boa: &str) -> Vec<(String, RegistroRecusado)> {
    vec![
        (
            boa.replace("https://", "http://"),
            RegistroRecusado::LinkNaoHttps,
        ),
        (
            boa.replace("https://", "HTTPS://"),
            RegistroRecusado::LinkNaoHttps,
        ),
        (
            boa.replace("controlador.php?", "controlador.php?a=b c&"),
            RegistroRecusado::LinkComCaractereProibido,
        ),
        (
            format!("{boa}#ancora"),
            RegistroRecusado::LinkComCaractereProibido,
        ),
        (
            boa.replace("sei/controlador", "sei\\controlador"),
            RegistroRecusado::LinkComCaractereProibido,
        ),
        (
            boa.replace("sei.exemplo", "outro.exemplo"),
            RegistroRecusado::LinkForaDaInstalacao,
        ),
        (
            boa.replace("/sei/", "/outro/"),
            RegistroRecusado::LinkForaDaInstalacao,
        ),
        (
            boa.replace("controlador.php", "controlador_externo.php"),
            RegistroRecusado::LinkForaDaInstalacao,
        ),
        (
            boa.replace("https://sei.exemplo", "https://u@sei.exemplo"),
            RegistroRecusado::LinkForaDaInstalacao,
        ),
        (
            boa.replace("controlador.php?", "controlador.php"),
            RegistroRecusado::LinkForaDaInstalacao,
        ),
        (
            boa.replace("acao_origem", "Acao_origem"),
            RegistroRecusado::LinkComConsultaNaoCanonica,
        ),
        (
            boa.replace("infra_sistema=100000100", "infra_sistema=1;2"),
            RegistroRecusado::LinkComConsultaNaoCanonica,
        ),
        (
            boa.replace("&id_procedimento=7", "&id_procedimento"),
            RegistroRecusado::LinkComConsultaNaoCanonica,
        ),
        (
            boa.replace("&id_procedimento=7", "&&id_procedimento=7"),
            RegistroRecusado::LinkComConsultaNaoCanonica,
        ),
        (
            boa.replace("acao=procedimento_trabalhar", "acao=arvore_visualizar"),
            RegistroRecusado::LinkSemAcaoUnicaIgual,
        ),
        (
            format!("{boa}&acao=procedimento_trabalhar"),
            RegistroRecusado::LinkSemAcaoUnicaIgual,
        ),
        (
            boa.replace("&infra_hash", "&outro"),
            RegistroRecusado::LinkSemInfraHashUnico,
        ),
        (
            format!("{boa}&infra_hash={HASH_B}"),
            RegistroRecusado::LinkSemInfraHashUnico,
        ),
        (
            boa.replace(HASH_A, &HASH_A[1..]),
            RegistroRecusado::LinkSemInfraHashUnico,
        ),
        (
            boa.replace(HASH_A, &HASH_A.replace('a', "g")),
            RegistroRecusado::LinkSemInfraHashUnico,
        ),
        (
            format!("{boa}&acao_ajax=x"),
            RegistroRecusado::LinkComAcaoAjax,
        ),
        (
            boa.replace("infra_unidade_atual=110", "infra_unidade_atual=111"),
            RegistroRecusado::LinkDeOutraUnidade,
        ),
    ]
}

#[test]
fn urls_recusadas_por_fato_verificavel() {
    let indice = indice("link-recusas");
    let sei = instalacao();
    let casos = urls_recusadas(&url(HASH_A));
    for (texto, esperado) in casos {
        assert_eq!(
            indice.registrar_link(&sei, chave(G1), &texto),
            Err(esperado),
            "{esperado:?}"
        );
    }
    assert_eq!(indice.link(&sei, chave(G1)), None);
    assert!(indice.ligado());
}

#[test]
fn chaves_invalidas_recusadas() {
    let indice = indice("link-chaves");
    let sei = instalacao();
    let casos = [
        (
            ChaveDoLink {
                geracao_sessao: "",
                ..chave(G1)
            },
            RegistroRecusado::GeracaoInvalida,
        ),
        (
            ChaveDoLink {
                geracao_sessao: "a b",
                ..chave(G1)
            },
            RegistroRecusado::GeracaoInvalida,
        ),
        (
            ChaveDoLink {
                unidade: "",
                ..chave(G1)
            },
            RegistroRecusado::UnidadeInvalida,
        ),
        (
            ChaveDoLink {
                unidade: "1\n",
                ..chave(G1)
            },
            RegistroRecusado::UnidadeInvalida,
        ),
        (
            ChaveDoLink {
                alvo: "a\tb",
                ..chave(G1)
            },
            RegistroRecusado::ObjetoInvalido,
        ),
    ];
    for (chave, esperado) in casos {
        assert_eq!(
            indice.registrar_link(&sei, chave, &url(HASH_A)),
            Err(esperado),
            "{esperado:?}"
        );
    }
}

#[test]
fn objeto_vazio_e_sem_unidade_na_url_sao_aceitos() {
    let indice = indice("link-sem-objeto");
    let sei = instalacao();
    let pesquisa = ChaveDoLink {
        acao: AcaoDoSei::ProtocoloPesquisar,
        alvo: "",
        ..chave(G1)
    };
    let texto = format!(
        "https://sei.exemplo/sei/controlador.php?acao=protocolo_pesquisar&infra_hash={HASH_A}"
    );
    indice.registrar_link(&sei, pesquisa, &texto).unwrap();
    assert_eq!(indice.link(&sei, pesquisa).unwrap().url(), texto);
}

#[test]
fn debug_redige_url_e_hash() {
    let indice = indice("link-debug");
    let sei = instalacao();
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_B))
        .unwrap();
    let guardado = indice.link(&sei, chave(G1));
    let texto = format!("{guardado:?} {indice:?}");
    for segredo in [HASH_B, "sei.exemplo", "infra_hash", G1] {
        assert!(!texto.contains(segredo), "{texto}");
    }
    assert!(texto.contains("redigida"), "{texto}");
}

#[test]
fn troca_de_unidade_apaga_todos_os_links_da_instalacao() {
    let indice = indice("link-troca");
    let sei = instalacao();
    let outra = Instalacao::interpretar("https://sei.exemplo/outro").unwrap();
    let url_outra = url(HASH_A).replace("/sei/", "/outro/");
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_A))
        .unwrap();
    indice
        .registrar_link(&sei, chave(G2), &url(HASH_B))
        .unwrap();
    indice
        .registrar_link(&outra, chave(G1), &url_outra)
        .unwrap();
    let chave_autocomplete = |origem, geracao| crate::indice_local::ChaveDoAutocomplete {
        origem,
        geracao,
        unidade: "110000001",
        acao: crate::acao_do_sei::AcaoAjaxDoSei::ContatoAutoCompletarPesquisa,
    };
    let origem_sei = sei.url_base();
    let origem_outra = outra.url_base();
    let oferta = crate::indice_local::OfertaDeAutocomplete {
        sigla: "TESTE".to_owned(),
        referer: format!("{origem_sei}/controlador.php?acao=protocolo_pesquisar"),
        url_relativa: "controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa".to_owned(),
        codificacao: crate::formulario_web::CodificacaoDaTela::Utf8,
        multiplo: true,
    };
    let primeira = chave_autocomplete(&origem_sei, G1);
    let segunda = chave_autocomplete(&origem_sei, G2);
    let fora = chave_autocomplete(&origem_outra, G1);
    for chave in [&primeira, &segunda, &fora] {
        indice.guardar_autocomplete(chave, &oferta);
        assert!(indice.oferta_autocomplete(chave).is_some());
    }
    assert_eq!(indice.invalidar_ofertas_da_troca(&sei, G1), Some(4));
    assert!(indice.oferta_autocomplete(&primeira).is_none());
    assert!(indice.oferta_autocomplete(&segunda).is_none());
    assert!(indice.oferta_autocomplete(&fora).is_some());
    assert_eq!(indice.link(&sei, chave(G1)), None);
    assert_eq!(indice.link(&sei, chave(G2)), None);
    assert!(indice.link(&outra, chave(G1)).is_some());
    assert_eq!(indice.invalidar_ofertas_da_troca(&sei, G1), Some(0));
    assert_eq!(
        IndiceLocal::desligado().invalidar_ofertas_da_troca(&sei, G1),
        None
    );
}

#[test]
fn troca_invalida_so_oferta_da_continuacao_da_instalacao_e_geracao() {
    let caminho = pasta("link-troca-oferta-paginacao").join(NOME_DO_ARQUIVO);
    let indice = IndiceLocal::em(caminho.clone()).com_relogio(|| 100.0);
    let sei = instalacao();
    let outra = Instalacao::interpretar("https://sei.exemplo/outro").unwrap();
    let origem = sei.url_base();
    let origem_outra = outra.url_base();
    let guardar = |escopo: &str, origem: &str, geracao: &str, oferta: &str| {
        let consulta = format!(
            r#"{{"unidade":"TESTE","origem":"{origem}","geracao":"{geracao}","unidade_id":"110","pagina":3,"pagina_emitida":2,"criterios":{{"termo":"termo preservado","considerar_documentos":true,"de":"2026-01-02"}},"oferta":{oferta}}}"#
        );
        let token = indice.guardar_continuacao(escopo, &consulta).unwrap();
        (escopo.to_owned(), token)
    };
    let com_oferta = r#"{"pagina_emitida":2,"pagina_seguinte":3,"marcador":"hash-assinado"}"#;
    let alvo = guardar("alvo", &origem, G1, com_oferta);
    let outra_geracao = guardar("outra-geracao", &origem, G2, com_oferta);
    let outra_instalacao = guardar("outra-instalacao", &origem_outra, G1, com_oferta);
    let invalido = indice
        .guardar_continuacao("json-invalido", "{json quebrado")
        .map(|token| ("json-invalido".to_owned(), token))
        .unwrap();
    let legado = indice
        .guardar_continuacao(
            "legado",
            r#"{"unidade":"TESTE","pagina":3,"pagina_emitida":2,"criterios":{"termo":"consulta legada","considerar_documentos":true},"oferta":{"marcador":"legado-preservado"}}"#,
        )
        .map(|token| ("legado".to_owned(), token))
        .unwrap();

    assert_eq!(indice.invalidar_ofertas_da_troca(&sei, G1), Some(0));

    let consulta = |chave: &(String, String)| indice.ler_continuacao(&chave.0, &chave.1).unwrap();
    let atualizada: serde_json::Value = serde_json::from_str(&consulta(&alvo)).unwrap();
    assert_eq!(atualizada["unidade"], "TESTE");
    assert_eq!(atualizada["origem"], origem.as_str());
    assert_eq!(atualizada["geracao"], G1);
    assert_eq!(atualizada["unidade_id"], "110");
    assert_eq!(atualizada["pagina"], 3);
    assert_eq!(atualizada["pagina_emitida"], 2);
    assert_eq!(atualizada["criterios"]["termo"], "termo preservado");
    assert_eq!(atualizada["criterios"]["de"], "2026-01-02");
    assert_eq!(atualizada["oferta"], serde_json::Value::Null);
    let json_outra_geracao: serde_json::Value =
        serde_json::from_str(&consulta(&outra_geracao)).unwrap();
    assert_eq!(json_outra_geracao["oferta"]["marcador"], "hash-assinado");
    let json_outra_instalacao: serde_json::Value =
        serde_json::from_str(&consulta(&outra_instalacao)).unwrap();
    assert_eq!(json_outra_instalacao["oferta"]["marcador"], "hash-assinado");
    assert_eq!(consulta(&invalido), "{json quebrado");
    let json_legado: serde_json::Value = serde_json::from_str(&consulta(&legado)).unwrap();
    assert!(json_legado.get("origem").is_none());
    assert_eq!(json_legado["oferta"]["marcador"], "legado-preservado");

    let ainda_vigente = IndiceLocal::em(caminho.clone()).com_relogio(|| 86_499.0);
    assert_eq!(
        ainda_vigente.ler_continuacao(&alvo.0, &alvo.1),
        Some(consulta(&alvo))
    );
    let expirada = IndiceLocal::em(caminho).com_relogio(|| 86_501.0);
    assert_eq!(expirada.ler_continuacao(&alvo.0, &alvo.1), None);
}

#[test]
fn exclusao_invalida_identidade_e_links_sem_afetar_vizinhos() {
    let indice = indice("exclusao-escopo");
    let sei = instalacao();
    let outra = Instalacao::interpretar("https://sei.exemplo/outro").unwrap();
    indice.registrar_processo(&sei, "N1", "7");
    indice.registrar_processo(&sei, "N2", "007");
    indice.registrar_processo(&outra, "N1", "7");
    indice
        .registrar_link(&sei, chave(G1), &url(HASH_A))
        .unwrap();
    indice
        .registrar_link(&sei, chave(G2), &url(HASH_B))
        .unwrap();
    let vizinho = ChaveDoLink {
        alvo: "007",
        ..chave(G1)
    };
    let url_vizinha = url(HASH_A).replace("id_procedimento=7&", "id_procedimento=007&");
    indice.registrar_link(&sei, vizinho, &url_vizinha).unwrap();
    let url_outra = url(HASH_A).replace("/sei/", "/outro/");
    indice
        .registrar_link(&outra, chave(G1), &url_outra)
        .unwrap();

    indice.esquecer_processo_excluido(&sei, "N1", "7");
    assert_eq!(indice.id_por_nup(&sei, "N1"), None);
    assert_eq!(indice.link(&sei, chave(G1)), None);
    assert_eq!(indice.link(&sei, chave(G2)), None);
    assert_eq!(indice.id_por_nup(&sei, "N2").as_deref(), Some("007"));
    assert!(indice.link(&sei, vizinho).is_some());
    assert_eq!(indice.id_por_nup(&outra, "N1").as_deref(), Some("7"));
    assert!(indice.link(&outra, chave(G1)).is_some());

    indice.registrar_processo(&sei, "N1", "8");
    indice.esquecer_processo_excluido(&sei, "N1", "7");
    assert_eq!(indice.id_por_nup(&sei, "N1").as_deref(), Some("8"));
}
