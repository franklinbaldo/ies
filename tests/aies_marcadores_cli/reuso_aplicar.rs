use super::{Caso, execucao::executar_com_opcoes};

fn medir(caso: Caso, aquecida: bool, confirmar: bool) -> (u64, Vec<String>, serde_json::Value) {
    let (requisicoes, prefixo, eventos, mut resultado) =
        executar_com_opcoes(caso, aquecida, !aquecida, false);
    let inicio = prefixo;
    let fim = inicio + usize::try_from(requisicoes).unwrap();
    let eventos = eventos[inicio..fim].to_vec();
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "GET andamento_marcador_gerenciar")
            .count(),
        1 + usize::from(confirmar),
        "leitura do marcador e releitura após a confirmação: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "GET andamento_marcador_cadastrar")
            .count(),
        1,
        "o catálogo e o formulário precisam ser servidos: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_cadastrar")
            .count(),
        usize::from(confirmar),
        "confirmação com uma única escrita: {eventos:?}"
    );
    resultado.as_object_mut().unwrap().remove("requisicoes");
    (requisicoes, eventos, resultado)
}

#[test]
fn aplicar_marcador_mede_catalogo_escrita_e_releitura_com_e_sem_indice() {
    let fria_previa = medir(Caso::AtribuirAusente, false, false);
    let quente_previa = medir(Caso::AtribuirAusente, true, false);
    let fria_confirmacao = medir(Caso::AtribuirConfirmado, false, true);
    let quente_confirmacao = medir(Caso::AtribuirConfirmado, true, true);

    assert_eq!(fria_previa.0, 5);
    assert_eq!(quente_previa.0, 4);
    assert_eq!(fria_previa.2, quente_previa.2);
    assert_eq!(fria_confirmacao.0, 10);
    assert_eq!(quente_confirmacao.0, 8);
    assert_eq!(fria_confirmacao.2, quente_confirmacao.2);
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
