//! Prévia e confirmação de concluir na mesma bancada HTTPS/SQLite do envio
//! (#564). Forma tela documentada no acervo GO; HTML sintético.
use super::*;

#[test]
fn concluir_previa_preserva_estado_e_nao_pede_tela_de_escrita() {
    let previa = ["--json", "processo", "concluir", NUP];
    let consulta = [
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    let (saidas, pedidos, estado) = executar(&[&previa, &consulta], false, None);
    assert!(
        saidas[1].status.success(),
        "consulta independente: {:?}",
        saidas[1]
    );
    let lido = json(&saidas[1]);
    assert_eq!(lido["numero"], NUP);
    assert_eq!(lido["id_procedimento"], "10");
    let unidades = lido["aberto_em"].as_array().unwrap();
    assert_eq!(unidades.len(), 1);
    assert_eq!(unidades[0]["sigla"], "ORIGEM");
    assert_eq!(estado.aberto_em, ["ORIGEM"]);
    assert!(
        pedidos
            .iter()
            .all(|p| p != "GET procedimento_concluir" && p != "POST procedimento_concluir"),
        "a prévia não pede a tela nem executa a ação: {pedidos:?}"
    );

    assert!(
        saidas[0].status.success(),
        "prévia: {:?}; pedidos {pedidos:?}",
        saidas[0]
    );
    let p = json(&saidas[0]);
    assert_eq!(p["nup"], NUP);
    assert_eq!(p["id_procedimento"], "10");
    assert_eq!(p["unidade"], "ORIGEM");
    assert_eq!(p["confirmado"], false);
    assert_eq!(p["alterado"], false);
    assert_eq!(p["forma"], "tela");
    assert_eq!(p["aberto_em"], serde_json::json!(["ORIGEM"]));
    assert_eq!(p["depois_esperado"], serde_json::json!([]));
    assert!(p.get("depois").is_none());
    assert_eq!(p["reconciliado_por_leitura"], false);
}

fn contar(pedidos: &[String], pedido: &str) -> usize {
    pedidos.iter().filter(|p| *p == pedido).count()
}

/// Confirmação na forma tela: GET da tela, um POST, releitura e consulta
/// independente. Efeito observado nas cassettes (só a unidade da sessão
/// sai de `aberto_em`); HTML, `infra_hash` e `Location` são sintéticos.
#[test]
fn concluir_confirmado_remove_a_unidade_com_um_post_e_consulta_confirma() {
    let confirmacao = ["--json", "processo", "concluir", NUP, "--confirmar"];
    let consulta = [
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    let (saidas, pedidos, estado) = executar(&[&confirmacao, &consulta], false, None);
    assert!(
        saidas[0].status.success(),
        "confirmação: {:?}; pedidos {pedidos:?}",
        saidas[0]
    );
    let c = json(&saidas[0]);
    assert_eq!(c["nup"], NUP);
    assert_eq!(c["unidade"], "ORIGEM");
    assert_eq!(c["confirmado"], true);
    assert_eq!(c["alterado"], true);
    assert_eq!(c["forma"], "tela");
    assert_eq!(c["aberto_em"], serde_json::json!(["ORIGEM"]));
    assert_eq!(c["depois"], serde_json::json!([]));
    assert_eq!(c["reconciliado_por_leitura"], false);
    assert_eq!(contar(&pedidos, "GET procedimento_concluir"), 1);
    assert_eq!(contar(&pedidos, "POST procedimento_concluir"), 1);
    let post = pedidos
        .iter()
        .position(|p| p == "POST procedimento_concluir");
    assert!(
        pedidos
            .iter()
            .rposition(|p| p == "GET procedimento_visualizar")
            > post,
        "a confirmação depende de uma leitura posterior ao POST: {pedidos:?}"
    );
    assert_eq!(estado.aberto_em, Vec::<String>::new());

    assert!(
        saidas[1].status.success(),
        "consulta independente: {:?}",
        saidas[1]
    );
    let lido = json(&saidas[1]);
    assert_eq!(lido["numero"], NUP);
    assert_eq!(lido["aberto_em"], serde_json::json!([]));
}

/// Releitura falha depois do POST: saída 1 tipada e nenhum segundo POST;
/// o SQLite mostra que a escrita ocorreu sem prova independente.
#[test]
fn concluir_sem_releitura_nao_confirma_e_nao_repete_o_post() {
    let confirmacao = ["--json", "processo", "concluir", NUP, "--confirmar"];
    let (saidas, pedidos, estado) = executar(&[&confirmacao], true, None);
    falha(&saidas[0], "NaoConfirmadoNaConclusao");
    assert_eq!(
        contar(&pedidos, "POST procedimento_concluir"),
        1,
        "{pedidos:?}"
    );
    assert_eq!(estado.aberto_em, Vec::<String>::new());
}

#[test]
fn concluir_e_reabrir_releem_arvore_publicada() {
    let concluir = ["--json", "processo", "concluir", NUP, "--confirmar"];
    let reabrir = ["--json", "processo", "reabrir", NUP, "--confirmar"];

    for (sem_indice, reabertura_esperada) in [(true, 7), (false, 5)] {
        let (saidas, trilha, estado) = executar_com_indice(&[&concluir, &reabrir], sem_indice);
        for saida in &saidas {
            assert!(saida.status.success(), "{saida:?}; HTTP {trilha:?}");
        }
        let conclusao = json(&saidas[0]);
        let reabertura = json(&saidas[1]);
        let fim_da_conclusao = conclusao["requisicoes"].as_u64().unwrap() as usize;
        let (trilha_conclusao, trilha_reabertura) = trilha.split_at(fim_da_conclusao);
        assert_eq!(
            reabertura["requisicoes"],
            trilha_reabertura.len(),
            "{trilha:?}"
        );
        assert!(
            trilha_conclusao.ends_with(&[
                String::from("POST procedimento_concluir"),
                String::from("GET procedimento_visualizar"),
            ]),
            "{trilha:?}"
        );
        assert!(
            trilha_reabertura.ends_with(&[
                String::from("GET procedimento_reabrir"),
                String::from("GET procedimento_visualizar"),
            ]),
            "{trilha:?}"
        );
        assert_eq!(
            (trilha_conclusao.len(), trilha_reabertura.len()),
            (7, reabertura_esperada),
            "{trilha:?}"
        );
        assert_eq!(contar(&trilha, "POST procedimento_concluir"), 1);
        assert_eq!(contar(&trilha, "GET procedimento_reabrir"), 1);
        assert_eq!(conclusao["depois"], serde_json::json!([]));
        assert_eq!(reabertura["depois"], serde_json::json!(["ORIGEM"]));
        assert_eq!(estado.aberto_em, ["ORIGEM"]);
        eprintln!(
            "sem_indice={sem_indice}, concluir={}, reabrir={}, total={}; HTTP {trilha:?}",
            trilha_conclusao.len(),
            trilha_reabertura.len(),
            trilha.len()
        );
    }
}

#[test]
fn concluir_e_reabrir_com_unidade_explicita() {
    let concluir = [
        "--json",
        "processo",
        "concluir",
        NUP,
        "--unidade",
        "ORIGEM",
        "--confirmar",
    ];
    let reabrir = [
        "--json",
        "processo",
        "reabrir",
        NUP,
        "--unidade",
        "ORIGEM",
        "--confirmar",
    ];

    for sem_indice in [true, false] {
        let (saidas, trilha, estado) = executar_com_indice(&[&concluir, &reabrir], sem_indice);
        for saida in &saidas {
            assert!(saida.status.success(), "{saida:?}; HTTP {trilha:?}");
        }
        let conclusao = json(&saidas[0]);
        let reabertura = json(&saidas[1]);
        let fim_da_conclusao = conclusao["requisicoes"].as_u64().unwrap() as usize;
        let (trilha_conclusao, trilha_reabertura) = trilha.split_at(fim_da_conclusao);
        assert_eq!(reabertura["requisicoes"], trilha_reabertura.len());
        for (trilha, escrita) in [
            (trilha_conclusao, "POST procedimento_concluir"),
            (trilha_reabertura, "GET procedimento_reabrir"),
        ] {
            assert_eq!(contar(trilha, escrita), 1, "{trilha:?}");
            let escrita = trilha.iter().position(|pedido| pedido == escrita).unwrap();
            assert_eq!(
                &trilha[escrita + 1..],
                ["GET procedimento_visualizar"],
                "{trilha:?}"
            );
        }
        assert_eq!(conclusao["depois"], serde_json::json!([]));
        assert_eq!(reabertura["depois"], serde_json::json!(["ORIGEM"]));
        assert_eq!(estado.aberto_em, ["ORIGEM"]);
        eprintln!(
            "unidade explícita: sem_indice={sem_indice}, concluir={}, reabrir={}; HTTP {trilha:?}",
            trilha_conclusao.len(),
            trilha_reabertura.len()
        );
    }
}

#[test]
fn concluir_com_reabertura_programada_persiste_em_cli_e_anti_ies() {
    let previa = [
        "--json",
        "processo",
        "concluir",
        NUP,
        "--reabrir-dias",
        "5",
        "--reabrir-dias-uteis",
    ];
    let confirmar = [
        "--json",
        "processo",
        "concluir",
        NUP,
        "--reabrir-dias",
        "5",
        "--reabrir-dias-uteis",
        "--confirmar",
    ];
    let (saidas, pedidos, estado) = executar(&[&previa, &confirmar], false, None);
    for saida in &saidas {
        assert!(saida.status.success(), "{saida:?}; pedidos {pedidos:?}");
    }
    let p = json(&saidas[0]);
    assert_eq!(p["confirmado"], false);
    assert_eq!(p["reabrir_dias"], 5);
    assert_eq!(p["reabrir_dias_uteis"], true);
    let c = json(&saidas[1]);
    assert_eq!(c["confirmado"], true);
    assert_eq!(c["alterado"], true);
    assert_eq!(c["reabrir_dias"], 5);
    assert_eq!(c["reabrir_dias_uteis"], true);
    assert_eq!(c["depois"], serde_json::json!([]));
    assert_eq!(contar(&pedidos, "POST procedimento_concluir"), 1);
    assert_eq!(estado.aberto_em, Vec::<String>::new());
}

#[test]
fn enviar_com_notificar_email_e_reabertura_programada_e_conflito_manter_aberto() {
    let conflito = [
        "--json",
        "processo",
        "enviar",
        NUP,
        "--para",
        "DESTINO",
        "--manter-aberto",
        "--reabrir-dias",
        "3",
    ];
    let enviar = [
        "--json",
        "processo",
        "enviar",
        NUP,
        "--para",
        "DESTINO",
        "--notificar-email",
        "--reabrir-dias",
        "3",
        "--reabrir-dias-uteis",
        "--confirmar",
    ];
    let (saidas, pedidos, estado) = executar(&[&conflito, &enviar], false, None);
    assert_eq!(saidas[0].status.code(), Some(2), "{:?}", saidas[0]);
    assert!(saidas[1].status.success(), "{:?}; {pedidos:?}", saidas[1]);
    let e = json(&saidas[1]);
    assert_eq!(e["confirmado"], true);
    assert_eq!(e["alterado"], true);
    assert_eq!(e["notificar_email"], true);
    assert_eq!(e["reabrir_dias"], 3);
    assert_eq!(e["reabrir_dias_uteis"], true);
    assert_eq!(e["depois"], serde_json::json!(["DESTINO"]));
    assert_eq!(contar(&pedidos, "POST procedimento_enviar"), 1);
    assert_eq!(estado.aberto_em, ["DESTINO"]);
}
