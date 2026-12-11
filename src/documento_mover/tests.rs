use super::*;
use crate::instalacao::Instalacao;

#[test]
fn somente_arvore_neutra_e_inequivoca_do_processo_pode_ser_reusada() {
    let base = "https://sei.test/sei/controlador.php?acao=procedimento_visualizar&id_procedimento=10&infra_sistema=1&infra_unidade_atual=2&infra_hash=ASSINADO";
    assert!(url_de_arvore_processual(base, "10"));
    assert!(url_de_arvore_processual(
        &format!("{base}&id_documento="),
        "10"
    ));
    for url in [
        format!("{base}&id_documento=20"),
        format!("{base}&id_documento=&id_documento="),
        format!("{base}&id_protocolo=20"),
        format!("{base}&id_procedimento=10"),
        base.replace("procedimento_visualizar", "documento_visualizar"),
    ] {
        assert!(!url_de_arvore_processual(&url, "10"));
    }
    assert!(!url_de_arvore_processual(base, "11"));
}

#[test]
fn link_serve_apenas_a_identidade_pedida() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let url = format!(
        "controlador.php?acao=documento_mover&id_procedimento=10&id_documento=21&infra_hash={}",
        "a".repeat(64)
    );
    assert!(conferir_url(&instalacao, &url, "10", "21").is_ok());
    assert!(conferir_url(&instalacao, &url, "11", "21").is_err());
    assert!(conferir_url(&instalacao, &url, "10", "22").is_err());
}

#[test]
fn aceite_exige_identidade_composta_e_mesma_origem() {
    let post = "https://sei.test/sei/controlador.php?acao=documento_mover";
    let loc =
        "controlador.php?acao=documento_mover&id_procedimento=10&id_documento=21-30&resultado=1";
    assert!(aceite(loc, post, "10", "21"));
    assert!(!aceite(loc, post, "10", "22"));
    assert!(!aceite(loc, post, "11", "21"));
    assert!(!aceite(&loc.replace("21-30", "21"), post, "10", "21"));
}

#[test]
fn consulta_de_destino_unica() {
    let html = "new infraAjaxComplementar('txtProcedimentoDestino','controlador_ajax.php?acao_ajax=protocolo_RI1023');";
    assert_eq!(
        url_ajax(html).unwrap(),
        "controlador_ajax.php?acao_ajax=protocolo_RI1023"
    );
    assert!(url_ajax(&format!("{html}{html}")).is_err());
}

#[test]
fn falha_de_uma_releitura_preserva_o_resumo_da_outra() {
    let html = crate::arvore_processo::tests::arvore(&[
        crate::arvore_processo::tests::no_processo(0, "20", "00001.000002/2026-01"),
        crate::arvore_processo::tests::no_documento(1, "30", "20", "123"),
    ]);
    let arvore_destino =
        crate::arvore_processo::ler_arvore(&html, "00001.000002/2026-01", "20").unwrap();
    let feito = Movimentacao {
        numero: "123".into(),
        id_documento: "30".into(),
        processo_origem: "00001.000001/2026-01".into(),
        id_origem: "10".into(),
        processo_destino: "00001.000002/2026-01".into(),
        id_destino: "20".into(),
        motivo: "sintético".into(),
        confirmado: false,
        alterado: false,
        requisicoes: 0,
        resposta_post_reconhecida: Some(true),
    };

    let erro = releituras::comprovar(
        Err(anyhow::anyhow!("falha sintética da origem")),
        Ok(arvore_destino),
        &feito,
    )
    .unwrap_err()
    .to_string();

    assert!(erro.contains("falha sintética da origem"), "{erro}");
    assert!(
        erro.contains("árvore do destino lida (20/00001.000002/2026-01)"),
        "{erro}"
    );
    assert!(erro.contains("documento observado=true"), "{erro}");
}
