//! Superfície de `ies processo buscar TERMO [--pagina N]` (Refs #58): erros
//! de uso saem com 2 antes de ler a configuração e, sem sessão, a falha é
//! tipada. Nenhum teste abre sessão nem acessa o SEI.
use std::process::{Command, Output};

fn ies(args: &[&str], com_arquivos: bool) -> Output {
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando.args(args).env_remove("IES_CONFIG_FILE");
    if com_arquivos {
        comando
            .env("IES_URL_CONTROLE_FILE", "/nao/existe/url")
            .env("IES_COOKIE_FILE", "/nao/existe/cookie")
            .env("IES_ORIGEM_FILE", "/nao/existe/origem");
    } else {
        comando
            .env_remove("IES_URL_CONTROLE_FILE")
            .env_remove("IES_COOKIE_FILE")
            .env_remove("IES_ORIGEM_FILE");
    }
    comando.output().expect("IES deve iniciar")
}

#[test]
fn ajuda_mostra_termo_e_pagina() {
    let saida = ies(&["processo", "buscar", "--help"], false);
    assert_eq!(saida.status.code(), Some(0));
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(texto.contains("[TERMO]"), "{texto}");
    assert!(texto.contains("--pagina <N>"), "{texto}");
    assert!(texto.contains("--assunto <TEXTO>"), "{texto}");
    assert!(texto.contains("--tipo <TIPO>"), "{texto}");
    assert!(texto.contains("--de <DD/MM/AAAA>"), "{texto}");
    assert!(texto.contains("--ate <DD/MM/AAAA>"), "{texto}");
}

#[test]
fn termo_com_controle_e_erro_de_uso_antes_da_configuracao() {
    let saida = ies(&["--json", "processo", "buscar", "000\n01"], false);
    assert_eq!(saida.status.code(), Some(2));
    assert_eq!(saida.stdout, b"");
}

#[test]
fn opcoes_de_leitura_do_processo_nao_combinam_com_buscar() {
    for flag in ["--sem-documentos", "--ids-propriedades"] {
        let saida = ies(&["--json", "processo", flag, "buscar", "1"], false);
        assert_eq!(saida.status.code(), Some(2), "{flag}");
        assert_eq!(saida.stdout, b"");
    }
}

#[test]
fn sem_configuracao_a_falha_e_tipada_e_sem_rede() {
    let saida = ies(&["--json", "processo", "buscar", "00001"], false);
    assert_eq!(saida.status.code(), Some(1));
}

#[test]
fn arquivos_de_sessao_ausentes_sao_falha_tipada() {
    let saida = ies(
        &["--json", "processo", "buscar", "00001", "--pagina", "2"],
        true,
    );
    assert_eq!(saida.status.code(), Some(1));
}

#[test]
fn pagina_zero_e_erro_de_uso() {
    let saida = ies(&["processo", "buscar", "1", "--pagina", "0"], true);
    assert_eq!(saida.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&saida.stdout), "");
}

#[test]
fn data_invalida_e_recusada_antes_da_configuracao() {
    let saida = ies(
        &["--json", "processo", "buscar", "0001", "--de", "31/02/2026"],
        false,
    );
    assert_eq!(saida.status.code(), Some(2));
}
#[test]
fn periodo_invertido_e_recusado_antes_da_configuracao() {
    let saida = ies(
        &[
            "--json",
            "processo",
            "buscar",
            "0001",
            "--de",
            "02/01/2026",
            "--ate",
            "01/01/2026",
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(2));
}

#[test]
fn busca_sem_protocolo_exige_criterio_efetivo_antes_da_sessao() {
    for args in [
        vec!["processo", "buscar"],
        vec!["processo", "buscar", "--pagina", "2"],
        vec!["processo", "buscar", "--tipo-data", "inclusao"],
        vec!["processo", "buscar", "--tipo", " "],
        vec![
            "processo",
            "buscar",
            "--de",
            "02/01/2026",
            "--ate",
            "01/01/2026",
        ],
    ] {
        let saida = ies(&args, true);
        assert_eq!(saida.status.code(), Some(2), "{args:?}");
        assert_eq!(saida.stdout, b"");
    }
}

#[test]
fn busca_por_tipo_ou_periodo_sem_protocolo_chega_a_configuracao() {
    for args in [
        ["processo", "buscar", "--tipo", "Administrativo"],
        ["processo", "buscar", "--de", "01/01/2026"],
        ["processo", "buscar", "--ate", "31/01/2026"],
        ["processo", "buscar", "--assunto", "023.1"],
        ["processo", "buscar", "--unidade-geradora", "TESTE"],
    ] {
        let saida = ies(&args, true);
        assert_eq!(saida.status.code(), Some(1), "{args:?}");
    }
}
