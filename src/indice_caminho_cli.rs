//! Descoberta local do caminho do índice SQLite, sem rede nem sessão Web.
use crate::{configuracao, indice_local};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoDoIndice {
    Configurado,
    Desligado,
}

#[derive(serde::Serialize)]
struct ReciboIndice {
    indice: EstadoDoIndice,
    caminho: Option<String>,
    acesso_remoto: bool,
    banco_aberto: bool,
}

/// Não abre o SQLite nem os arquivos de sessão; apenas resolve os caminhos
/// fornecidos pela configuração, inclusive o opt-out `IES_SEM_INDICE`.
pub(super) fn mostrar(json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sem_indice = std::env::var_os("IES_SEM_INDICE");
    let arquivo = std::env::var_os("IES_INDICE_FILE");
    let caminho = indice_local::caminho_do_indice(
        sem_indice.as_deref(),
        arquivo.as_deref(),
        &arquivos.url_controle,
    );
    if json_mode {
        let estado = if caminho.is_some() {
            EstadoDoIndice::Configurado
        } else {
            EstadoDoIndice::Desligado
        };
        println!(
            "{}",
            serde_json::to_string(&ReciboIndice {
                indice: estado,
                caminho: caminho.as_ref().map(|p| p.to_string_lossy().into_owned()),
                acesso_remoto: false,
                banco_aberto: false,
            })?
        );
    } else if let Some(caminho) = caminho {
        println!("{}", caminho.display());
    } else {
        println!("Índice local desligado (IES_SEM_INDICE).");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    #[test]
    fn recibo_indice_preserva_json_legado() {
        for (estado, texto, caminho) in [
            (
                super::EstadoDoIndice::Configurado,
                "configurado",
                Some("/tmp/ies.sqlite3".to_owned()),
            ),
            (super::EstadoDoIndice::Desligado, "desligado", None),
        ] {
            let novo = serde_json::to_value(super::ReciboIndice {
                indice: estado,
                caminho: caminho.clone(),
                acesso_remoto: false,
                banco_aberto: false,
            })
            .unwrap();
            let legado = serde_json::json!({
                "indice": texto,
                "caminho": caminho,
                "acesso_remoto": false,
                "banco_aberto": false,
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }

    #[test]
    fn clap_aceita_o_comando_de_descoberta_sem_conectar_ao_sei() {
        let cli = crate::Cli::try_parse_from(["ies", "indice", "caminho"]).unwrap();
        assert!(matches!(
            cli.command,
            crate::Domain::Indice(crate::Indice {
                acao: Some(crate::IndiceAcao::Caminho)
            })
        ));
    }

    #[test]
    fn opcao_json_continua_global_no_novo_subcomando() {
        let cli = crate::Cli::try_parse_from(["ies", "indice", "caminho", "--json"]).unwrap();
        assert!(cli.json);
    }
}
