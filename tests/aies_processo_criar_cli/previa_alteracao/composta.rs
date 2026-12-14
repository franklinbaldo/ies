//! Contraprova E2E de edição composta e associações múltiplas de `ies processo alterar`.
use super::cadastro::{SENTINELA, banco_com_cadastro, fotografar};
use super::*;

fn banco_composto() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_cadastro();
    criacao_processo::registrar(
        &banco,
        &instalacao,
        CENARIO,
        &TipoDeProcesso {
            id: "013".into(),
            nome: "Outro tipo".into(),
            id_assunto: "22".into(),
            assunto: "000.02 - Sugestão posterior".into(),
        },
    )
    .unwrap();
    let terceiro =
        criacao_processo::criar(&banco, &instalacao, CENARIO, "12", "Terceiro", "TESTE").unwrap();
    assert_eq!(terceiro.nup, "00000.000003/2026-01");
    (banco, instalacao)
}

#[test]
fn edicao_composta_completa_grava_em_post_unico_apos_previa() {
    let args_previa = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--tipo",
        "Outro tipo",
        "--especificacao",
        "Nova especificação composta",
        "--observacao",
        "Obs linha 1\nObs linha 2",
        "--retirar-assunto",
        "21",
        "--incluir-assunto",
        "000.02",
        "--retirar-interessado",
        "021",
        "--retirar-interessado",
        "020",
        "--incluir-interessado",
        "Entidade sentinela",
        "--nivel",
        "restrito",
        "--hipotese-legal",
        "031#Base A",
    ];
    let (previa, _, pedidos_previa, antes_previa, depois_previa) =
        executar_em_bancada(&args_previa, false, false, banco_composto, fotografar);
    assert!(previa.status.success(), "{previa:?}");
    assert_eq!(antes_previa, depois_previa);
    assert!(
        pedidos_previa
            .iter()
            .all(|p| !p.starts_with("POST procedimento_alterar ")),
        "{pedidos_previa:?}"
    );
    let previa_json: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(previa_json["alteracao_necessaria"], true);
    assert_eq!(previa_json["confirmado"], false);
    assert_eq!(previa_json["alterado"], false);
    assert_eq!(previa_json["pedido"]["tipo"], "013#Outro tipo");
    assert_eq!(
        previa_json["pedido"]["especificacao"],
        "Nova especificação composta"
    );
    assert_eq!(
        previa_json["pedido"]["observacao"],
        "Obs linha 1\nObs linha 2"
    );
    assert_eq!(previa_json["pedido"]["nivel"], "restrito#031#Base A");

    let mut args_conf = args_previa.to_vec();
    args_conf.push("--confirmar");
    let (conf, releitura, (pedidos_conf, pedidos_rel), _, _) = executar_em_bancada_com_fases(
        &args_conf,
        true,
        false,
        banco_composto,
        fotografar,
        |_, _| {},
    );
    assert!(
        conf.status.success(),
        "stderr={} pedidos={pedidos_conf:?}",
        String::from_utf8_lossy(&conf.stderr)
    );
    let conf_json: serde_json::Value = serde_json::from_slice(&conf.stdout).unwrap();
    assert_eq!(conf_json["alteracao_necessaria"], true);
    assert_eq!(conf_json["confirmado"], true);
    assert_eq!(conf_json["alterado"], true);
    assert_eq!(conf_json["reconciliado_por_leitura"], false);
    assert_eq!(conf_json["pedido"]["tipo"], "013#Outro tipo");
    assert_eq!(
        conf_json["pedido"]["especificacao"],
        "Nova especificação composta"
    );
    assert_eq!(
        conf_json["pedido"]["observacao"],
        "Obs linha 1\nObs linha 2"
    );
    assert_eq!(conf_json["pedido"]["nivel"], "restrito#031#Base A");
    assert_eq!(
        conf_json["pedido"]["assuntos"],
        serde_json::json!(["022#000.02 - Sugestão posterior"])
    );
    assert_eq!(
        conf_json["pedido"]["interessados"],
        serde_json::json!(["21#Entidade & <A> + %", "022#Entidade sentinela"])
    );
    assert_eq!(
        pedidos_conf
            .iter()
            .filter(|p| p.starts_with("POST procedimento_alterar "))
            .count(),
        2,
        "esperava 1 POST de recarga de tipo + 1 POST de salvamento: {pedidos_conf:?}"
    );
    assert_eq!(
        pedidos_conf
            .iter()
            .filter(|p| p.as_str() == "POST procedimento_alterar 302")
            .count(),
        1,
        "{pedidos_conf:?}"
    );
    assert!(
        pedidos_rel.iter().all(|p| !p.starts_with("POST ")),
        "{pedidos_rel:?}"
    );

    let rel = releitura.unwrap();
    assert!(rel.status.success(), "{rel:?}");
    let rel_json: serde_json::Value = serde_json::from_slice(&rel.stdout).unwrap();
    assert_eq!(rel_json["propriedades"]["tipo"], "Outro tipo");
    assert_eq!(
        rel_json["propriedades"]["especificacao"],
        "Nova especificação composta"
    );
    assert_eq!(
        rel_json["propriedades"]["observacoes"],
        "Obs linha 1\nObs linha 2"
    );
    assert_eq!(rel_json["propriedades"]["nivel_de_acesso"], "restrito");
    assert_eq!(rel_json["propriedades"]["hipotese_legal"], "Base A");
    assert_eq!(
        rel_json["propriedades"]["assuntos"],
        serde_json::json!([{"codigo": "000.02", "descricao": "Sugestão posterior"}])
    );
    assert_eq!(
        rel_json["propriedades"]["interessados"],
        serde_json::json!(["Entidade & <A> + %", "Entidade sentinela"])
    );
}

#[test]
fn multiplos_interessados_e_substituicao_assunto_unico() {
    let args = [
        "--json",
        "processo",
        "alterar",
        "00000.000003/2026-01",
        "--retirar-assunto",
        "022",
        "--incluir-assunto",
        "000.01",
        "--incluir-interessado",
        "Entidade distinta",
        "--incluir-interessado",
        "Entidade sentinela",
        "--confirmar",
    ];
    let (saida, _, pedidos, _, _) =
        executar_em_bancada(&args, false, false, banco_composto, fotografar);
    assert!(
        saida.status.success(),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["alterado"], true);
    assert_eq!(
        json["pedido"]["assuntos"],
        serde_json::json!(["21#000.01 - Assunto de Ensaio"])
    );
    assert_eq!(
        json["pedido"]["interessados"],
        serde_json::json!(["020#Entidade distinta", "022#Entidade sentinela"])
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.starts_with("POST procedimento_alterar "))
            .count(),
        1,
        "{pedidos:?}"
    );
}

#[test]
fn edicao_composta_noop_e_conflito_mesmo_id_sem_post() {
    let noop_args = [
        "--json",
        "processo",
        "alterar",
        SENTINELA,
        "--observacao",
        "Sentinela",
        "--incluir-assunto",
        "000.02",
        "--incluir-interessado",
        "Entidade sentinela",
        "--nivel",
        "publico",
        "--confirmar",
    ];
    let (noop, _, pedidos_noop, antes_noop, depois_noop) =
        executar_em_bancada(&noop_args, false, false, banco_composto, fotografar);
    assert!(noop.status.success(), "{noop:?}");
    assert_eq!(antes_noop, depois_noop);
    assert!(
        pedidos_noop
            .iter()
            .all(|p| !p.starts_with("POST procedimento_alterar ")),
        "{pedidos_noop:?}"
    );
    let noop_json: serde_json::Value = serde_json::from_slice(&noop.stdout).unwrap();
    assert_eq!(noop_json["alteracao_necessaria"], false);
    assert_eq!(noop_json["alterado"], false);

    for conflito in [
        [
            "--json",
            "processo",
            "alterar",
            NUP,
            "--incluir-assunto",
            "000.01",
            "--retirar-assunto",
            "21",
            "--confirmar",
        ]
        .as_slice(),
        [
            "--json",
            "processo",
            "alterar",
            NUP,
            "--incluir-interessado",
            "Entidade distinta",
            "--retirar-interessado",
            "020",
            "--confirmar",
        ]
        .as_slice(),
    ] {
        let (erro, _, pedidos_erro, antes_erro, depois_erro) =
            executar_em_bancada(conflito, false, false, banco_composto, fotografar);
        assert!(!erro.status.success());
        assert_eq!(antes_erro, depois_erro);
        assert!(
            pedidos_erro
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar ")),
            "{pedidos_erro:?}"
        );
    }
}

#[test]
fn alterar_prioridade_inclusao_substituicao_e_remocao() {
    let snap = |b: &Connection, i: &Instalacao| (fotografar(b, i), observar(b, i));
    let previa = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--prioridade",
        "Pessoa com Deficiência - PcD",
    ];
    let (s_prev, _, p_prev, antes_prev, depois_prev) =
        executar_em_bancada(&previa, false, false, banco_composto, snap);
    assert!(s_prev.status.success(), "{s_prev:?}");
    assert_eq!(antes_prev, depois_prev);
    assert!(
        p_prev
            .iter()
            .all(|p| !p.starts_with("POST procedimento_alterar "))
    );
    let j_prev: serde_json::Value = serde_json::from_slice(&s_prev.stdout).unwrap();
    assert_eq!(j_prev["alteracao_necessaria"], true);
    assert!(j_prev["anterior"].get("prioridade").is_none());
    assert_eq!(
        j_prev["pedido"]["prioridade"],
        "1#Pessoa com Deficiência - PcD"
    );

    let incluir = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--prioridade",
        "1",
        "--confirmar",
    ];
    let (s_inc, r_inc, (p_inc, _), _, depois_inc) =
        executar_em_bancada_com_fases(&incluir, true, false, banco_composto, snap, |_, _| {});
    assert!(s_inc.status.success(), "{s_inc:?}");
    let j_inc: serde_json::Value = serde_json::from_slice(&s_inc.stdout).unwrap();
    assert_eq!(j_inc["alterado"], true);
    assert_eq!(
        j_inc["pedido"]["prioridade"],
        "1#Pessoa com Deficiência - PcD"
    );
    assert_eq!(depois_inc.1.prioridade_id.as_deref(), Some("1"));
    assert_eq!(
        p_inc
            .iter()
            .filter(|p| p.starts_with("POST procedimento_alterar "))
            .count(),
        1
    );
    let jr_inc: serde_json::Value =
        serde_json::from_slice(&r_inc.expect("releitura").stdout).unwrap();
    assert_eq!(
        jr_inc["propriedades"]["prioridade"],
        "Pessoa com Deficiência - PcD"
    );

    let trocar = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--especificacao",
        "Com idoso",
        "--prioridade",
        "2",
        "--confirmar",
    ];
    let banco_com_p1 = || {
        let (banco, inst) = banco_composto();
        criacao_processo::definir_prioridade(
            &banco,
            &inst,
            CENARIO,
            "91",
            Some(("1", "Pessoa com Deficiência - PcD")),
        )
        .unwrap();
        (banco, inst)
    };
    let (s_tr, r_tr, _, _, depois_tr) =
        executar_em_bancada_com_fases(&trocar, true, false, banco_com_p1, snap, |_, _| {});
    assert!(s_tr.status.success(), "{s_tr:?}");
    let j_tr: serde_json::Value = serde_json::from_slice(&s_tr.stdout).unwrap();
    assert_eq!(j_tr["alterado"], true);
    assert_eq!(
        j_tr["anterior"]["prioridade"],
        "1#Pessoa com Deficiência - PcD"
    );
    assert_eq!(
        j_tr["pedido"]["prioridade"],
        "2#Idoso com mais de 80 anos - ESPECIAL"
    );
    assert_eq!(depois_tr.1.prioridade_id.as_deref(), Some("2"));
    let jr_tr: serde_json::Value =
        serde_json::from_slice(&r_tr.expect("releitura").stdout).unwrap();
    assert_eq!(
        jr_tr["propriedades"]["prioridade"],
        "Idoso com mais de 80 anos - ESPECIAL"
    );

    let limpar = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--sem-prioridade",
        "--confirmar",
    ];
    let (s_limp, r_limp, _, _, depois_limp) =
        executar_em_bancada_com_fases(&limpar, true, false, banco_com_p1, snap, |_, _| {});
    assert!(s_limp.status.success(), "{s_limp:?}");
    let j_limp: serde_json::Value = serde_json::from_slice(&s_limp.stdout).unwrap();
    assert_eq!(j_limp["alterado"], true);
    assert!(j_limp["pedido"].get("prioridade").is_none());
    assert!(depois_limp.1.prioridade_id.is_none());
    let jr_limp: serde_json::Value =
        serde_json::from_slice(&r_limp.expect("releitura").stdout).unwrap();
    assert!(jr_limp["propriedades"].get("prioridade").is_none());
}
