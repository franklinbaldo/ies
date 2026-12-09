//! A/B da abertura de `processo prazo`: índice desligado vs. índice frio e
//! aquecido por uma prévia na mesma sessão/unidade.
use super::*;

#[test]
fn cli_confirma_prazo_com_indice_quente_sem_perder_releitura() {
    let argumentos = [&[][..], &["--ate", "20/11/2026", "--confirmar"][..]];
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
            requisicoes.push(json["requisicoes"].as_u64().expect("contagem JSON"));
        }
        let esperado = if usar_indice { [4, 4] } else { [5, 7] };
        assert_eq!(
            requisicoes,
            esperado,
            "índice={usar_indice}; saídas={:?}; trilha={pedidos:?}",
            saidas
                .iter()
                .map(|saida| String::from_utf8_lossy(&saida.stdout))
                .collect::<Vec<_>>()
        );
        assert_eq!(estado_final, (Some("20/11/2026".into()), false));
        assert_eq!(
            pedidos.len(),
            if usar_indice { 8 } else { 12 },
            "índice={usar_indice}: {pedidos:?}"
        );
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
    }
}
