use crate::Cli;
use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub(crate) struct TextoPadraoArgs {
    #[command(subcommand)]
    acao: TextoPadraoAcao,
}

#[derive(Debug, Subcommand)]
enum TextoPadraoAcao {
    /// Prévia de alteração de um texto padrão; --confirmar envia uma única vez
    Alterar(super::AlterarArgs),
    /// Prévia do cadastro; --confirmar envia uma única vez
    Criar(super::CriarArgs),
    /// Mostra o conteúdo publicado para o ID textual da tabela de textos padrão
    Obter {
        #[arg(value_parser = super::id_do_texto)]
        id: String,
    },
}

pub(crate) fn executar(cli: &Cli, args: &TextoPadraoArgs) -> anyhow::Result<()> {
    let unidade = cli.unidade.as_deref();
    match &args.acao {
        TextoPadraoAcao::Alterar(args) => super::criacao::alterar(unidade, cli.json, args),
        TextoPadraoAcao::Criar(args) => super::criacao::executar(unidade, cli.json, args),
        TextoPadraoAcao::Obter { id } => super::detalhe::executar(unidade, cli.json, id),
    }
}
