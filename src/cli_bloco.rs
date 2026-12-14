//! Argumentos de `ies bloco`, separados de `main.rs`.
use crate::bloco;
use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub(crate) struct Bloco {
    /// Número de bloco a detalhar; sem número, usar listar
    pub(crate) numero: Option<u64>,
    /// Tipo do bloco ao detalhar por número (assinatura, interno ou reuniao)
    #[arg(long, value_enum, requires = "numero")]
    pub(crate) tipo: Option<bloco::TipoBloco>,
    /// Número da página do detalhe do bloco (1-based)
    #[arg(
        long,
        value_name = "N",
        requires = "numero",
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    pub(crate) pagina: Option<u32>,
    /// Lê todas as páginas do detalhe do bloco e restaura a página inicial
    #[arg(long, requires = "numero", conflicts_with = "pagina")]
    pub(crate) todas: bool,
    #[command(subcommand)]
    pub(crate) acao: Option<BlocoAcao>,
}
#[derive(Debug, Subcommand)]
pub(crate) enum BlocoAcao {
    /// Cria bloco; sem --confirmar, só prévia
    Criar {
        /// Tipo de bloco (assinatura, interno ou reuniao)
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
        descricao: String,
        /// Nome ou ID exato do grupo de blocos (`selGrupoBloco`, ou `Nenhum`/vazio para padrão)
        #[arg(long)]
        grupo: Option<String>,
        /// Sigla, nome ou rótulo completo exato da unidade de destino (repetível; para assinatura e reuniao, recusado em interno)
        #[arg(long, value_parser = crate::processo_enviar_cli::sigla_de_destino)]
        para: Vec<String>,
        #[arg(long)]
        confirmar: bool,
    },
    /// Altera bloco publicado (descrição ou destinos); sem --confirmar, só prévia
    #[command(group = clap::ArgGroup::new("alteracao").required(true).multiple(true))]
    Alterar {
        /// Número do bloco publicado na unidade de trabalho
        bloco: u64,
        /// Tipo de bloco (assinatura, interno ou reuniao)
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Sigla, nome ou rótulo completo exato da unidade a acrescentar (repetível); exige correspondência única
        #[arg(long, group = "alteracao", value_parser = crate::processo_enviar_cli::sigla_de_destino)]
        para: Vec<String>,
        /// Sigla, nome ou rótulo completo exato da unidade a retirar (repetível); exige correspondência única
        #[arg(long, group = "alteracao", value_parser = crate::processo_enviar_cli::sigla_de_destino)]
        retirar_para: Vec<String>,
        /// Nova descrição do bloco
        #[arg(long, group = "alteracao", value_parser = clap::builder::NonEmptyStringValueParser::new())]
        descricao: Option<String>,
        /// Novo grupo de blocos (`selGrupoBloco`: nome, ID, ou `Nenhum`/vazio para limpar)
        #[arg(long, group = "alteracao")]
        grupo: Option<String>,
        /// Confirma a alteração por POST único e releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Disponibiliza bloco de assinatura ou reunião; sem --confirmar, só prévia
    Disponibilizar {
        /// Número do bloco publicado pela lista da unidade
        bloco: u64,
        /// Tipo do bloco: assinatura ou reuniao
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: crate::bloco::TipoBloco,
        /// Executa a disponibilização após conferir estado e destinos
        #[arg(long)]
        confirmar: bool,
    },
    /// Cancela disponibilização de bloco de assinatura ou reunião; sem --confirmar, só prévia
    CancelarDisponibilizacao {
        /// Identidade lexical do bloco disponibilizado na geradora
        bloco: String,
        /// Tipo do bloco: assinatura ou reuniao
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: crate::bloco::TipoBloco,
        /// Executa o cancelamento após conferir a oferta na linha
        #[arg(long)]
        confirmar: bool,
    },
    /// Devolve bloco recebido à unidade geradora; sem --confirmar, só prévia
    Devolver {
        /// Identidade lexical do bloco recebido
        bloco: String,
        /// Tipo do bloco: assinatura ou reuniao
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: crate::bloco::TipoBloco,
        /// Executa a devolução após conferir a oferta na linha
        #[arg(long)]
        confirmar: bool,
    },
    /// Conclui bloco; sem --confirmar, só prévia
    Concluir {
        /// Identidade lexical do bloco gerado ou retornado
        bloco: String,
        /// Tipo de bloco (assinatura, interno ou reuniao)
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Executa a conclusão após conferir a oferta na linha
        #[arg(long)]
        confirmar: bool,
    },
    /// Reabre bloco concluído; sem --confirmar, só prévia
    Reabrir {
        /// Identidade lexical do bloco concluído
        bloco: String,
        /// Tipo de bloco (assinatura, interno ou reuniao)
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Executa a reabertura após conferir a oferta na linha
        #[arg(long)]
        confirmar: bool,
    },
    /// Exclui bloco vazio; sem --confirmar, só prévia
    Excluir {
        /// Identidade lexical do bloco vazio
        bloco: String,
        /// Tipo de bloco (assinatura, interno ou reuniao)
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Executa a exclusão após confirmar ausência de documentos ou processos
        #[arg(long)]
        confirmar: bool,
    },
    /// Anota um documento (bloco assinatura) ou processo (interno/reunião); sem --confirmar, só prévia
    Anotar {
        /// Identidade lexical do bloco gerado
        bloco: String,
        /// Tipo do bloco: assinatura, interno ou reuniao
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: crate::bloco::TipoBloco,
        /// Número SEI do documento na lista do bloco de assinatura
        #[arg(
            long,
            conflicts_with = "processo",
            required_unless_present = "processo",
            value_parser = crate::documento::NumeroDocumento::novo
        )]
        documento: Option<crate::documento::NumeroDocumento>,
        /// NUP do processo na lista do bloco interno ou de reunião
        #[arg(
            long,
            conflicts_with = "documento",
            required_unless_present = "documento",
            value_parser = crate::processo::NumeroProcesso::novo
        )]
        processo: Option<crate::processo::NumeroProcesso>,
        /// Novo texto da anotação, inclusive vazio para limpar
        #[arg(long)]
        texto: String,
        /// Confirma a anotação por POST único e releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Retira um documento (bloco assinatura) ou processo (interno/reunião); sem --confirmar, só prévia
    Retirar {
        /// Identidade lexical do bloco gerado
        bloco: String,
        /// Tipo do bloco: assinatura, interno ou reuniao
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: crate::bloco::TipoBloco,
        /// Número SEI do documento na lista do bloco de assinatura
        #[arg(
            long,
            conflicts_with = "processo",
            required_unless_present = "processo",
            value_parser = crate::documento::NumeroDocumento::novo
        )]
        documento: Option<crate::documento::NumeroDocumento>,
        /// NUP do processo na lista do bloco interno ou de reunião
        #[arg(
            long,
            conflicts_with = "documento",
            required_unless_present = "documento",
            value_parser = crate::processo::NumeroProcesso::novo
        )]
        processo: Option<crate::processo::NumeroProcesso>,
        /// Confirma a retirada por POST único e releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Assina documentos em bloco de assinatura; sem --confirmar, só prévia
    Assinar {
        /// Identidade lexical do bloco de assinatura
        bloco: String,
        /// Números SEI dos documentos a assinar; sem ele, seleciona os documentos pendentes do bloco
        #[arg(
            long = "documento",
            value_name = "NUMERO",
            value_parser = crate::documento::NumeroDocumento::novo
        )]
        documentos: Vec<crate::documento::NumeroDocumento>,
        /// Cargo/função exatamente como uma opção da tela de assinatura
        #[arg(long, value_name = "TEXTO")]
        cargo: Option<String>,
        /// Assina (não se desfaz); exige --cargo
        #[arg(long, requires = "cargo")]
        confirmar: bool,
    },
    /// Lista blocos da unidade na página observada ou em todas as páginas
    Listar {
        /// Tipo de bloco oferecido pelo menu Web
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Filtra por estado em `frmBlocoLista` (pode repetir `--estado`)
        #[arg(long = "estado", value_enum)]
        estados: Vec<crate::bloco_estado::EstadoDoBloco>,
        /// Filtra pelo nome ou ID do grupo de blocos (`selGrupoBloco`)
        #[arg(long)]
        grupo: Option<String>,
        /// Filtra por palavras-chave (`txtPalavrasPesquisaBloco`)
        #[arg(long)]
        palavras: Option<String>,
        /// Filtra apenas blocos com sinalização de prioridade (`chkSinPrioridade`)
        #[arg(long)]
        prioridade: bool,
        /// Filtra apenas blocos com sinalização de revisão (`chkSinRevisao`)
        #[arg(long)]
        revisao: bool,
        /// Filtra apenas blocos com comentários (`chkSinComentario`)
        #[arg(long)]
        comentario: bool,
        /// Página (1-based) da listagem de blocos a consultar
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Inclui documento(s) (bloco de assinatura) ou processo (interno/reunião) em bloco; sem --confirmar, só prévia
    #[command(group(clap::ArgGroup::new("alvo").required(true).args(["documento", "processo"])))]
    Incluir {
        /// Número do bloco publicado pela lista da unidade
        bloco: u64,
        /// Número(s) SEI do(s) documento(s) (bloco de assinatura; pode repetir)
        #[arg(long, value_parser = crate::documento::NumeroDocumento::novo)]
        documento: Vec<crate::documento::NumeroDocumento>,
        /// NUP do processo (bloco interno ou de reunião)
        #[arg(long)]
        processo: Option<String>,
        /// Inclui e já disponibiliza o bloco na mesma operação (`sbmIncluirDisponibilizar`, apenas com --documento)
        #[arg(long, requires = "documento", conflicts_with = "processo")]
        disponibilizar: bool,
        /// Executa a inclusão (sem isso, só prévia)
        #[arg(long)]
        confirmar: bool,
    },
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    #[test]
    fn a_matriz_cobre_os_subcomandos_de_bloco_da_cli() {
        let cli = crate::Cli::command();
        let bloco = cli.find_subcommand("bloco").unwrap();
        let matriz = include_str!("../docs/performance/matriz-requisicoes-blocos.md");
        for comando in bloco.get_subcommands().filter(|c| c.get_name() != "help") {
            let operacao = comando.get_name().replace('-', "_");
            let linha = format!("| `bloco.{operacao}` |");
            assert!(
                matriz.lines().any(|l| l.starts_with(&linha)),
                "Falta a linha de bloco.{operacao} na matriz de requisições"
            );
        }
    }
}
