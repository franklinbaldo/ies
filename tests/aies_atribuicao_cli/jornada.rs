//! Jornada CLI de prévia e confirmação com índice desligado ou inicialmente vazio.
use super::*;

#[test]
fn previa_e_confirmacao_reaproveitam_arvore_publicada_no_mesmo_sqlite() {
    for (indice, total_esperado, confirmacao_esperada) in [
        (ModoDoIndice::Desligado, 12, 7),
        (ModoDoIndice::Vazio, 10, 5),
    ] {
        let (previa, confirmacao, eventos, unidades, estado) =
            executar_jornada_com_indice(false, indice);
        assert!(
            previa.status.success(),
            "prévia {indice:?}: {}; {eventos:?}",
            String::from_utf8_lossy(&previa.stderr)
        );
        assert!(
            confirmacao.status.success(),
            "confirmação {indice:?}: {}; {eventos:?}",
            String::from_utf8_lossy(&confirmacao.stderr)
        );
        let previa_json: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
        let confirmacao_json: serde_json::Value =
            serde_json::from_slice(&confirmacao.stdout).unwrap();
        assert_eq!(previa_json["confirmado"], false);
        assert_eq!(confirmacao_json["confirmado"], true);
        assert_eq!(previa_json["requisicoes"], 5);
        assert_eq!(confirmacao_json["requisicoes"], confirmacao_esperada);
        assert_eq!(eventos.len(), total_esperado);
        assert_eq!(unidades, 1);
        assert_eq!(estado, "aluno2");
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| evento.as_str() == "POST procedimento_atribuicao_cadastrar")
                .count(),
            1,
            "um POST de atribuição na jornada {indice:?}: {eventos:?}"
        );
        let inicio_confirmacao = previa_json["requisicoes"].as_u64().unwrap() as usize;
        let trilha_confirmacao = &eventos[inicio_confirmacao..];
        assert_eq!(
            trilha_confirmacao.last().map(String::as_str),
            Some("GET procedimento_visualizar"),
            "a leitura da árvore posterior ao POST permanece independente: {eventos:?}"
        );
    }
}
