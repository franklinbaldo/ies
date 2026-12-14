//! Catálogos publicados nas telas de cadastro do SEI.
use crate::Cli;
use crate::colheita_do_controle::Colheita;
use crate::documento_criar::listar_tipos_documento;
use crate::processo::NumeroProcesso;
use crate::processo_concluir_cli::{com_sessao, com_sessao_referencias};
use crate::processo_criar_fluxo::listar_tipos;
use crate::visao_do_controle::EnvioHttps;
use serde_json::json;

#[derive(Debug, clap::Args)]
pub(crate) struct Cadastro {
    #[command(subcommand)]
    acao: AcaoDoCadastro,
}

mod externo;
mod hipoteses;

#[derive(Debug, clap::Subcommand)]
#[expect(
    clippy::enum_variant_names,
    reason = "Subcomandos públicos da CLI começam com listar-"
)]
enum AcaoDoCadastro {
    /// Lista todos os tipos oferecidos em Iniciar Processo para a unidade ativa.
    ListarTiposProcesso,
    /// Lista as prioridades legais configuradas em `selTipoPrioridade` na unidade ativa.
    ListarPrioridades,
    /// Lista os tipos de documento interno oferecidos para um processo.
    ListarTiposDocumento {
        /// NUP do processo aberto na unidade ativa.
        #[arg(long, value_parser = NumeroProcesso::novo)]
        processo: NumeroProcesso,
    },
    /// Lista os tipos de documento externo, extensões permitidas e conferências para um processo.
    ListarTiposDocumentoExterno {
        /// NUP do processo aberto na unidade ativa.
        #[arg(long, value_parser = NumeroProcesso::novo)]
        processo: NumeroProcesso,
    },
    /// Lista as hipóteses legais ativas para nível restrito (`ID#NOME`).
    ListarHipotesesLegais {
        /// NUP opcional para consultar no formulário de documento do processo.
        #[arg(long, value_parser = NumeroProcesso::novo)]
        processo: Option<NumeroProcesso>,
    },
}

mod prioridades;

pub(crate) fn executar(cli: &Cli, args: &Cadastro) -> anyhow::Result<()> {
    match &args.acao {
        AcaoDoCadastro::ListarPrioridades => {
            com_sessao_referencias(cli, |sessao, indice, referencias| {
                let colheita = Colheita::das_referencias(indice, referencias);
                let lista = prioridades::listar(
                    sessao,
                    cli.unidade.as_deref(),
                    &colheita,
                    &mut EnvioHttps,
                )?;
                if cli.json {
                    let mut resposta = serde_json::to_value(&lista)?;
                    crate::indice_local::anexar_avisos(&mut resposta, indice);
                    println!("{resposta}");
                } else {
                    for item in lista.prioridades {
                        println!("{} | {}", item.id, item.nome);
                    }
                }
                Ok(())
            })
        }
        AcaoDoCadastro::ListarTiposProcesso => {
            com_sessao_referencias(cli, |sessao, indice, referencias| {
                let colheita = Colheita::das_referencias(indice, referencias);
                let (unidade, tipos, requisicoes) =
                    listar_tipos(sessao, cli.unidade.as_deref(), &colheita, &mut EnvioHttps)?;
                if cli.json {
                    let mut resposta = json!({
                        "unidade": unidade, "tipos": tipos, "total": tipos.len(), "requisicoes": requisicoes,
                    });
                    crate::indice_local::anexar_avisos(&mut resposta, indice);
                    println!("{resposta}");
                } else {
                    for tipo in tipos {
                        println!("{} | {}", tipo.id, tipo.nome);
                    }
                }
                Ok(())
            })
        }
        AcaoDoCadastro::ListarTiposDocumento { processo } => com_sessao(cli, |sessao, indice| {
            let lista = listar_tipos_documento(
                sessao,
                processo,
                cli.unidade.as_deref(),
                indice,
                &mut EnvioHttps,
            )?;
            if cli.json {
                let mut resposta = json!({
                    "processo": lista.processo,
                    "unidade": lista.unidade,
                    "tipos": lista.tipos,
                    "total": lista.tipos.len(),
                    "requisicoes": lista.requisicoes,
                });
                crate::indice_local::anexar_avisos(&mut resposta, indice);
                println!("{resposta}");
            } else {
                for tipo in lista.tipos {
                    if let Some(id) = tipo.id {
                        println!("{id} | {}", tipo.nome);
                    } else {
                        println!("{}", tipo.nome);
                    }
                }
            }
            Ok(())
        }),
        AcaoDoCadastro::ListarTiposDocumentoExterno { processo } => {
            com_sessao(cli, |sessao, indice| {
                let lista = externo::listar(
                    sessao,
                    processo,
                    cli.unidade.as_deref(),
                    indice,
                    &mut EnvioHttps,
                )?;
                if cli.json {
                    let mut resposta = serde_json::to_value(&lista)?;
                    crate::indice_local::anexar_avisos(&mut resposta, indice);
                    println!("{resposta}");
                } else {
                    for tipo in lista.tipos {
                        println!("{} | {}", tipo.id, tipo.nome);
                    }
                }
                Ok(())
            })
        }
        AcaoDoCadastro::ListarHipotesesLegais { processo } => {
            com_sessao_referencias(cli, |sessao, indice, referencias| {
                let colheita = Colheita::das_referencias(indice, referencias);
                let lista = hipoteses::listar(
                    sessao,
                    processo.as_ref(),
                    cli.unidade.as_deref(),
                    indice,
                    &colheita,
                    &mut EnvioHttps,
                )?;
                if cli.json {
                    let mut resposta = serde_json::to_value(&lista)?;
                    crate::indice_local::anexar_avisos(&mut resposta, indice);
                    println!("{resposta}");
                } else {
                    for h in lista.hipoteses {
                        println!("{}", h.opcao);
                    }
                }
                Ok(())
            })
        }
    }
}
