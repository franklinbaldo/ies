use super::*;

#[test]
fn movimento_rele_origem_pelo_link_ja_publicado_no_controle() {
    let (saida, trilha) = executar_com_estado(
        true,
        EstadoExtra::MovimentoNoControle,
        &[
            "--json",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_PDF,
            "--para",
            NUP_B,
            "--motivo",
            "Conferência do vínculo",
            "--confirmar",
        ],
    );
    assert_eq!(saida.status.code(), Some(0), "trilha={trilha:?}");
    let resultado = json(&saida);
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(resultado["requisicoes"], 9, "trilha={trilha:?}");
    assert_eq!(trilha.len(), 9, "trilha={trilha:?}");
    assert_eq!(
        trilha[..3],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert_eq!(
        trilha[5..],
        [
            "POST documento_mover",
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|acao| *acao == "POST documento_mover")
            .count(),
        1
    );
}

#[test]
fn movimento_volta_ao_trabalho_quando_a_arvore_processual_expira() {
    for unidade in [None, Some("TESTE")] {
        conferir_expiracao_da_arvore(unidade);
    }
}

fn conferir_expiracao_da_arvore(unidade: Option<&str>) {
    let mut args = vec![
        "--json",
        "documento",
        "--processo",
        NUP_A,
        "mover",
        DOC_PDF,
        "--para",
        NUP_B,
        "--motivo",
        "Conferência do vínculo",
        "--confirmar",
    ];
    if let Some(unidade) = unidade {
        args.extend(["--unidade", unidade]);
    }
    let (saida, trilha) = mover_com_arvore_da_origem_expirada(&args);
    assert_eq!(saida.status.code(), Some(0), "trilha={trilha:?}");
    assert_eq!(json(&saida)["confirmado"], true);
    assert_eq!(trilha.len(), 12, "trilha={trilha:?}");
    assert_eq!(trilha[6], "POST documento_mover");
    assert_eq!(
        &trilha[7..],
        [
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|acao| *acao == "POST documento_mover")
            .count(),
        1
    );
}

#[test]
fn movimento_gravado_com_releitura_do_destino_indisponivel_nao_repete_post() {
    let (saida, trilha) = executar_com_falha_de_releitura(
        true,
        EstadoExtra::Movimento(true),
        true,
        false,
        &[
            "--json",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_PDF,
            "--para",
            NUP_B,
            "--motivo",
            "Conferência do vínculo",
            "--confirmar",
        ],
    );
    assert_eq!(saida.status.code(), Some(1), "trilha={trilha:?}");
    assert!(
        saida.stdout.is_empty(),
        "não publicar sucesso sem releitura"
    );
    let erro = String::from_utf8_lossy(&saida.stderr);
    for esperado in [
        "MovimentacaoIncerta",
        "não repita a confirmação",
        "vinculo_de_saida_observado: Some(true)",
        "destino: Err",
        DOC_PDF,
        NUP_A,
        NUP_B,
    ] {
        assert!(erro.contains(esperado), "faltou {esperado}: {erro}");
    }
    assert_eq!(
        trilha
            .iter()
            .filter(|p| p.as_str() == "POST documento_mover")
            .count(),
        1,
        "a falha após a gravação não autoriza retry: {trilha:?}"
    );
    // O oráculo SQLite de Movimento(true) também exige o vínculo
    // persistido e a preservação do documento vizinho.
}

#[test]
fn movimento_para_a_propria_origem_recusa_antes_do_post() {
    let (saida, trilha) = executar_movimento(
        false,
        &[
            "--json",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_PDF,
            "--para",
            NUP_A,
            "--motivo",
            "Conferência do vínculo",
            "--confirmar",
        ],
    );
    assert_eq!(saida.status.code(), Some(1), "trilha={trilha:?}");
    assert!(saida.stdout.is_empty());
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("Destino é a própria origem"), "{erro}");
    assert!(!erro.contains("MovimentacaoIncerta"), "{erro}");
    assert!(
        !trilha.iter().any(|p| p == "POST documento_mover"),
        "{trilha:?}"
    );
}
