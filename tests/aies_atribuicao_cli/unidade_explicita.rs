//! Baseline de `processo atribuir --unidade`: a abertura do comando já lê
//! Controle, trabalho e árvore antes de abrir o formulário.
use super::*;

#[test]
fn baseline_unidade_explicita_releitura_pos_post() {
    for (indice, total, apos_post) in [
        (
            ModoDoIndice::Desligado,
            10,
            &[
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
            ][..],
        ),
        (
            ModoDoIndice::Vazio,
            8,
            &["GET procedimento_trabalhar", "GET procedimento_visualizar"][..],
        ),
    ] {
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
            resposta["requisicoes"], total,
            "{indice:?}: {:?}",
            execucao.eventos
        );
        let trilha = &execucao.eventos[..total];
        let post = trilha
            .iter()
            .position(|evento| evento == "POST procedimento_atribuicao_cadastrar")
            .unwrap();
        assert_eq!(&trilha[post + 1..], apos_post, "{indice:?}: {trilha:?}");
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
