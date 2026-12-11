//! Contratos de despacho exaustivo, conflitos Clap, diagnóstico fail-closed e esquema.
use std::fs;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static SEQUENCIA: AtomicUsize = AtomicUsize::new(0);

fn ies(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_URL_CONTROLE_FILE")
        .env_remove("IES_COOKIE_FILE")
        .env_remove("IES_ORIGEM_FILE")
        .output()
        .expect("ies deve executar")
}

#[test]
fn processo_rejeita_opcao_de_leitura_combinada_com_subcomando() {
    let saida = ies(&[
        "processo",
        "--sem-documentos",
        "concluir",
        "12345.000001/2026-01",
    ]);
    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
}

#[test]
fn documento_rejeita_opcao_de_leitura_combinada_com_subcomando() {
    let saida = ies(&["documento", "--sem-cache", "cancelar", "0000001"]);
    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
}

#[test]
fn documento_rejeita_processo_no_pai_quando_subcomando_nao_o_consome() {
    let saida = ies(&[
        "documento",
        "--processo",
        "12345.000001/2026-01",
        "incluir-externo",
        "--processo",
        "12345.000001/2026-01",
        "--tipo",
        "Oficio",
        "--arquivo",
        "/tmp/x.pdf",
    ]);
    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
}

#[test]
fn incluir_externo_rejeita_consultar_sei_com_confirmar() {
    let saida = ies(&[
        "documento",
        "incluir-externo",
        "--processo",
        "12345.000001/2026-01",
        "--tipo",
        "Oficio",
        "--arquivo",
        "/tmp/x.pdf",
        "--consultar-sei",
        "--confirmar",
    ]);
    assert_eq!(saida.status.code(), Some(2));
    assert!(saida.stdout.is_empty());
}

#[test]
fn status_falha_fechado_com_config_explicita_ausente_ou_corrompida() {
    let id = SEQUENCIA.fetch_add(1, Ordering::Relaxed);
    let base =
        std::env::temp_dir().join(format!("ies-status-contrato-{}-{id}", std::process::id()));
    fs::create_dir_all(&base).unwrap();
    let corrompido = base.join("corrompido.json");
    fs::write(&corrompido, b"{nao-eh-json").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&corrompido, fs::Permissions::from_mode(0o600)).unwrap();
    }

    for caminho in [base.join("ausente.json"), corrompido] {
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(["status", "--json"])
            .env("IES_CONFIG_FILE", &caminho)
            .env_remove("IES_URL_CONTROLE_FILE")
            .env_remove("IES_COOKIE_FILE")
            .env_remove("IES_ORIGEM_FILE")
            .output()
            .unwrap();
        assert_eq!(saida.status.code(), Some(1), "caminho: {caminho:?}");
        assert!(saida.stdout.is_empty());
    }

    let sem_env = ies(&["status", "--json"]);
    assert_eq!(sem_env.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&sem_env.stdout).unwrap();
    assert_eq!(json["configuracao"], "caminhos_pendentes");

    let _ = fs::remove_dir_all(base);
}

#[test]
fn esquema_json_publica_operacoes_efeito_confirmacao_e_opcoes() {
    let saida = ies(&["esquema", "--json"]);
    assert_eq!(saida.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    let operacoes = json["operacoes"].as_array().unwrap();
    assert!(!operacoes.is_empty());
    let achar = |comando: &str| {
        operacoes
            .iter()
            .find(|op| op["comando"] == comando)
            .unwrap_or_else(|| panic!("operacao ausente: {comando}"))
    };
    let concluir = achar("ies processo concluir");
    assert_eq!(concluir["efeito"], "escrita");
    assert_eq!(concluir["confirmacao"], "flag_confirmar");
    assert!(
        concluir["opcoes"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("--confirmar"))
    );
    assert!(concluir.get("conflitos").is_none());

    let processo = achar("ies processo");
    assert_eq!(processo["efeito"], "leitura");
    assert_eq!(
        processo["conflitos"],
        serde_json::json!([
            ["--andamentos-completos", "--sem-andamentos"],
            ["--ids-propriedades", "--sem-propriedades"]
        ])
    );

    let incluir_externo = achar("ies documento incluir-externo");
    assert_eq!(incluir_externo["efeito"], "escrita");
    assert_eq!(incluir_externo["confirmacao"], "flag_confirmar");
    assert_eq!(
        incluir_externo["conflitos"],
        serde_json::json!([["--confirmar", "--consultar-sei"]])
    );

    let esquema = achar("ies esquema");
    assert_eq!(esquema["efeito"], "leitura");
    assert!(esquema.get("confirmacao").is_none());
    assert!(esquema.get("conflitos").is_none());
}
