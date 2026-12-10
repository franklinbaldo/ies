use super::{Modo, NUP, Value, com_bancada, ponto_de_controle_estado};

#[test]
fn consultar_ponto_prepara_previa_e_confirmacao() {
    const LER: &[&str] = &["--json", "processo", "pontos-de-controle", NUP, "__indice"];
    for (retirada, unidade) in [
        (false, None),
        (true, None),
        (false, Some("TESTE")),
        (true, Some("TESTE")),
    ] {
        let ([antes, previa, recibo, depois], eventos) =
            com_bancada(Modo::Completa, ponto_de_controle_estado, |chamar| {
                let ler = |args: &[&str]| {
                    let unidade_global =
                        unidade.map_or_else(Vec::new, |sigla| vec!["--unidade", sigla]);
                    let args = [unidade_global.as_slice(), args].concat();
                    let saida = chamar(&args);
                    assert!(
                        saida.status.success(),
                        "{}",
                        String::from_utf8_lossy(&saida.stderr)
                    );
                    serde_json::from_slice::<Value>(&saida.stdout).unwrap()
                };
                let antes = ler(LER);
                let mut alterar = vec!["--json", "processo", "ponto-de-controle", NUP, "__indice"];
                if retirada {
                    alterar.push("--retirar");
                } else {
                    alterar.extend(["--ponto", "02"]);
                }
                let previa = ler(&alterar);
                alterar.push("--confirmar");
                let recibo = ler(&alterar);
                let depois = ler(LER);
                [antes, previa, recibo, depois]
            });
        let solicitado = if retirada { Value::Null } else { "02".into() };
        assert_eq!(antes["ponto_atual"], "01");
        if let Some(sigla) = unidade {
            for saida in [&antes, &previa, &recibo, &depois] {
                assert_eq!(saida["unidade"], sigla);
            }
        }
        assert_eq!(previa["estado"], "previa");
        assert_eq!(recibo["estado"], "confirmado");
        assert_eq!(recibo["id_procedimento"], "10");
        assert_eq!(previa["ponto_solicitado"], solicitado);
        assert_eq!(recibo["ponto_solicitado"], solicitado);
        assert_eq!(depois["ponto_atual"], solicitado);
        assert_eq!(
            [antes, previa, recibo, depois].map(|saida| saida["requisicoes"].as_u64().unwrap()),
            [4, 1, 3, 1],
            "{eventos:?}"
        );
        assert_eq!(
            eventos,
            [
                "GET procedimento_controlar",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET andamento_situacao_gerenciar",
                "GET andamento_situacao_gerenciar",
                "GET andamento_situacao_gerenciar",
                "POST andamento_situacao_gerenciar",
                "GET andamento_situacao_gerenciar",
                "GET andamento_situacao_gerenciar"
            ]
        );
    }
}
