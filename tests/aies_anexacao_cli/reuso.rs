use super::{Modo, Output, PRINCIPAL, Pasta, comando_anexacao, executar_com_indice};
use std::ops::Range;
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;

pub(super) fn cli(
    pasta: &Pasta,
    arquivos: [&std::path::Path; 4],
    proxy: u16,
    args: &[&str],
) -> Output {
    let [controle, cookie, origem, certificado] = arquivos;
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(
            args.iter()
                .filter(|arg| !["__indice", "__sem_indice"].contains(arg)),
        )
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", certificado)
        .env("https_proxy", format!("http://127.0.0.1:{proxy}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_INDICE_FILE")
        .env_remove("IES_SEM_INDICE");
    if args.contains(&"__indice") {
        comando.env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"));
    } else if args.contains(&"__sem_indice") {
        comando.env("IES_SEM_INDICE", "1");
    }
    comando.output().unwrap()
}

pub(super) fn anexar(
    pasta: &Pasta,
    arquivos: [&Path; 4],
    porta: u16,
    modo: Modo,
    reusar: Option<bool>,
    unidade_explicita: bool,
    eventos: &Mutex<Vec<String>>,
) -> (Output, Range<usize>) {
    if reusar == Some(true) {
        let abertura = cli(
            pasta,
            arquivos,
            porta,
            &[
                "--json",
                "processo",
                PRINCIPAL,
                "--sem-andamentos",
                "--sem-documentos",
                "--sem-propriedades",
                "--sem-marcadores",
                "__indice",
            ],
        );
        assert!(
            abertura.status.success(),
            "{}",
            String::from_utf8_lossy(&abertura.stderr)
        );
    }
    let mut argumentos = comando_anexacao(modo).to_vec();
    if unidade_explicita {
        argumentos.splice(1..1, ["--unidade", "TESTE"]);
    }
    if let Some(reusar) = reusar {
        argumentos.push(if reusar { "__indice" } else { "__sem_indice" });
    }
    let inicio = eventos.lock().unwrap().len();
    let saida = cli(pasta, arquivos, porta, &argumentos);
    let fim = eventos.lock().unwrap().len();
    (saida, inicio..fim)
}

pub(super) fn conferir(
    modo: Modo,
    reusar: bool,
    unidade_explicita: bool,
    saida: &Output,
    pedidos: &[String],
) {
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    let confirmar = modo == Modo::Aceite;
    let esperado = match (confirmar, reusar, unidade_explicita) {
        (false, false, false) => 6,
        (false, true, false) => 5,
        (true, false, false) => 9,
        (true, true, false) => 8,
        (false, false, true) => 6,
        (false, true, true) => 5,
        (true, false, true) => 9,
        (true, true, true) => 8,
    };
    assert_eq!(pedidos.len(), esperado, "{pedidos:?}");
    assert_eq!(valor["requisicoes"], pedidos.len(), "{pedidos:?}");
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| *p == "GET procedimento_anexar")
            .count(),
        1 + usize::from(confirmar)
    );
    assert_eq!(
        pedidos.iter().any(|p| p == "GET procedimento_controlar"),
        !reusar,
        "{pedidos:?}"
    );
    if confirmar {
        let post = pedidos
            .iter()
            .position(|p| p == "POST procedimento_anexar")
            .unwrap();
        assert_eq!(pedidos[post + 1], "GET procedimento_anexar");
        let releitura = &pedidos[post + 2..];
        assert_eq!(releitura.last().unwrap(), "GET procedimento_visualizar");
        if unidade_explicita {
            assert_eq!(releitura, ["GET procedimento_visualizar"]);
            assert!(
                pedidos[..post]
                    .iter()
                    .any(|p| p == "GET procedimento_trabalhar"),
                "unidade é conferida na abertura anterior ao POST: {pedidos:?}"
            );
            assert_eq!(
                pedidos
                    .iter()
                    .filter(|p| *p == "GET procedimento_controlar")
                    .count(),
                usize::from(!reusar),
                "a releitura pelo trabalho não repete o Controle: {pedidos:?}"
            );
        } else {
            assert_eq!(releitura, ["GET procedimento_visualizar"]);
        }
        assert_eq!(pedidos.last().unwrap(), "GET procedimento_visualizar");
    }
}

#[test]
fn cli_mede_anexacao_com_e_sem_o_indice_da_sessao() {
    for reusar in [false, true] {
        executar_com_indice(Modo::Previa, Some(reusar));
        executar_com_indice(Modo::Aceite, Some(reusar));
    }
}

#[test]
fn cli_mede_anexacao_com_unidade_e_reusa_trabalho_na_releitura() {
    for reusar in [false, true] {
        super::executar_com_indice_e_unidade(Modo::Aceite, Some(reusar));
    }
}
