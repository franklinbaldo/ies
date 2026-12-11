//! Diagnóstico local por padrão, com consulta Web somente por opt-in explícito.
use crate::{configuracao, transporte};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoSessaoLocal {
    FormatoEOrigemVerificados,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoArquivosPrivados {
    MetadadosVerificados,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoConfiguracao {
    CaminhosInformados,
    CaminhosPendentes,
}

impl EstadoConfiguracao {
    const fn codigo(self) -> &'static str {
        match self {
            Self::CaminhosInformados => "caminhos_informados",
            Self::CaminhosPendentes => "caminhos_pendentes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum EstadoConexao {
    NaoVerificada,
}

#[derive(serde::Serialize)]
struct ReciboSessaoLocal {
    sessao_local: EstadoSessaoLocal,
    conexao: EstadoConexao,
    acesso_remoto: bool,
    autenticacao_remota: bool,
}

#[derive(serde::Serialize)]
struct ReciboVerificacao {
    configuracao: EstadoConfiguracao,
    arquivos_privados: EstadoArquivosPrivados,
    conexao: EstadoConexao,
    acesso_remoto: bool,
}

#[derive(serde::Serialize)]
struct ReciboResumoStatus {
    configuracao: EstadoConfiguracao,
    conexao: EstadoConexao,
    acesso_remoto: bool,
    proximo_passo: &'static str,
}

/// Abre só arquivos privados locais; nunca testa autorização no servidor.
fn mostrar_sessao_local(json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    transporte::verificar_sessao_local_de_arquivos(
        &arquivos.url_controle,
        &arquivos.cookie,
        &arquivos.origem,
    )?;
    if json_mode {
        println!(
            "{}",
            serde_json::to_string(&ReciboSessaoLocal {
                sessao_local: EstadoSessaoLocal::FormatoEOrigemVerificados,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
                autenticacao_remota: false,
            })?
        );
    } else {
        println!("IES: formato e origem da sessão local conferidos; conexão SEI não verificada.");
    }
    Ok(())
}

fn mostrar_verificacao(json_mode: bool) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    configuracao::verificar_arquivos_privados(&arquivos)?;
    if json_mode {
        println!(
            "{}",
            serde_json::to_string(&ReciboVerificacao {
                configuracao: EstadoConfiguracao::CaminhosInformados,
                arquivos_privados: EstadoArquivosPrivados::MetadadosVerificados,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
            })?
        );
    } else {
        println!("IES: metadados dos arquivos privados verificados; conexão SEI não verificada.");
    }
    Ok(())
}

pub(crate) fn mostrar_status(
    json_mode: bool,
    args: &crate::StatusArgs,
    unidade_esperada: Option<&str>,
) -> anyhow::Result<()> {
    match args.modo() {
        crate::cli_entrada::ModoStatus::VerificarControleWeb => {
            return crate::status_web::mostrar(json_mode, unidade_esperada);
        }
        crate::cli_entrada::ModoStatus::VerificarSessaoLocal => {
            return mostrar_sessao_local(json_mode);
        }
        crate::cli_entrada::ModoStatus::VerificarArquivos => {
            return mostrar_verificacao(json_mode);
        }
        crate::cli_entrada::ModoStatus::ResumoLocal => {}
    }
    // Diagnóstico local somente: não abre arquivos privados nem faz rede.
    let configurada = match configuracao::arquivos_de_acesso() {
        Ok(_) => true,
        Err(
            configuracao::ErroConfiguracao::UrlDoControleSemCaminho
            | configuracao::ErroConfiguracao::CookieSemCaminhoConfigurado
            | configuracao::ErroConfiguracao::OrigemAutorizadaNaoConfigurada,
        ) => false,
        Err(erro) => return Err(erro.into()),
    };
    let estado = if configurada {
        EstadoConfiguracao::CaminhosInformados
    } else {
        EstadoConfiguracao::CaminhosPendentes
    };
    if json_mode {
        println!(
            "{}",
            serde_json::to_string(&ReciboResumoStatus {
                configuracao: estado,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
                proximo_passo: if configurada {
                    "validar os arquivos privados e consultar a instalacao autorizada"
                } else {
                    "configurar os caminhos de acesso com ies setup"
                },
            })?
        );
    } else {
        println!(
            "IES: {}; conexão SEI não verificada (nenhuma requisição enviada).",
            estado.codigo()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn recibos_de_status_preservam_json_legado() {
        assert_eq!(
            serde_json::to_value(ReciboSessaoLocal {
                sessao_local: EstadoSessaoLocal::FormatoEOrigemVerificados,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
                autenticacao_remota: false,
            })
            .unwrap(),
            json!({
                "sessao_local": "formato_e_origem_verificados",
                "conexao": "nao_verificada",
                "acesso_remoto": false,
                "autenticacao_remota": false,
            })
        );
        assert_eq!(
            serde_json::to_value(ReciboVerificacao {
                configuracao: EstadoConfiguracao::CaminhosInformados,
                arquivos_privados: EstadoArquivosPrivados::MetadadosVerificados,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
            })
            .unwrap(),
            json!({
                "configuracao": "caminhos_informados",
                "arquivos_privados": "metadados_verificados",
                "conexao": "nao_verificada",
                "acesso_remoto": false,
            })
        );
        for (estado, texto) in [
            (
                EstadoConfiguracao::CaminhosInformados,
                "caminhos_informados",
            ),
            (EstadoConfiguracao::CaminhosPendentes, "caminhos_pendentes"),
        ] {
            let novo = serde_json::to_value(ReciboResumoStatus {
                configuracao: estado,
                conexao: EstadoConexao::NaoVerificada,
                acesso_remoto: false,
                proximo_passo: "passo",
            })
            .unwrap();
            let legado = json!({
                "configuracao": texto,
                "conexao": "nao_verificada",
                "acesso_remoto": false,
                "proximo_passo": "passo",
            });
            assert_eq!(novo, legado);
            assert_eq!(
                serde_json::to_string(&novo).unwrap(),
                serde_json::to_string(&legado).unwrap()
            );
        }
    }
}
