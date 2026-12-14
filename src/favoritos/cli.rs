//! Superfície CLI de `grupo-favorito`, `favorito`, `processo favoritar` e `documento favoritar`.
use super::{validar_descricao, validar_id_numerico, validar_nome_grupo};
use clap::{Args, Subcommand};

#[derive(Args, Debug)]
pub(crate) struct GrupoFavorito {
    #[command(subcommand)]
    pub(crate) acao: Option<GrupoFavoritoAcao>,
}

#[derive(Subcommand, Debug)]
pub(crate) enum GrupoFavoritoAcao {
    /// Lista os grupos de favoritos da unidade ativa
    Listar {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Prévia ou criação de um novo grupo de favoritos
    Criar {
        /// Nome do grupo de favoritos (até 50 caracteres UTF-16)
        #[arg(long, value_parser = validar_nome_grupo)]
        nome: String,
        /// Executa o POST único e confirma por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia ou renomeação de um grupo de favoritos pelo ID
    Alterar {
        /// ID numérico do grupo de favoritos
        #[arg(value_parser = validar_id_numerico)]
        id: String,
        /// Novo nome do grupo de favoritos (até 50 caracteres UTF-16)
        #[arg(long, value_parser = validar_nome_grupo)]
        nome: String,
        /// Executa o POST único e confirma por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia ou exclusão de um grupo de favoritos pelo ID
    Excluir {
        /// ID numérico do grupo de favoritos
        #[arg(value_parser = validar_id_numerico)]
        id: String,
        /// Executa o POST único e confirma por releitura
        #[arg(long)]
        confirmar: bool,
    },
}

#[derive(Args, Debug)]
pub(crate) struct Favorito {
    #[command(subcommand)]
    pub(crate) acao: Option<FavoritoAcao>,
}

#[derive(Subcommand, Debug)]
pub(crate) enum FavoritoAcao {
    /// Lista os favoritos da unidade ativa
    Listar {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Prévia ou alteração de descrição e/ou grupo de um favorito pelo ID
    Alterar {
        /// ID numérico do favorito
        #[arg(value_parser = validar_id_numerico)]
        id: String,
        /// Nova descrição para o favorito (até 1000 caracteres UTF-16)
        #[arg(long, value_parser = validar_descricao, required_unless_present_any = ["grupo", "sem_grupo"])]
        descricao: Option<String>,
        /// ID ou nome exato do grupo publicado em selGrupoProtocoloModelo
        #[arg(long, conflicts_with = "sem_grupo")]
        grupo: Option<String>,
        /// Remove o vínculo com grupo (`selGrupoProtocoloModelo=null`)
        #[arg(long)]
        sem_grupo: bool,
        /// Executa o POST único e confirma por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Prévia ou exclusão de um favorito pelo ID
    Excluir {
        /// ID numérico do favorito
        #[arg(value_parser = validar_id_numerico)]
        id: String,
        /// Executa o POST único e confirma por releitura
        #[arg(long)]
        confirmar: bool,
    },
}

#[derive(Args, Debug)]
pub(crate) struct FavoritarProcesso {
    #[arg(value_parser = crate::processo::NumeroProcesso::novo)]
    pub(crate) numero: crate::processo::NumeroProcesso,
    /// Descrição opcional do favorito (até 1000 caracteres UTF-16)
    #[arg(long, value_parser = validar_descricao)]
    pub(crate) descricao: Option<String>,
    /// ID ou nome exato do grupo publicado em selGrupoProtocoloModelo
    #[arg(long)]
    pub(crate) grupo: Option<String>,
    /// Executa o POST único e confirma por releitura
    #[arg(long)]
    pub(crate) confirmar: bool,
}

#[derive(Args, Debug)]
pub(crate) struct FavoritarDocumento {
    #[arg(value_parser = crate::documento::NumeroDocumento::novo)]
    pub(crate) numero: crate::documento::NumeroDocumento,
    /// Descrição opcional do favorito (até 1000 caracteres UTF-16)
    #[arg(long, value_parser = validar_descricao)]
    pub(crate) descricao: Option<String>,
    /// ID ou nome exato do grupo publicado em selGrupoProtocoloModelo
    #[arg(long)]
    pub(crate) grupo: Option<String>,
    /// Executa o POST único e confirma por releitura
    #[arg(long)]
    pub(crate) confirmar: bool,
}

pub(crate) fn executar_grupo(cli: &crate::Cli, args: &GrupoFavorito) -> anyhow::Result<()> {
    let Some(acao) = &args.acao else {
        crate::esquema_cli::show_noun_help("grupo-favorito");
        return Ok(());
    };
    match acao {
        GrupoFavoritoAcao::Listar { pagina, todas } => {
            super::grupos::listar(cli.unidade.as_deref(), cli.json, *pagina, *todas)
        }
        GrupoFavoritoAcao::Criar { nome, confirmar } => {
            super::grupos_escrita::criar(cli.unidade.as_deref(), cli.json, nome, *confirmar)
        }
        GrupoFavoritoAcao::Alterar {
            id,
            nome,
            confirmar,
        } => super::grupos_escrita::alterar(cli.unidade.as_deref(), cli.json, id, nome, *confirmar),
        GrupoFavoritoAcao::Excluir { id, confirmar } => {
            super::grupos_escrita::excluir(cli.unidade.as_deref(), cli.json, id, *confirmar)
        }
    }
}

pub(crate) fn executar_favorito(cli: &crate::Cli, args: &Favorito) -> anyhow::Result<()> {
    let Some(acao) = &args.acao else {
        crate::esquema_cli::show_noun_help("favorito");
        return Ok(());
    };
    match acao {
        FavoritoAcao::Listar { pagina, todas } => {
            crate::unidade_favoritos::executar(cli.unidade.as_deref(), cli.json, *pagina, *todas)
        }
        FavoritoAcao::Alterar {
            id,
            descricao,
            grupo,
            sem_grupo,
            confirmar,
        } => super::gerir::alterar(
            cli.unidade.as_deref(),
            cli.json,
            id,
            descricao.as_deref(),
            grupo.as_deref(),
            *sem_grupo,
            *confirmar,
        ),
        FavoritoAcao::Excluir { id, confirmar } => {
            super::gerir::excluir(cli.unidade.as_deref(), cli.json, id, *confirmar)
        }
    }
}
