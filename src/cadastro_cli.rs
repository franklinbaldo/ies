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

#[derive(Debug, clap::Subcommand)]
enum AcaoDoCadastro {
    /// Lista todos os tipos oferecidos em Iniciar Processo para a unidade ativa.
    ListarTiposProcesso,
    /// Lista os tipos de documento interno oferecidos para um processo.
    ListarTiposDocumento {
        /// NUP do processo aberto na unidade ativa.
        #[arg(long, value_parser = NumeroProcesso::novo)]
        processo: NumeroProcesso,
    },
}

pub(crate) fn executar(cli: &Cli, args: &Cadastro) -> anyhow::Result<()> {
    match &args.acao {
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
    }
}
