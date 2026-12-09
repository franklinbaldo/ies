//! A/B da abertura de `processo prazo`: índice desligado vs. índice frio e
//! aquecido por uma prévia na mesma sessão/unidade.
use super::*;

#[test]
fn cli_confirma_prazo_com_indice_quente_sem_perder_releitura() {
    let argumentos = [&[][..], &["--ate", "20/11/2026", "--confirmar"][..]];
    let mut jornadas = Vec::with_capacity(2);
    let mut totais = Vec::with_capacity(2);
    let mut trilhas = Vec::with_capacity(2);
    for usar_indice in [false, true] {
        let (saidas, pedidos, estado_final) =
            executar_sequencia_com_indice("sem", &argumentos, false, Some(usar_indice));
        assert_eq!(saidas.len(), 2);
        let mut requisicoes = Vec::with_capacity(saidas.len());
        for (saida, confirmado) in saidas.iter().zip([false, true]) {
            assert_eq!(
                saida.status.code(),
                Some(0),
                "índice={usar_indice} stdout={} stderr={} pedidos={pedidos:?}",
                String::from_utf8_lossy(&saida.stdout),
                String::from_utf8_lossy(&saida.stderr)
            );
            let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["confirmado"], confirmado);
            if usar_indice {
                assert!(json.get("avisos").is_none(), "índice={usar_indice}: {json}");
            }
            requisicoes.push(json["requisicoes"].as_u64().expect("contagem JSON"));
        }
        assert_eq!(estado_final, (Some("20/11/2026".into()), false));
        let escrita = pedidos
            .iter()
            .position(|pedido| pedido == "POST controle_prazo_definir")
            .expect("POST único de definição");
        assert_eq!(
            pedidos
                .iter()
                .filter(|pedido| *pedido == "POST controle_prazo_definir")
                .count(),
            1
        );
        assert!(
            pedidos[escrita + 1..]
                .iter()
                .any(|pedido| pedido == "GET controle_prazo_definir"),
            "a releitura independente deve vir após o POST: {pedidos:?}"
        );
        if usar_indice {
            let abertura = usize::try_from(requisicoes[0]).expect("contagem cabe em usize");
            assert_eq!(
                pedidos.get(abertura).map(String::as_str),
                Some("GET procedimento_trabalhar"),
                "primeira ação da confirmação valida a unidade pelo trabalho guardado: {pedidos:?}"
            );
        }
        jornadas.push(requisicoes);
        totais.push(pedidos.len());
        trilhas.push(format!("índice={usar_indice}: {pedidos:?}"));
    }
    assert_eq!(
        jornadas,
        [vec![4, 6], vec![4, 5]],
        "contagens por prévia/confirmação; trilhas={trilhas:?}"
    );
    assert_eq!(totais, [10, 9], "totais das jornadas; trilhas={trilhas:?}");
}
