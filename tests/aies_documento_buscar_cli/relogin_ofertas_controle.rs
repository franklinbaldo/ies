use super::*;

#[test]
fn busca_e_lista_versoes_com_os_mesmos_argumentos_e_controle_variavel() {
    let args = ["--json", "documento", "listar-versoes", TERMO_EXATO];
    for (publica_oferta, requisicoes, pedidos_b) in [(false, 10, 5), (true, 9, 4)] {
        let pasta = Pasta::nova_com_indice();
        let busca = executar_requisicoes(
            &pasta,
            &["--json", "documento", "buscar", TERMO_EXATO],
            EstadoDeBusca::DocumentoExato,
            3,
            Abertura::OfertaDocumental { indice: true },
        );
        let busca = json_da_busca(&busca, 3);
        assert_eq!(busca["resultado"], "documento_unico");

        let (saida, trilha) = comando_com_relogin_com_oferta(
            &pasta,
            &args,
            EstadoDeBusca::DocumentoExato,
            false,
            publica_oferta,
        );
        assert!(
            saida.status.success(),
            "oferta={publica_oferta}; {}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let leitura: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(leitura["numero"], TERMO_EXATO);
        assert_eq!(leitura["processo"], "00001.000001/2026-01");
        assert_eq!(leitura["versao_atual"], 1);
        assert_eq!(leitura["relogin"], true);
        assert_eq!(leitura["requisicoes"], requisicoes);
        assert_eq!(trilha.pedidos_por_etapa, [1, 4, pedidos_b]);
        assert!(!trilha.a_pos_login);
        assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
        assert_eq!(
            leitura["requisicoes"].as_u64().unwrap(),
            trilha.acoes.len() as u64
        );
    }
}
