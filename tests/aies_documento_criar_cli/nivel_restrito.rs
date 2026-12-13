//! E2E CLI <-> anti-IES <-> SQLite para documento criar --nivel restrito --hipotese-legal.
use super::*;

#[test]
fn previa_e_confirmacao_restrita_validam_hipotese_e_persistem_nivel() {
    let pasta = Pasta::nova();
    let previa = [
        "--json",
        "documento",
        "criar",
        "--processo",
        NUP,
        "--tipo",
        "Despacho",
        "--descricao",
        "Ensaio restrito",
        "--nivel",
        "restrito",
        "--hipotese-legal",
        "31#Base B",
    ];
    let confirmar = [
        "--json",
        "documento",
        "criar",
        "--processo",
        NUP,
        "--tipo",
        "Despacho",
        "--descricao",
        "Ensaio restrito",
        "--nivel",
        "restrito",
        "--hipotese-legal",
        "31#Base B",
        "--confirmar",
    ];
    let leitura = [
        "--json",
        "documento",
        "1000002",
        "--processo",
        NUP,
        "--com-propriedades",
    ];
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        false,
        |_, _| {},
        |comando, _| [comando(&previa), comando(&confirmar), comando(&leitura)],
    );
    for (saida, etapa) in saidas.iter().zip(["prévia", "confirmar", "releitura"]) {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{etapa}: {} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let j_previa: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(j_previa["confirmado"], false);
    assert_eq!(j_previa["nivel"], "restrito");
    assert_eq!(j_previa["hipotese_legal"], "31");

    let j_conf: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["nivel"], "restrito");
    assert_eq!(j_conf["hipotese_legal"], "31");
    assert_eq!(j_conf["numero_sei"], "1000002");

    let j_lido: Value = serde_json::from_slice(&saidas[2].stdout).unwrap();
    assert_eq!(
        j_lido["documentos"][0]["propriedades"]["nivel_de_acesso"],
        "restrito"
    );

    assert_eq!(estado.documentos.len(), 2);
    let gravado = iesei::documento_nivel::ler(&estado.banco, &estado.instalacao, CENARIO, 'I', 2)
        .unwrap()
        .expect("nível restrito deve persistir em sim_documento_nivel");
    assert_eq!(gravado.nivel, 1);
    assert_eq!(gravado.hipotese_id.as_deref(), Some("31"));
    assert_eq!(gravado.hipotese_nome.as_deref(), Some("Base B"));

    let posts_criadores: Vec<_> = trilha
        .iter()
        .filter(|p| p.starts_with("POST documento_gerar:"))
        .collect();
    assert_eq!(posts_criadores.len(), 1, "{trilha:?}");
    assert!(
        posts_criadores[0].contains("selHipoteseLegal"),
        "{posts_criadores:?}"
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|p| p.starts_with("POST hipotese_legal_select_nome_base_legal:"))
            .count(),
        2,
        "prévia e confirmação consultam o AJAX de hipóteses"
    );
}

#[test]
fn nivel_restrito_com_hipotese_inexistente_recusa_sem_post_criador() {
    let args = [
        "--json",
        "documento",
        "criar",
        "--processo",
        NUP,
        "--tipo",
        "Despacho",
        "--nivel",
        "restrito",
        "--hipotese-legal",
        "999#Inexistente",
        "--confirmar",
    ];
    let (saidas, trilha, quantidade) = executar(&[&args], false);
    assert_eq!(saidas[0].status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&saidas[0].stderr);
    assert!(
        stderr.contains("HipoteseNaoOferecida") || stderr.contains("Hipotese"),
        "stderr inesperado: {stderr}"
    );
    assert_eq!(quantidade, 1, "não deve criar documento");
    assert!(
        trilha
            .iter()
            .all(|p| !p.starts_with("POST documento_gerar:")),
        "recusa não pode disparar POST documento_gerar: {trilha:?}"
    );
}

#[test]
fn criacao_envia_observacao_ao_anti_ies() {
    let pasta = Pasta::nova();
    let previa = [
        "--json",
        "documento",
        "criar",
        "--processo",
        NUP,
        "--tipo",
        "Despacho",
        "--observacao",
        "Obs E2E\nLinha 2",
    ];
    let confirmar = [
        "--json",
        "documento",
        "criar",
        "--processo",
        NUP,
        "--tipo",
        "Despacho",
        "--observacao",
        "Obs E2E\nLinha 2",
        "--nivel",
        "publico",
        "--confirmar",
    ];
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        false,
        |_, _| {},
        |comando, _| [comando(&previa), comando(&confirmar)],
    );
    assert_eq!(saidas[0].status.code(), Some(0));
    assert_eq!(saidas[1].status.code(), Some(0));
    let j_previa: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    assert_eq!(j_previa["observacao"], "Obs E2E\nLinha 2");
    let j_conf: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(j_conf["confirmado"], true);
    assert_eq!(j_conf["observacao"], "Obs E2E\nLinha 2");
    assert_eq!(estado.documentos.len(), 2);
    let post = trilha
        .iter()
        .find(|p| p.starts_with("POST documento_gerar:"))
        .expect("POST documento_gerar");
    assert!(post.contains("txaObservacoes"), "{post}");
}
