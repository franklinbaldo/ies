#[derive(Debug, clap::Args)]
pub(crate) struct UsuarioArgs {
    #[command(subcommand)]
    acao: AcaoDoUsuario,
}

#[derive(Debug, clap::Subcommand)]
enum AcaoDoUsuario {
    /// Lista as pesquisas salvas oferecidas ao usuário da sessão
    ListarPesquisasSalvas,
    /// Lista as unidades oferecidas ao usuário da sessão
    ListarUnidades,
}

pub(crate) fn executar(cli: &crate::Cli, args: &UsuarioArgs) -> anyhow::Result<()> {
    match args.acao {
        AcaoDoUsuario::ListarPesquisasSalvas => crate::pesquisas_salvas::executar(cli),
        AcaoDoUsuario::ListarUnidades => crate::unidade_trocar::listar::executar(cli),
    }
}
