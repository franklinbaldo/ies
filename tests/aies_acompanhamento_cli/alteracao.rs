use super::*;

const ALTERAR_SOMENTE_OBS: Comando = Comando {
    args: &[
        "processo",
        "acompanhar",
        NUP,
        "--alterar",
        "--observacao",
        "Nova observacao",
    ],
    post: "POST acompanhamento_alterar",
};

const ALTERAR_ID_831_PARA_H: Comando = Comando {
    args: &[
        "processo",
        "acompanhar",
        NUP,
        "--alterar",
        "--id",
        "831",
        "--grupo",
        "H",
        "--observacao",
        "Alterado para H",
    ],
    post: "POST acompanhamento_alterar",
};

const ALTERAR_NO_OP_SOMENTE_G: Comando = Comando {
    args: &[
        "processo",
        "acompanhar",
        NUP,
        "--alterar",
        "--grupo",
        "G",
        "--observacao",
        "Alvo único",
    ],
    post: "POST acompanhamento_alterar",
};

fn posts(eventos: &[String]) -> usize {
    eventos
        .iter()
        .filter(|evento| *evento == "POST acompanhamento_alterar")
        .count()
}

#[test]
fn previa_de_alteracao_nao_envia_post_nem_altera_estado() {
    let (saida, eventos, estado, _) = executar_comando(
        ALTERAR_SOMENTE_OBS,
        EstadoInicial::SomenteG,
        false,
        RespostaDeReleitura::Normal,
        false,
    );

    assert!(
        saida.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(posts(&eventos), 0);
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(
        stdout.contains("\"operacao\":\"alterar\""),
        "stdout: {stdout}"
    );
    assert!(
        stdout.contains("\"id_acompanhamento\":\"831\""),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("\"confirmado\":false"), "stdout: {stdout}");
    assert!(stdout.contains("\"alterado\":false"), "stdout: {stdout}");
    assert_eq!(
        estado.unwrap().itens,
        vec![Acompanhamento {
            id: "831".into(),
            grupo: "G".into(),
            observacao: "Alvo único".into(),
        }]
    );
}

#[test]
fn confirmar_altera_observacao_com_um_post_e_releitura() {
    let (saida, eventos, estado, _) = executar_comando(
        ALTERAR_SOMENTE_OBS,
        EstadoInicial::SomenteG,
        true,
        RespostaDeReleitura::Normal,
        false,
    );

    assert!(
        saida.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(posts(&eventos), 1);
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(
        stdout.contains("\"operacao\":\"alterar\""),
        "stdout: {stdout}"
    );
    assert!(stdout.contains("\"confirmado\":true"), "stdout: {stdout}");
    assert!(stdout.contains("\"alterado\":true"), "stdout: {stdout}");
    assert!(
        stdout.contains("\"observacao\":\"Nova observacao\""),
        "stdout: {stdout}"
    );
    assert_eq!(
        estado.unwrap().itens,
        vec![Acompanhamento {
            id: "831".into(),
            grupo: "G".into(),
            observacao: "Nova observacao".into(),
        }]
    );
}

#[test]
fn alterar_sem_id_em_multiplos_acompanhamentos_recusa_ambiguo_e_com_id_preserva_demais() {
    let (recusa, eventos_recusa, estado_recusa, _) = executar_comando(
        ALTERAR_SOMENTE_OBS,
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(!recusa.status.success());
    assert_eq!(posts(&eventos_recusa), 0);
    falha(&recusa, "EscolhaDeAcompanhamentoAmbigua");
    assert_eq!(estado_recusa.unwrap().itens.len(), 2);

    let (saida, eventos, estado, _) = executar_comando(
        ALTERAR_ID_831_PARA_H,
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(posts(&eventos), 1);
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(stdout.contains("\"grupo\":\"H\""), "stdout: {stdout}");
    assert!(stdout.contains("\"alterado\":true"), "stdout: {stdout}");
    assert_eq!(
        estado.unwrap().itens,
        vec![
            Acompanhamento {
                id: "831".into(),
                grupo: "H".into(),
                observacao: "Alterado para H".into(),
            },
            Acompanhamento {
                id: "832".into(),
                grupo: "H".into(),
                observacao: "Preservar".into(),
            },
        ]
    );
}

#[test]
fn alterar_para_estado_identico_e_noop_sem_post() {
    let (saida, eventos, estado, _) = executar_comando(
        ALTERAR_NO_OP_SOMENTE_G,
        EstadoInicial::SomenteG,
        true,
        RespostaDeReleitura::Normal,
        false,
    );

    assert!(
        saida.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(posts(&eventos), 0);
    let stdout = String::from_utf8_lossy(&saida.stdout);
    assert!(stdout.contains("\"ja_estava\":true"), "stdout: {stdout}");
    assert!(stdout.contains("\"alterado\":false"), "stdout: {stdout}");
    assert_eq!(
        estado.unwrap().itens,
        vec![Acompanhamento {
            id: "831".into(),
            grupo: "G".into(),
            observacao: "Alvo único".into(),
        }]
    );
}

#[test]
fn releitura_503_apos_alterar_preserva_causa_sem_reenvio() {
    let (saida, eventos, estado, _) = executar_comando(
        ALTERAR_SOMENTE_OBS,
        EstadoInicial::SomenteG,
        true,
        RespostaDeReleitura::Http503,
        false,
    );

    assert!(!saida.status.success());
    assert_eq!(posts(&eventos), 1);
    falha(&saida, "ReleituraFalhou");
    assert_eq!(
        estado.unwrap().itens,
        vec![Acompanhamento {
            id: "831".into(),
            grupo: "G".into(),
            observacao: "Nova observacao".into(),
        }]
    );
}
