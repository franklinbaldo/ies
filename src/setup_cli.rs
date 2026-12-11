//! Grava os caminhos privados de acesso, sem verificar a conexão.
use crate::{SetupArgs, configuracao};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoConfiguracaoGravada {
    Gravada,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoConexao {
    NaoVerificada,
}

#[derive(serde::Serialize)]
struct ReciboSetup {
    configuracao: EstadoConfiguracaoGravada,
    conexao: EstadoConexao,
}

pub(crate) fn executar_setup(setup: &SetupArgs, json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::ArquivosDeAcesso {
        url_controle: setup.url_controle.clone(),
        cookie: setup.cookie.clone(),
        origem: setup.origem.clone(),
    };
    configuracao::salvar_arquivos_de_acesso(&setup.destino, &arquivos)?;
    if json_mode {
        println!(
            "{}",
            serde_json::to_string(&ReciboSetup {
                configuracao: EstadoConfiguracaoGravada::Gravada,
                conexao: EstadoConexao::NaoVerificada,
            })?
        );
    } else {
        println!("IES: caminhos privados configurados; conexão ainda não verificada.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibo_setup_preserva_json_legado() {
        let novo = serde_json::to_value(ReciboSetup {
            configuracao: EstadoConfiguracaoGravada::Gravada,
            conexao: EstadoConexao::NaoVerificada,
        })
        .unwrap();
        let legado = serde_json::json!({"configuracao": "gravada", "conexao": "nao_verificada"});
        assert_eq!(novo, legado);
        assert_eq!(
            serde_json::to_string(&novo).unwrap(),
            serde_json::to_string(&legado).unwrap()
        );
    }
}
