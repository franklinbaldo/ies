//! Consulta o autocomplete da pesquisa com a sessão configurada.
use crate::colheita_do_controle::Colheita;
use crate::indice_local::IndiceLocal;
use crate::pesquisa_web::fluxo::{CatalogoDaPesquisa, SessaoDaBusca, buscar_sugestoes};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, configuracao};

#[derive(Debug, clap::Args)]
pub(crate) struct ArgsDoCatalogo {
    #[command(subcommand)]
    acao: AcaoDoCatalogo,
}

#[derive(Debug, clap::Subcommand)]
enum AcaoDoCatalogo {
    /// Mostra as sugestões devolvidas pelo autocomplete da pesquisa
    Buscar {
        #[arg(value_parser = crate::pesquisa_web::filtros::texto_da_cli)]
        termo: String,
    },
}

pub(crate) fn executar(
    cli: &Cli,
    args: &ArgsDoCatalogo,
    catalogo: CatalogoDaPesquisa,
) -> anyhow::Result<()> {
    let AcaoDoCatalogo::Buscar { termo } = &args.acao;
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let resultado = buscar_sugestoes(
        &SessaoDaBusca {
            url_do_controle: referencias.url_do_controle(),
            origem: referencias.origem(),
            cookie: referencias.cookie(),
            controle_do_relogin: None,
        },
        cli.unidade.as_deref(),
        catalogo,
        termo,
        &Colheita::das_referencias(&indice, &referencias),
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&resultado)?);
    } else if resultado.sugestoes.is_empty() {
        println!("Nenhuma sugestão para a unidade {}.", resultado.unidade);
    } else {
        for sugestao in resultado.sugestoes {
            match sugestao.complemento {
                Some(complemento) => {
                    println!("{}: {} ({complemento})", sugestao.id, sugestao.rotulo)
                }
                None => println!("{}: {}", sugestao.id, sugestao.rotulo),
            }
        }
    }
    Ok(())
}
