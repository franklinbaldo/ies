use super::{Caso, execucao::executar_com_opcoes};

fn trecho(caso: Caso, aquecida: bool, confirmar: bool) -> (u64, Vec<String>) {
    let (requisicoes, prefixo, eventos, _) = executar_com_opcoes(caso, aquecida, !aquecida, false);
    let inicio = prefixo;
    let fim = inicio + usize::try_from(requisicoes).unwrap();
    let eventos = eventos[inicio..fim].to_vec();
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "GET andamento_marcador_gerenciar")
            .count(),
        1 + usize::from(confirmar),
        "a lista é lida antes; confirmação preserva a releitura independente após o POST: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_remover")
            .count(),
        usize::from(confirmar),
        "a escrita é única: {eventos:?}"
    );
    (requisicoes, eventos)
}

#[test]
fn retirar_marcador_mede_previa_e_confirmacao_com_arvore_fria_ou_indexada() {
    let fria_previa = trecho(Caso::RetirarPresente, false, false);
    let quente_previa = trecho(Caso::RetirarPresente, true, false);
    let fria_confirmacao = trecho(Caso::RetirarConfirmado, false, true);
    let quente_confirmacao = trecho(Caso::RetirarConfirmado, true, true);

    assert_eq!(fria_previa.0, 4);
    assert_eq!(quente_previa.0, 3);
    assert_eq!(fria_confirmacao.0, 9);
    assert_eq!(quente_confirmacao.0, 7);
    assert!(
        fria_confirmacao
            .1
            .iter()
            .any(|evento| evento == "GET procedimento_controlar")
    );
    assert!(
        quente_confirmacao
            .1
            .iter()
            .any(|evento| evento == "GET procedimento_trabalhar")
    );
    assert!(
        quente_confirmacao
            .1
            .iter()
            .all(|evento| evento != "GET procedimento_controlar")
    );
    for eventos in [&fria_confirmacao.1, &quente_confirmacao.1] {
        let post = eventos
            .iter()
            .position(|evento| evento == "POST andamento_marcador_remover")
            .unwrap();
        assert_eq!(
            eventos[..post]
                .iter()
                .filter(|evento| evento.as_str() == "GET andamento_marcador_gerenciar")
                .count(),
            1
        );
        assert!(
            eventos[post + 1..]
                .iter()
                .any(|evento| evento == "GET andamento_marcador_gerenciar"),
            "a reabertura do processo deve levar à releitura da lista: {eventos:?}"
        );
    }
}
