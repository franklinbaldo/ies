use super::*;

#[test]
fn busca_e_lista_versoes_reusa_controle_autenticado_do_relogin() {
    let pasta = Pasta::nova_com_indice();
    let modo = Abertura::OfertaDocumental { indice: true };
    let busca = executar_requisicoes(
        &pasta,
        &["--json", "documento", "buscar", TERMO_EXATO],
        EstadoDeBusca::DocumentoExato,
        3,
        modo,
    );
    let busca = json_da_busca(&busca, 3);
    assert_eq!(busca["resultado"], "documento_unico");

    let (saida, trilha) = comando_com_relogin(
        &pasta,
        &[
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "listar-versoes",
            TERMO_EXATO,
        ],
        EstadoDeBusca::DocumentoExato,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let leitura: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(leitura["numero"], TERMO_EXATO);
    assert_eq!(leitura["processo"], "00001.000001/2026-01");
    assert_eq!(leitura["versao_atual"], 1);
    assert_eq!(leitura["relogin"], true);
    assert_eq!(leitura["requisicoes"], 9);
    assert_eq!(trilha.pedidos_por_etapa, [1, 4, 4]);
    assert!(!trilha.a_pos_login);
    assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
    assert_eq!(
        leitura["requisicoes"].as_u64().unwrap(),
        trilha.acoes.len() as u64
    );
}
