//! Reúso da árvore aberta e conferida no próprio `processo atribuir --unidade`.
use super::*;

#[test]
fn unidade_explicita_reusa_arvore_fresca_da_abertura() {
    for indice in [ModoDoIndice::Desligado, ModoDoIndice::Vazio] {
        let execucao = executar_com_previa(
            true,
            false,
            None,
            true,
            RespostaPost::Original,
            indice,
            FluxoDeExecucao::Confirmacao,
            Some("TESTE"),
        );
        assert!(
            execucao.confirmacao.status.success(),
            "{indice:?}: {}; {:?}",
            String::from_utf8_lossy(&execucao.confirmacao.stderr),
            execucao.eventos
        );
        let resposta: serde_json::Value =
            serde_json::from_slice(&execucao.confirmacao.stdout).unwrap();
        assert_eq!(resposta["confirmado"], true);
        assert_eq!(resposta["unidade"], "TESTE");
        assert_eq!(
            resposta["requisicoes"], 7,
            "{indice:?}: {:?}",
            execucao.eventos
        );
        let trilha = &execucao.eventos[..7];
        assert_eq!(
            &trilha[..5],
            [
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET procedimento_atribuicao_cadastrar"
            ],
            "a abertura conferiu o trabalho no mesmo comando: {trilha:?}"
        );
        let post = trilha
            .iter()
            .position(|evento| evento == "POST procedimento_atribuicao_cadastrar")
            .unwrap();
        assert_eq!(
            &trilha[post + 1..],
            ["GET procedimento_visualizar"],
            "{indice:?}: {trilha:?}"
        );
        assert_eq!(
            execucao
                .eventos
                .iter()
                .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
                .count(),
            1
        );
        assert_eq!(execucao.unidades, 1);
        assert_eq!(execucao.estado, "aluno2");
    }
}

#[test]
fn arvore_imediata_recusada_preserva_fallback_com_trabalho_e_unidade() {
    let execucao = executar_com_previa(
        true,
        false,
        None,
        true,
        RespostaPost::ArvoreDiretaInvalida,
        ModoDoIndice::Desligado,
        FluxoDeExecucao::Confirmacao,
        Some("TESTE"),
    );
    assert!(
        execucao.confirmacao.status.success(),
        "{}; {:?}",
        String::from_utf8_lossy(&execucao.confirmacao.stderr),
        execucao.eventos
    );
    let resposta: serde_json::Value = serde_json::from_slice(&execucao.confirmacao.stdout).unwrap();
    assert_eq!(resposta["confirmado"], true);
    assert_eq!(resposta["requisicoes"], 11, "{:?}", execucao.eventos);
    let pos_post = execucao
        .eventos
        .iter()
        .position(|evento| evento == "POST procedimento_atribuicao_cadastrar")
        .unwrap();
    assert_eq!(
        &execucao.eventos[pos_post + 1..pos_post + 6],
        [
            "GET procedimento_visualizar",
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar"
        ]
    );
    assert_eq!(
        execucao
            .eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
            .count(),
        1
    );
    assert_eq!(execucao.unidades, 1);
    assert_eq!(execucao.estado, "aluno2");
}
