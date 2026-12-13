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
    /// Prévia sem escrita (sem --confirmar); confirmação por POST único e releitura
    Criar {
        #[arg(long)]
        nome: String,
        #[arg(long)]
        cor: String,
        #[arg(long, default_value = "")]
        descricao: String,
        /// Confirma por POST único e releitura; em falha após POST, confira antes de repetir
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia ou alteração confirmada de marcador ativo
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
    /// Desativa um marcador da unidade (sem --confirmar, só prévia)
    Desativar {
        #[arg(long)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Reativa um marcador desativado da unidade (sem --confirmar, só prévia)
    Reativar {
        #[arg(long)]
        id: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Exclui definitivamente um marcador da unidade (sem --confirmar, só prévia)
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
        #[arg(long, requires = "alcance")]
        categoria: Option<CategoriaDoMarcador>,
        #[arg(long, requires = "categoria", group = "alcance", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas de cada categoria consultada
        #[arg(long, conflicts_with = "pagina", group = "alcance")]
        todas: bool,
    },
    /// Lista marcadores da unidade (página observada, --pagina N ou --todas)
    Listar {
        /// Seleciona inativos, sem alternar o filtro persistente do SEI
        #[arg(long)]
        inativos: bool,
        /// Página (1-based) do catálogo de marcadores
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas do catálogo em ordem e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
}
