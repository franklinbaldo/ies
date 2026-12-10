//! A/B de `processo atribuir --unidade`: a abertura do próprio comando oferece
//! árvore fresca depois de conferir a tela de trabalho.
use super::*;

#[test]
fn baseline_unidade_explicita_reabre_trabalho_depois_do_post() {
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
        assert_eq!(
            resposta["requisicoes"], 10,
            "{indice:?}: {:?}",
            execucao.eventos
        );
        let trilha_da_operacao = &execucao.eventos[..10];
        let post = trilha_da_operacao
            .iter()
            .position(|evento| evento == "POST procedimento_atribuicao_cadastrar")
            .unwrap();
        assert_eq!(
            &trilha_da_operacao[post + 1..],
            [
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar"
            ],
            "{indice:?}: {:?}",
            execucao.eventos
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
