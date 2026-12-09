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
        1 + 2 * usize::from(confirmar),
        "a prévia lê a lista uma vez; a confirmação lê lista e formulário antes do POST e relê após: {eventos:?}"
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
    assert_eq!(fria_confirmacao.0, 10);
    assert_eq!(quente_confirmacao.0, 8);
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
}
