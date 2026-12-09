use super::*;

pub(super) fn executar_cli(
    pasta: &Pasta,
    porta: u16,
    cert: &std::path::Path,
    args: &[&str],
) -> Output {
    let origem = pasta.0.join("origem");
    let url = pasta.0.join("url");
    let cookie = pasta.0.join("cookie");
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env(
            "IES_INDICE_FILE",
            pasta.0.join("perfil-indice").join("ies.sqlite3"),
        )
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_SEM_INDICE")
        .output()
        .unwrap()
}
