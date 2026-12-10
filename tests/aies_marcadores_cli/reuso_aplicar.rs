use super::{Caso, execucao::executar_com_opcoes};

fn medir(caso: Caso, aquecida: bool, confirmar: bool) -> (u64, Vec<String>, serde_json::Value) {
    let (requisicoes, prefixo, eventos, mut resultado) =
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
    assert_eq!(fria_confirmacao.0, 7);
    assert_eq!(quente_confirmacao.0, 6);
    assert_eq!(fria_confirmacao.2, quente_confirmacao.2);
    eprintln!(
        "Aplicar marcador: confirmação fria={} {:#?}; índice inicialmente vazio={} {:#?}",
        fria_confirmacao.0, fria_confirmacao.1, quente_confirmacao.0, quente_confirmacao.1
    );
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
    let post = fria_confirmacao
        .1
        .iter()
        .position(|evento| evento == "POST andamento_marcador_cadastrar")
        .unwrap();
    assert_eq!(
        fria_confirmacao.1[post + 1],
        "GET andamento_marcador_gerenciar"
    );
}

#[test]
fn aplicar_com_unidade_explicita_rele_o_gerenciador_depois_do_post() {
    let (requisicoes, _, eventos, _) =
        executar_com_opcoes(Caso::AtribuirConfirmado, false, true, false, Some("TESTE"));
    let post = eventos
        .iter()
        .position(|evento| evento == "POST andamento_marcador_cadastrar")
        .unwrap();
    assert_eq!(requisicoes, 7);
    let fim = usize::try_from(requisicoes).unwrap();
    assert_eq!(
        &eventos[post + 1..fim],
        ["GET andamento_marcador_gerenciar"]
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST andamento_marcador_cadastrar")
            .count(),
        1
    );
}
