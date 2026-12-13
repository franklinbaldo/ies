//! E2E CLI <-> anti-IES <-> SQLite para processo criar --observacao e --assunto.
use super::*;

#[test]
fn previa_e_confirmacao_com_observacao_e_assunto_persistem_e_verificam() {
    let previa = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Processo com metadados",
        "--assunto",
        "000.02",
        "--observacao",
        "Linha 1\r\nLinha 2",
    ];
    let (s_prev, p_prev, cont_prev, _) = executar(&previa);
    assert_eq!(
        s_prev.status.code(),
        Some(0),
        "{} pedidos={p_prev:?}",
        String::from_utf8_lossy(&s_prev.stderr)
    );
    let j_prev: serde_json::Value = serde_json::from_slice(&s_prev.stdout).unwrap();
    assert_eq!(j_prev["confirmado"], false);
    assert_eq!(j_prev["observacao"], "Linha 1\nLinha 2");
    assert_eq!(
        j_prev["assuntos"],
        serde_json::json!(["000.01 - Assunto de Ensaio", "000.02 - Sugestão posterior"])
    );
    assert_eq!(cont_prev, (0, 0));

    let confirmar = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Processo com metadados",
        "--assunto",
        "000.02",
        "--observacao",
        "Linha 1\r\nLinha 2",
        "--confirmar",
    ];
    let (s_conf, leitura, p_conf, cont_conf, _) =
        executar_com_releitura(&confirmar, true, false, false);
    assert_eq!(
        s_conf.status.code(),
        Some(0),
        "{} pedidos={p_conf:?}",
        String::from_utf8_lossy(&s_conf.stderr)
    );
    let j_conf: serde_json::Value = serde_json::from_slice(&s_conf.stdout).unwrap();
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["observacao"], "Linha 1\nLinha 2");
    assert_eq!(
        j_conf["assuntos"],
        serde_json::json!(["000.01 - Assunto de Ensaio", "000.02 - Sugestão posterior"])
    );
    assert_eq!(cont_conf, (0, 1));
    assert_eq!(
        p_conf
            .iter()
            .filter(|p| p.starts_with("POST procedimento_gerar "))
            .count(),
        1
    );

    let s_lido = leitura.expect("releitura deve executar");
    assert_eq!(
        s_lido.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&s_lido.stderr)
    );
    let j_lido: serde_json::Value = serde_json::from_slice(&s_lido.stdout).unwrap();
    assert_eq!(j_lido["propriedades"]["observacoes"], "Linha 1\nLinha 2");
    assert_eq!(
        j_lido["propriedades"]["assuntos"],
        serde_json::json!([
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"},
            {"codigo": "000.02", "descricao": "Sugestão posterior"}
        ])
    );
}

#[test]
fn assunto_inexistente_recusa_antes_do_post_criador() {
    let (saida, pedidos, contagens, _) = executar(&[
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Assunto invalido",
        "--assunto",
        "999.99",
        "--confirmar",
    ]);
    assert_eq!(saida.status.code(), Some(1), "pedidos={pedidos:?}");
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("CodigoNaoOferecido"),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(
        !pedidos
            .iter()
            .any(|p| p.starts_with("POST procedimento_gerar ")),
        "nenhum POST criador deve ocorrer: {pedidos:?}"
    );
    assert_eq!(contagens, (0, 0));
}

#[test]
fn previa_e_confirmacao_com_prioridade_persistem_e_verificam() {
    let previa = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Processo prioritario",
        "--prioridade",
        "pessoa com deficiência - pcd",
    ];
    let (s_prev, p_prev, cont_prev, _) = executar(&previa);
    assert_eq!(
        s_prev.status.code(),
        Some(0),
        "{} pedidos={p_prev:?}",
        String::from_utf8_lossy(&s_prev.stderr)
    );
    let j_prev: serde_json::Value = serde_json::from_slice(&s_prev.stdout).unwrap();
    assert_eq!(j_prev["confirmado"], false);
    assert_eq!(j_prev["prioridade"], "Pessoa com Deficiência - PcD");
    assert_eq!(cont_prev, (0, 0));

    let confirmar = [
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Processo prioritario",
        "--prioridade",
        "1",
        "--confirmar",
    ];
    let (s_conf, leitura, p_conf, cont_conf, _) =
        executar_com_releitura(&confirmar, true, false, false);
    assert_eq!(
        s_conf.status.code(),
        Some(0),
        "{} pedidos={p_conf:?}",
        String::from_utf8_lossy(&s_conf.stderr)
    );
    let j_conf: serde_json::Value = serde_json::from_slice(&s_conf.stdout).unwrap();
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["prioridade"], "Pessoa com Deficiência - PcD");
    assert_eq!(cont_conf, (0, 1));

    let s_lido = leitura.expect("releitura deve executar");
    assert_eq!(s_lido.status.code(), Some(0));
    let j_lido: serde_json::Value = serde_json::from_slice(&s_lido.stdout).unwrap();
    assert_eq!(
        j_lido["propriedades"]["prioridade"],
        "Pessoa com Deficiência - PcD"
    );
}

#[test]
fn prioridade_inexistente_recusa_antes_do_post_criador() {
    let (saida, pedidos, contagens, _) = executar(&[
        "--json",
        "processo",
        "criar",
        "--tipo",
        TIPO,
        "--especificacao",
        "Prioridade invalida",
        "--prioridade",
        "Prioridade Inexistente",
        "--confirmar",
    ]);
    assert_eq!(saida.status.code(), Some(1), "pedidos={pedidos:?}");
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("PrioridadeNaoOferecida"),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(
        !pedidos
            .iter()
            .any(|p| p.starts_with("POST procedimento_gerar ")),
        "nenhum POST criador deve ocorrer: {pedidos:?}"
    );
    assert_eq!(contagens, (0, 0));
}
