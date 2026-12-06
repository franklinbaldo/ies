use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub(super) struct MarcadorArgs {
    #[command(subcommand)]
    pub(super) acao: Option<MarcadorAcao>,
}

#[derive(Debug, Subcommand)]
pub(super) enum MarcadorAcao {
    /// Prévia sem escrita; confirmação apenas na bancada sintética sei.test
    Criar {
        #[arg(long)]
        nome: String,
        #[arg(long)]
        cor: String,
        #[arg(long, default_value = "")]
        descricao: String,
        /// Confirma na bancada sei.test por POST único e releitura; em falha após POST, confira antes de repetir
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia ou alteração confirmada de marcador ativo, apenas na bancada sei.test
    Alterar {
        #[arg(long)]
        id: String,
        #[arg(long)]
        nome: Option<String>,
        #[arg(long)]
        cor: Option<String>,
        /// Omita para preservar; informe string vazia para limpar
        #[arg(long)]
        descricao: Option<String>,
        #[arg(long)]
        confirmar: bool,
    },
    /// Desativa um marcador na bancada sei.test
    Desativar {
        #[arg(long)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Reativa um marcador na bancada sei.test
    Reativar {
        #[arg(long)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Exclui definitivamente um marcador na bancada sei.test
    Excluir {
        #[arg(long)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Consulta a caixa R por marcador e restaura o filtro (bancada sintética)
    ListarProcessos {
        #[arg(long)]
        id: String,
    },
    /// Lista marcadores da página de catálogo observada
    Listar {
        /// Seleciona inativos, sem alternar o filtro persistente do SEI
        #[arg(long)]
        inativos: bool,
    },
}
