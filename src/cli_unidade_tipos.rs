//! Argumentos de `ies unidade`, separados de `main.rs`.
use crate::{
    cli_unidade_aux, nivel_de_detalhe, unidade_retornos, unidade_retornos_web, unidade_trocar_cli,
};
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub(crate) struct Unidade {
    #[command(subcommand)]
    pub(crate) acao: Option<UnidadeAcao>,
}

#[derive(Debug, Subcommand)]
pub(crate) enum UnidadeAcao {
    /// Lista os itens publicados na lixeira da unidade ativa.
    ListarLixeira {
        /// Pede a página N da lixeira (um POST que altera a página lembrada)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Lê todas as páginas em ordem e confere a cobertura da lixeira
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Consulta os quadros publicados no Painel de Controle.
    Painel,
    /// Lista as unidades já guardadas no índice local, sem rede
    Listar {
        /// Recolhe uma lista nova pela lupa da unidade no SEI
        #[arg(long)]
        atualizar: bool,
    },
    /// Consulta destinos para envio de processo ou bloco de assinatura na lupa do SEI
    ListarDestinos(OpcoesDeDestino),
    /// Pesquisa no índice local por sigla ou descrição, sem rede
    Pesquisar {
        #[arg(value_parser = clap::builder::NonEmptyStringValueParser::new())]
        termo: String,
    },
    /// Mostra a unidade ativa pelo rótulo publicado na página do Controle
    Atual,
    /// Lista os grupos de blocos publicados para a unidade ativa
    ListarGruposBloco {
        /// Número da página (1-based); sem --pagina nem --todas, coleta todas as páginas
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas (padrão quando --pagina não é informado)
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os grupos de Acompanhamento Especial publicados para a unidade ativa
    ListarGruposAcompanhamento {
        /// Número da página (1-based); sem --pagina nem --todas, coleta todas as páginas
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas (padrão quando --pagina não é informado)
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista a página ou todas as páginas de Acompanhamento Especial da unidade ativa
    ListarAcompanhamentos {
        /// Número da página (1-based); sem --pagina nem --todas, coleta todas as páginas
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas (padrão quando --pagina não é informado)
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
        /// Filtra pelo nome exato do grupo publicado em selGrupoAcompanhamento
        #[arg(long)]
        grupo: Option<String>,
    },
    /// Lista os grupos de e-mail publicados para a unidade ativa
    ListarGruposEmail {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os controles de prazo publicados para a unidade ativa
    ListarPrazos {
        /// Pede a página N dos prazos (um POST que altera a página lembrada)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Lê todas as páginas em ordem e confere a cobertura dos prazos
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista as reaberturas programadas publicadas para a unidade ativa
    ListarReaberturas {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
        /// Lista as reaberturas já efetivadas/processadas em vez das agendadas
        #[arg(long)]
        efetivadas: bool,
    },
    /// Lista os favoritos (modelos de protocolo) publicados para a unidade ativa
    ListarFavoritos {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os grupos de favoritos publicados para a unidade ativa
    ListarGruposFavorito {
        /// Número da página (1-based)
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os processos da unidade na visão detalhada, com colunas
    ListarProcessos {
        /// Exporta a lista verificada para novo arquivo privado
        #[arg(long)]
        saida: Option<PathBuf>,
        /// Pede a página N da visão detalhada (um POST que altera a página lembrada)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Lê todas as páginas em ordem e confere a cobertura da lista
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os textos padrão publicados para a unidade ativa
    ListarTextosPadrao {
        /// Número da página (1-based); sem --pagina nem --todas, coleta todas as páginas
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas (padrão quando --pagina não é informado)
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Mostra as 12 opções do Nível de detalhe; com --definir, prévia da escrita
    Colunas {
        /// Colunas a deixar marcadas: `todas` (as publicadas) ou chaves separadas por vírgula; sem --confirmar, só prévia
        #[arg(
            long,
            value_name = "todas|LISTA",
            value_parser = nivel_de_detalhe::AlvoDasColunas::interpretar
        )]
        definir: Option<nivel_de_detalhe::AlvoDasColunas>,
        /// Salva a configuração pedida (um POST) e confere por leitura
        #[arg(long, requires = "definir")]
        confirmar: bool,
    },
    /// Troca a unidade ativa da sessão; vale para toda a sessão da conta (todos os agentes que a usam). Sem --confirmar, só prévia
    Trocar {
        /// Sigla como a tela Trocar Unidade a mostra (byte a byte)
        #[arg(value_parser = unidade_trocar_cli::sigla_da_troca)]
        sigla: String,
        /// Envia a troca (um POST) e confere pelo Controle da unidade nova
        #[arg(long)]
        confirmar: bool,
    },
    /// Lista Recebidos da unidade: a página observada, com total e faixa
    Recebidos(ListaDaUnidade),
    /// Lista Gerados da unidade: a página observada, com total e faixa
    Gerados(ListaDaUnidade),
    /// Consulta os totais de estatísticas da unidade ativa em um período
    Estatisticas {
        /// Primeiro dia do período (AAAA-MM-DD)
        #[arg(long, value_name = "AAAA-MM-DD", value_parser = cli_unidade_aux::data_do_acervo)]
        de: unidade_retornos::DataCivil,
        /// Último dia do período (AAAA-MM-DD)
        #[arg(long, value_name = "AAAA-MM-DD", value_parser = cli_unidade_aux::data_do_acervo)]
        ate: unidade_retornos::DataCivil,
        /// Filtra por órgão publicado no seletor da consulta
        #[arg(long)]
        orgao: Option<String>,
        /// Inclui o detalhamento por tipo de processo e documento publicado na resposta
        #[arg(long)]
        detalhar: bool,
    },
    /// Consulta o desempenho dos processos no período.
    Desempenho {
        /// Data inicial
        #[arg(long, value_parser = crate::unidade_desempenho::data_da_cli)]
        de: unidade_retornos::DataCivil,
        /// Data final
        #[arg(long, value_parser = crate::unidade_desempenho::data_da_cli)]
        ate: unidade_retornos::DataCivil,
        /// Considera somente processos concluídos
        #[arg(long)]
        concluidos: bool,
        /// Filtra por órgão publicado no seletor da consulta
        #[arg(long)]
        orgao: Option<String>,
        /// Filtra por tipo de processo via autocompletar (repetível)
        #[arg(long = "tipo")]
        tipos: Vec<String>,
        /// Consulta também o detalhamento de processos por tipo retornado
        #[arg(long)]
        detalhar: bool,
        /// Página 1-based do detalhamento (exige --detalhar)
        #[arg(long, requires = "detalhar", value_parser = clap::value_parser!(u32).range(1..), conflicts_with = "todas")]
        pagina: Option<u32>,
        /// Percorre todas as páginas do detalhamento (exige --detalhar)
        #[arg(long, requires = "detalhar", conflicts_with = "pagina")]
        todas: bool,
    },
    /// Consulta o acervo histórico da unidade ao final da data informada
    Acervo {
        /// Data civil AAAA-MM-DD
        #[arg(long, value_name = "AAAA-MM-DD", value_parser = cli_unidade_aux::data_do_acervo)]
        em: unidade_retornos::DataCivil,
        /// Exporta a fotografia verificada para novo arquivo privado
        #[arg(long)]
        saida: Option<PathBuf>,
    },
    /// Lista os retornos programados da unidade na tela Web do SEI
    Retornos {
        /// Mes AAAA-MM (ausente: mes marcado como hoje pelo SEI)
        #[arg(long, value_name = "AAAA-MM", value_parser = unidade_retornos_web::mes_da_cli)]
        mes: Option<unidade_retornos::MesAno>,
    },
    /// Lista processos atribuídos por usuário via Controle (`procedimento_atribuicao_listar`)
    ListarAtribuicoes {
        /// Sigla/login, nome ou ID do usuário atribuído publicado no Controle
        #[arg(long)]
        usuario: Option<String>,
        /// Pede a página N das atribuições do usuário (1-based; exige `--usuario`)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..),
            requires = "usuario"
        )]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas para `--usuario` até o fim e restaura a página 1
        #[arg(long, conflicts_with = "pagina", requires = "usuario")]
        todas: bool,
    },
    /// Lista os processos sobrestados na unidade ativa
    #[command(visible_alias = "listar-sobrestados")]
    Sobrestados {
        /// Pede a página N da lista (1-based)
        #[arg(
            long,
            value_name = "N",
            value_parser = clap::value_parser!(u32).range(1..)
        )]
        pagina: Option<u32>,
        /// Lê todas as páginas em ordem e confere a cobertura da lista
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Lista os grupos de contatos publicados para a unidade ativa
    #[command(visible_alias = "grupos-contatos")]
    ListarGruposContatos {
        /// Número da página (1-based); sem --pagina nem --todas, coleta todas as páginas
        #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas (padrão quando --pagina não é informado)
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
}

#[derive(Debug, Args)]
pub(crate) struct OpcoesDeDestino {
    /// Tela usada para abrir a lupa
    #[arg(long, value_enum, default_value = "envio")]
    pub(crate) para: crate::unidade_lupa::ParaDestino,
    /// Nome do órgão oferecido na lupa
    #[arg(long, default_value = "")]
    pub(crate) orgao: String,
    /// Parte da sigla da unidade de destino
    #[arg(long, default_value = "")]
    pub(crate) sigla: String,
    /// Parte da descrição da unidade de destino
    #[arg(long, default_value = "")]
    pub(crate) descricao: String,
    /// Número da página, a partir de 1
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) pagina: u32,
    /// Percorre todas as páginas publicadas pela lupa na mesma sessão
    #[arg(long, conflicts_with = "pagina")]
    pub(crate) todas: bool,
}

/// Opções de uma lista independente da caixa (Recebidos ou Gerados).
#[derive(Debug, Args)]
pub(crate) struct ListaDaUnidade {
    /// Exporta a lista verificada para novo arquivo privado
    #[arg(long)]
    pub(crate) saida: Option<PathBuf>,
    /// Pede a página N da lista: um POST que altera a página lembrada (na visão detalhada, troca para a resumida)
    #[arg(
        long,
        value_name = "N",
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    pub(crate) pagina: Option<u32>,
    /// Lê todas as páginas em ordem e confere a cobertura da lista
    #[arg(long, conflicts_with = "pagina")]
    pub(crate) todas: bool,
}
