use super::{Caso, execucao::executar_com_opcoes};

fn trecho(caso: Caso, aquecida: bool, confirmar: bool) -> (u64, Vec<String>) {
    let (requisicoes, prefixo, eventos, _) =
        executar_com_opcoes(caso, aquecida, !aquecida, false, None);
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
    assert_eq!(fria_confirmacao.0, 6);
    assert_eq!(quente_confirmacao.0, 5);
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
            "a releitura fresca da lista após o POST é obrigatória: {eventos:?}"
        );
    }
    let post = fria_confirmacao
        .1
        .iter()
        .position(|evento| evento == "POST andamento_marcador_remover")
        .unwrap();
    assert_eq!(
        fria_confirmacao.1[post + 1],
        "GET andamento_marcador_gerenciar"
    );
    eprintln!(
        "Retirar marcador: confirmação fria={} {:#?}; índice inicialmente vazio={} {:#?}",
        fria_confirmacao.0, fria_confirmacao.1, quente_confirmacao.0, quente_confirmacao.1
    );
}

#[test]
fn retirar_com_unidade_explicita_rele_o_gerenciador_depois_do_post() {
    let (requisicoes, _, eventos, _) =
        executar_com_opcoes(Caso::RetirarConfirmado, false, true, false, Some("TESTE"));
    let post = eventos
        .iter()
        .position(|evento| evento == "POST andamento_marcador_remover")
        .unwrap();
    assert_eq!(requisicoes, 6);
    let fim = usize::try_from(requisicoes).unwrap();
    assert_eq!(
        &eventos[post + 1..fim],
        ["GET andamento_marcador_gerenciar"]
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_remover")
            .count(),
        1
    );
}
