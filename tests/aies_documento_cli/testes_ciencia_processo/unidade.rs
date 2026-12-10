use super::*;

#[test]
fn processo_ciente_com_unidade_explicita_rele_a_atividade() {
    let previa = [
        "--json",
        "processo",
        "ciente",
        NUP_CIENTE,
        "--unidade",
        "TESTE",
    ];
    let mut confirmar = previa.to_vec();
    confirmar.push("--confirmar");

    for indice in [false, true] {
        let pasta = Pasta::nova();
        preparar_processo(&pasta);
        let (antes, trilha_previa) = executar_rastreando(&pasta, &previa, None, Some(indice));
        assert!(antes.status.success(), "{antes:?}; {trilha_previa:?}");
        let antes = json(&antes);
        assert_eq!(antes["verificado"], false);
        assert_eq!(antes["requisicoes"], trilha_previa.len());
        assert_eq!(trilha_previa.len(), 4);
        assert!(
            !trilha_previa
                .iter()
                .any(|p| p == "GET procedimento_ciencia")
        );

        let (resultado, trilha) = executar_rastreando(&pasta, &confirmar, None, Some(indice));
        assert!(resultado.status.success(), "{resultado:?}; {trilha:?}");
        let resultado = json(&resultado);
        assert_eq!(resultado["requisicoes"], trilha.len());
        assert_eq!(trilha.len(), if indice { 6 } else { 8 }, "{trilha:?}");
        assert_eq!(resultado["id_procedimento"], "7");
        assert_eq!(resultado["unidade"], "TESTE");
        assert_eq!(resultado["verificado"], true);
        assert_eq!(resultado["usuario"], "agente-de-teste");
        let atividade = resultado["id_atividade"]
            .as_str()
            .expect("atividade confirmada");
        assert_eq!(
            trilha
                .iter()
                .filter(|p| *p == "GET procedimento_ciencia")
                .count(),
            1,
            "{trilha:?}"
        );
        let escrita = trilha
            .iter()
            .position(|p| p == "GET procedimento_ciencia")
            .unwrap();
        assert!(
            trilha[escrita + 1..]
                == [
                    String::from("GET procedimento_visualizar"),
                    String::from("GET protocolo_ciencia_listar"),
                ],
            "{trilha:?}"
        );
        let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
        let gravada: String = banco.query_row(
            "SELECT id_atividade FROM ciencia_processo WHERE origem=?1 AND cenario=?2 AND id_procedimento='7'",
            rusqlite::params![ORIGEM, CENARIO],
            |r| r.get(0)
        ).unwrap();
        assert_eq!(atividade, gravada);
        eprintln!(
            "ciência explícita: índice={indice}, prévia={}, confirmação={}; HTTP {trilha:?}",
            trilha_previa.len(),
            trilha.len()
        );
    }
}
