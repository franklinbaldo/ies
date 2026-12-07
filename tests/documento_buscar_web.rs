//! Superfície de `ies documento buscar TERMO [--pagina N]` (Refs #61): erros
//! de formato saem com 2 (clap) e as combinações recusadas com 1, antes de
//! ler a configuração; sem sessão, a falha é tipada. Nenhum teste abre
//! sessão nem acessa o SEI.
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
fn ajuda_mostra_termo_pagina_e_assunto() {
    let saida = ies(&["documento", "buscar", "--help"], false);
    assert_eq!(saida.status.code(), Some(0));
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(texto.contains("[TERMO]"), "{texto}");
    assert!(texto.contains("--pagina <N>"), "{texto}");
    assert!(texto.contains("--texto <TEXTO>"), "{texto}");
    assert!(texto.contains("--numero-documento <NUMERO>"), "{texto}");
    assert!(texto.contains("--assunto <TEXTO>"), "{texto}");
    assert!(texto.contains("--tipo <TIPO>"), "{texto}");
    assert!(texto.contains("--de <DD/MM/AAAA>"), "{texto}");
    assert!(texto.contains("--ate <DD/MM/AAAA>"), "{texto}");
}

#[test]
fn termo_com_controle_e_erro_de_uso_antes_da_configuracao() {
    let saida = ies(&["--json", "documento", "buscar", "000\t1"], false);
    assert_eq!(saida.status.code(), Some(2));
    assert_eq!(saida.stdout, b"");
}

#[test]
fn termo_vazio_e_erro_de_uso() {
    let saida = ies(&["--json", "documento", "buscar", "  "], false);
    assert_eq!(saida.status.code(), Some(2));
}

#[test]
fn opcoes_de_leitura_do_documento_nao_combinam_com_buscar() {
    let saida = ies(
        &["--json", "documento", "--processo", "1", "buscar", "1"],
        false,
    );
    assert_eq!(saida.status.code(), Some(2), "uso inválido é saída 2");
    assert_eq!(saida.stdout, b"");
    assert!(String::from_utf8_lossy(&saida.stderr).contains("OpcoesDeLeituraComBuscar"));
}

#[test]
fn sem_configuracao_a_falha_e_tipada_e_sem_rede() {
    let saida = ies(&["--json", "documento", "buscar", "0001"], false);
    assert_eq!(saida.status.code(), Some(1));
}

#[test]
fn arquivos_de_sessao_ausentes_sao_falha_tipada() {
    let saida = ies(
        &["--json", "documento", "buscar", "0001", "--pagina", "2"],
        true,
    );
    assert_eq!(saida.status.code(), Some(1));
}

#[test]
fn data_invalida_e_recusada_antes_da_configuracao() {
    let saida = ies(
        &[
            "--json",
            "documento",
            "buscar",
            "0001",
            "--de",
            "31/02/2026",
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(2));
}
#[test]
fn periodo_invertido_e_recusado_antes_da_configuracao() {
    let saida = ies(
        &[
            "--json",
            "documento",
            "buscar",
            "0001",
            "--de",
            "02/01/2026",
            "--ate",
            "01/01/2026",
        ],
        false,
    );
    assert_eq!(saida.status.code(), Some(2), "uso inválido é saída 2");
    assert_eq!(saida.stdout, b"");
    assert!(String::from_utf8_lossy(&saida.stderr).contains("PeriodoInvertido"));
}

#[test]
fn pesquisa_sem_criterio_e_recusada_antes_da_configuracao() {
    for args in [
        vec!["--json", "documento", "buscar"],
        vec!["--json", "documento", "buscar", "--pagina", "2"],
        vec!["--json", "documento", "buscar", "--tipo-data", "geracao"],
    ] {
        let saida = ies(&args, false);
        assert_eq!(saida.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&saida.stderr).contains("BuscaDeDocumentoSemCriterio"));
    }
}

#[test]
fn numero_proprio_valido_chega_a_configuracao_sem_protocolo() {
    for numero in ["007", "12/2026"] {
        let saida = ies(
            &[
                "--json",
                "documento",
                "buscar",
                "--numero-documento",
                numero,
            ],
            true,
        );
        assert_eq!(saida.status.code(), Some(1));
    }
    for numero in ["  ", "7\n", "7\t"] {
        let saida = ies(
            &[
                "--json",
                "documento",
                "buscar",
                "--numero-documento",
                numero,
            ],
            false,
        );
        assert_eq!(saida.status.code(), Some(2));
        assert_eq!(saida.stdout, b"");
    }
}

#[test]
fn texto_livre_valido_chega_a_configuracao_sem_protocolo() {
    let saida = ies(
        &["--json", "documento", "buscar", "--texto", "contrato"],
        true,
    );
    assert_eq!(saida.status.code(), Some(1));
}
