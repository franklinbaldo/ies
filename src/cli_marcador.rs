use clap::{Args, Subcommand, ValueEnum};

#[derive(Clone, Copy, Debug, ValueEnum)]
pub(super) enum CategoriaDoMarcador {
    Recebidos,
    Gerados,
}

impl From<CategoriaDoMarcador> for crate::dominio::Categoria {
    fn from(categoria: CategoriaDoMarcador) -> Self {
        match categoria {
            CategoriaDoMarcador::Recebidos => Self::Recebidos,
            CategoriaDoMarcador::Gerados => Self::Gerados,
        }
    }
}

#[derive(Debug, Args)]
pub(crate) struct MarcadorArgs {
    #[command(subcommand)]
    pub(crate) acao: Option<MarcadorAcao>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum MarcadorAcao {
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
    /// Consulta a caixa R por marcador e restaura o filtro
    ListarProcessos {
        #[arg(long)]
        id: String,
        #[arg(long, requires = "pagina")]
        categoria: Option<CategoriaDoMarcador>,
        #[arg(long, requires = "categoria", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
    },
    /// Lista marcadores da página de catálogo observada
    Listar {
        /// Seleciona inativos, sem alternar o filtro persistente do SEI
        #[arg(long)]
        inativos: bool,
    },
}
