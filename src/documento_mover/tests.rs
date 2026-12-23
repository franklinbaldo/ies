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
        estado: EstadoDaMovimentacao::Enviada {
            resposta_post_reconhecida: true,
        },
        requisicoes: 0,
    };

    let erro = releituras::comprovar(
        Err(crate::processo_obter::ErroProcessoObter::Transporte(
            crate::transporte::FalhaTransporte::Rede,
        )),
        Ok(arvore_destino),
        &feito,
        None,
    )
    .unwrap_err();
    assert!(matches!(
        erro,
        releituras::ErroDaMovimentacao::MovimentacaoIncerta {
            origem: Err(origem),
            destino: Ok(destino),
            ..
        } if matches!(
            origem.as_ref(),
            crate::processo_obter::ErroProcessoObter::Transporte(crate::transporte::FalhaTransporte::Rede)
        )
            && destino.processo == "00001.000002/2026-01"
            && destino.documento_observado
    ));
}

#[test]
fn recusa_explicita_prevalece_com_as_duas_observacoes_preservadas() {
    let nup_origem = "00001.000001/2026-01";
    let nup_destino = "00001.000002/2026-01";
    let link = crate::arvore_processo::tests_movidos::href_do_destino("20", "30");
    let movido = crate::arvore_processo::tests_movidos::html_do_movido(&link, nup_destino);
    let html_origem = crate::arvore_processo::tests::arvore(&[
        crate::arvore_processo::tests::no_processo(0, "10", nup_origem),
        crate::arvore_processo::tests::no_documento(1, "31", "10", "124"),
        crate::arvore_processo::tests_movidos::no_movido(2, "30-40", "10", "123"),
    ])
    .replace("Nos[2].html = '';", &format!("Nos[2].html = '{movido}';"));
    let mut arvore_origem =
        crate::arvore_processo::ler_arvore(&html_origem, nup_origem, "10").unwrap();
    crate::arvore_processo::ler_destinos_dos_movidos(
        &Instalacao::interpretar("https://sei.test/sei").unwrap(),
        &html_origem,
        &mut arvore_origem,
    )
    .unwrap();
    let html_destino = crate::arvore_processo::tests::arvore(&[
        crate::arvore_processo::tests::no_processo(0, "20", nup_destino),
        crate::arvore_processo::tests::no_documento(1, "30", "20", "123"),
    ]);
    let arvore_destino =
        crate::arvore_processo::ler_arvore(&html_destino, nup_destino, "20").unwrap();
    let feito = Movimentacao {
        numero: "123".into(),
        id_documento: "30".into(),
        processo_origem: nup_origem.into(),
        id_origem: "10".into(),
        processo_destino: nup_destino.into(),
        id_destino: "20".into(),
        motivo: "sintético".into(),
        estado: EstadoDaMovimentacao::Enviada {
            resposta_post_reconhecida: false,
        },
        requisicoes: 0,
    };
    let rejeicao = anyhow::Error::new(
        crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
            "recusa sintética".into(),
        ),
    );

    let erro = releituras::comprovar(
        Ok(arvore_origem),
        Ok(arvore_destino),
        &feito,
        Some(rejeicao),
    )
    .unwrap_err();
    assert!(matches!(
        erro,
        releituras::ErroDaMovimentacao::MovimentacaoRecusadaPeloSei {
            recusa,
            origem: Ok(origem),
            destino: Ok(destino),
        } if matches!(
            recusa.downcast_ref::<crate::formulario_web::ErroSubmissaoFormulario>(),
            Some(crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem))
                if mensagem == "recusa sintética"
        ) && origem.vinculo_de_saida_observado == Some(true) && destino.documento_observado
    ));
}

#[test]
fn recusa_explicita_nao_recebe_embrulho_movimentacao_incerta() {
    let feito = Movimentacao {
        numero: "123".into(),
        id_documento: "30".into(),
        processo_origem: "00001.000001/2026-01".into(),
        id_origem: "10".into(),
        processo_destino: "00001.000002/2026-01".into(),
        id_destino: "20".into(),
        motivo: "sintético".into(),
        estado: EstadoDaMovimentacao::Enviada {
            resposta_post_reconhecida: false,
        },
        requisicoes: 0,
    };
    let erro_rede = || {
        Err(crate::processo_obter::ErroProcessoObter::Transporte(
            crate::transporte::FalhaTransporte::Rede,
        ))
    };

    let recusado = releituras::comprovar(
        erro_rede(),
        erro_rede(),
        &feito,
        Some(anyhow::Error::new(
            crate::formulario_web::ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
                "Documento bloqueado".into(),
            ),
        )),
    )
    .unwrap_err();
    let mapeado_recusa = mapear_erro_releituras(recusado, &feito);
    let cadeia_recusa = format!("{mapeado_recusa:#}");
    assert!(cadeia_recusa.contains("MovimentacaoRecusadaPeloSei"));
    assert!(cadeia_recusa.contains("Documento bloqueado"));
    assert!(!cadeia_recusa.contains("MovimentacaoIncerta"));

    let incerto = releituras::comprovar(erro_rede(), erro_rede(), &feito, None).unwrap_err();
    let mapeado_incerto = mapear_erro_releituras(incerto, &feito);
    assert!(format!("{mapeado_incerto:#}").contains("MovimentacaoIncerta"));
}
