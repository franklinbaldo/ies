//! A validação dos argumentos de agendamento acontece antes da sessão.
use std::process::Command;

#[test]
fn agendamento_valida_data_civil_antes_da_sessao() {
    for (data, codigo) in [("29/02/2025", 2), ("29/02/2024", 1), ("2024-02-29", 1)] {
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args([
                "documento",
                "agendar-publicacao",
                "0000101",
                "--data",
                data,
                "--resumo",
                "Resumo sintético",
                "--json",
            ])
            .env_remove("IES_CONFIG_FILE")
            .env("IES_URL_CONTROLE_FILE", "/nao/existe/url")
            .env("IES_COOKIE_FILE", "/nao/existe/cookie")
            .env("IES_ORIGEM_FILE", "/nao/existe/origem")
            .env("IES_INDICE_FILE", "/nao/existe/ies.sqlite3")
            .output()
            .expect("IES deve iniciar");
        assert_eq!(
            saida.status.code(),
            Some(codigo),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert!(saida.stdout.is_empty());
    }
}
