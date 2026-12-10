use super::{CENARIO, Modo, NUP, Value, com_bancada, json, ponto_de_controle_estado};

#[test]
fn abertura_do_processo_antecipa_duas_leituras_distintas() {
    let ((referencia, reuso), eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = ponto_de_controle_estado();
            iesei::processo_acessos_externos::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let ler = |indice| {
                let comandos: [&[&str]; 3] = [
                    &[
                        "--json",
                        "processo",
                        NUP,
                        "--sem-andamentos",
                        "--sem-propriedades",
                        "--sem-marcadores",
                        indice,
                    ],
                    &["--json", "processo", "pontos-de-controle", NUP, indice],
                    &["--json", "processo", "acessos-externos", NUP, indice],
                ];
                comandos.map(|comando| {
                    let saida = chamar(comando);
                    assert!(
                        saida.status.success(),
                        "{}",
                        String::from_utf8_lossy(&saida.stderr)
                    );
                    serde_json::from_slice::<Value>(&saida.stdout).unwrap()
                })
            };
            (ler("__sem_indice"), ler("__indice"))
        },
    );
    assert_eq!(referencia[1]["ponto_atual"], "01");
    assert_eq!(reuso[1]["opcoes"], referencia[1]["opcoes"]);
    assert_eq!(referencia[2]["itens"], json!([]));
    assert_eq!(reuso[2]["itens"], referencia[2]["itens"]);
    for (saidas, contagens) in [(&referencia, [3, 4, 4]), (&reuso, [3, 2, 2])] {
        assert_eq!(
            saidas
                .each_ref()
                .map(|saida| saida["requisicoes"].as_u64().unwrap()),
            contagens
        );
    }
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
        ]
    );
}
