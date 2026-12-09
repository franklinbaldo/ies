use super::{
    ORIGEM, OrigemNaBancada, TIPO, banco, executar, executar_em_bancada_com_jornada,
    observar_criacao,
};

#[test]
fn cli_lista_tipos_de_processo_sem_abrir_cadastro() {
    let (saida, pedidos, contagens, tipos) =
        executar(&["--json", "cadastro", "listar-tipos-processo"]);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resposta: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resposta["unidade"], "TESTE");
    assert_eq!(
        resposta["tipos"],
        serde_json::json!([{"id": "12", "nome": TIPO}])
    );
    assert_eq!(resposta["total"], 1);
    assert_eq!(resposta["requisicoes"], 2);
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar 200",
            "GET procedimento_escolher_tipo 200"
        ]
    );
    assert_eq!(contagens, (0, 0));
    assert_eq!(tipos, 1);
}

#[test]
fn listar_tipos_aquece_o_catalogo_para_a_proxima_previa() {
    let listar = [
        "--json",
        "--unidade",
        "TESTE",
        "cadastro",
        "listar-tipos-processo",
    ];
    let previa = [
        "--json",
        "--unidade",
        "TESTE",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Ensaio com catálogo da sessão",
    ];
    let conferir = |saida: &std::process::Output, requisicoes| {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["requisicoes"], requisicoes);
        valor
    };
    let (primeira, _, (trilha_frio, trilha_quente), antes, depois) =
        executar_em_bancada_com_jornada(
            &listar,
            false,
            banco,
            observar_criacao,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM,
                corpo_post: None,
            },
            |executar, primeira, _, _| {
                let saida = executar(&previa);
                let resultado = conferir(&saida, 2);
                assert_eq!(resultado["tipo"], TIPO);
                assert_eq!(resultado["unidade"], "TESTE");
                assert_eq!(resultado["confirmado"], false);
                let quente = executar(&listar);
                assert_eq!(
                    conferir(primeira, 2)["tipos"],
                    conferir(&quente, 1)["tipos"]
                );
                Some(saida)
            },
        );
    assert!(primeira.status.success());
    assert_eq!(antes, depois);
    assert_eq!(
        trilha_frio,
        [
            "GET procedimento_controlar 200",
            "GET procedimento_escolher_tipo 200"
        ]
    );
    assert_eq!(
        trilha_quente,
        [
            "GET procedimento_escolher_tipo 200",
            "GET procedimento_gerar 200",
            "GET procedimento_escolher_tipo 200",
        ]
    );
}
