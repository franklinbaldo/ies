//! A/B de prazo excluir após `unidade recebidos`, que já colhe o menu de prazos.
use super::*;

#[test]
fn recebidos_reusa_menu_de_prazos_na_previa_e_confirmacao() {
    let comandos: [&[&str]; 2] = [&["--excluir"], &["--excluir", "--confirmar"]];
    let mut observados = Vec::new();
    for usar_indice in [false, true] {
        let (saidas, pedidos, estado_final) =
            executar_sequencia_com_recebidos("data", &comandos, false, Some(usar_indice), true);
        assert_eq!(
            saidas.len(),
            3,
            "recebidos, prévia e confirmação: {pedidos:?}"
        );
        assert!(
            saidas.iter().all(|saida| saida.status.success()),
            "índice={usar_indice}: {pedidos:?}"
        );
        let previa: serde_json::Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
        let confirmacao: serde_json::Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
        assert_eq!(previa["confirmado"], false);
        assert_eq!(confirmacao["confirmado"], true);
        assert_eq!(confirmacao["atual"]["tipo"], "sem_prazo");
        assert_eq!(estado_final, (None, false));
        let contagens = (
            previa["requisicoes"].as_u64().unwrap() as usize,
            confirmacao["requisicoes"].as_u64().unwrap() as usize,
            pedidos.len(),
        );
        observados.push((usar_indice, contagens));
        assert_eq!(pedidos[0], "GET procedimento_controlar");
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.as_str() == "POST controle_prazo_excluir")
                .count(),
            1,
            "um único POST: {pedidos:?}"
        );
        assert!(
            pedidos.windows(2).any(
                |janela| janela == ["POST controle_prazo_excluir", "GET controle_prazo_listar"]
            ),
            "releitura fresca da lista após a escrita: {pedidos:?}"
        );
        let escrita = pedidos
            .iter()
            .position(|p| p == "POST controle_prazo_excluir")
            .unwrap();
        assert_eq!(
            &pedidos[escrita + 1..],
            [
                "GET controle_prazo_listar",
                "GET procedimento_visualizar",
                "GET controle_prazo_definir",
            ],
            "a confirmação relê lista e árvore sem reabrir trabalho: {pedidos:?}"
        );
        if usar_indice {
            assert_eq!(
                &pedidos[1..4],
                [
                    "GET procedimento_trabalhar",
                    "GET procedimento_visualizar",
                    "GET controle_prazo_listar"
                ],
                "a lista guardada dispensa Controle sem tirar leitura fresca: {pedidos:?}"
            );
            assert!(
                !pedidos[4..].contains(&"GET procedimento_controlar".to_owned()),
                "o caminho aquecido repetiu Controle: {pedidos:?}"
            );
        } else {
            assert_eq!(
                &pedidos[1..5],
                [
                    "GET procedimento_controlar",
                    "GET procedimento_trabalhar",
                    "GET procedimento_visualizar",
                    "GET controle_prazo_listar",
                ],
                "a prévia usa Controle já lido na abertura; a lista continua fresca: {pedidos:?}"
            );
        }
    }
    assert_eq!(observados, [(false, (4, 8, 13)), (true, (3, 7, 11))]);
}
