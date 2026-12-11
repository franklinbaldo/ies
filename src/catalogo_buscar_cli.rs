//! Consulta o autocomplete da pesquisa com a sessão configurada.
use crate::colheita_do_controle::Colheita;
use crate::indice_local::IndiceLocal;
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::fluxo::{CatalogoDaPesquisa, SessaoDaBusca, buscar_sugestoes};
use crate::sessao_login::{ControleDoRelogin, Relogado};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, configuracao, relogin_cli};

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
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let buscar = |controle_login: Option<&ControleDoRelogin>| {
        let referencias =
            ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
                .map_err(ErroBuscaDeProcesso::Transporte)?;
        let controle_do_relogin =
            relogin_cli::tela_do_proprio_relogin(&referencias, controle_login);
        buscar_sugestoes(
            &SessaoDaBusca {
                url_do_controle: referencias.url_do_controle(),
                origem: referencias.origem(),
                cookie: referencias.cookie(),
                controle_do_relogin: controle_do_relogin.as_ref(),
            },
            cli.unidade.as_deref(),
            catalogo,
            termo,
            &Colheita::das_referencias(&indice, &referencias),
            &mut EnvioHttps,
        )
    };
    let (mut resultado, nota) = relogin_cli::ler_reusando_controle(
        &arquivos,
        &indice,
        cli.unidade.as_deref(),
        ErroBuscaDeProcesso::sessao_encerrada,
        || buscar(None),
        |relogado| match relogado {
            Relogado::LoginRealizado { controle, .. } => Some(buscar(Some(&controle))),
            Relogado::GeracaoJaTrocada => None,
        },
    )
    .map_err(relogin_cli::subir)?;
    resultado.requisicoes = relogin_cli::somar(resultado.requisicoes, nota.as_ref());
    relogin_cli::avisar(cli.json, nota.as_ref());
    if cli.json {
        let mut valor = serde_json::to_value(&resultado)?;
        relogin_cli::anotar(&mut valor, nota.as_ref());
        println!("{}", serde_json::to_string_pretty(&valor)?);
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
