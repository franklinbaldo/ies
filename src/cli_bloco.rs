//! Argumentos de `ies bloco`, separados de `main.rs`.
use crate::bloco;
use clap::{Args, Subcommand};

#[derive(Debug, Args)]
pub(crate) struct Bloco {
    /// Número de bloco de assinatura a detalhar; sem número, usar listar
    pub(crate) numero: Option<u64>,
    #[command(subcommand)]
    pub(crate) acao: Option<BlocoAcao>,
}
#[derive(Debug, Subcommand)]
pub(crate) enum BlocoAcao {
    /// Cria bloco de assinatura; sem --confirmar, só prévia
    Criar {
        #[arg(long, value_parser = clap::builder::NonEmptyStringValueParser::new())]
        descricao: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Acréscimo de destino; sem --confirmar, só prévia
    Alterar {
        /// Número do bloco de assinatura publicado na unidade de trabalho
        bloco: u64,
        /// Sigla, nome ou rótulo completo exato da unidade a acrescentar; exige correspondência única
        #[arg(long, value_parser = crate::processo_enviar_cli::sigla_de_destino)]
        para: String,
        /// Confirma a escrita (um POST) e confere o resultado
        #[arg(long)]
        confirmar: bool,
    },
    /// Disponibiliza bloco de assinatura para as unidades de destino; sem --confirmar, só prévia
    Disponibilizar {
        /// Número do bloco de assinatura publicado pela lista da unidade
        bloco: u64,
        /// Confirma a disponibilização (um POST) e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Cancela disponibilização de bloco na unidade geradora; sem --confirmar, só prévia
    CancelarDisponibilizacao {
        /// Identidade lexical do bloco disponibilizado na geradora
        bloco: String,
        /// Confirma o cancelamento (um POST) e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Devolve bloco recebido à unidade geradora; sem --confirmar, só prévia
    Devolver {
        /// Identidade lexical do bloco recebido
        bloco: String,
        /// Confirma a devolução (um POST) e confere ausência por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Conclui bloco gerado na unidade; sem --confirmar, só prévia
    Concluir {
        /// Identidade lexical do bloco gerado
        bloco: String,
        /// Confirma a conclusão (um POST) e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Reabre bloco concluído na unidade; sem --confirmar, só prévia
    Reabrir {
        /// Identidade lexical do bloco concluído
        bloco: String,
        /// Confirma a reabertura e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Exclui bloco de assinatura vazio na unidade; sem --confirmar, só prévia
    Excluir {
        /// Identidade lexical do bloco vazio
        bloco: String,
        /// Confirma a exclusão (um POST) e confere ausência por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Anota um documento no bloco de assinatura; sem --confirmar, só prévia
    Anotar {
        /// Identidade lexical do bloco gerado
        bloco: String,
        /// Número SEI do documento na lista do bloco
        #[arg(long, value_parser = crate::documento::NumeroDocumento::novo)]
        documento: crate::documento::NumeroDocumento,
        /// Novo texto da anotação, inclusive vazio para limpar
        #[arg(long)]
        texto: String,
        /// Envia uma vez e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Retira um documento do bloco de assinatura; sem --confirmar, só prévia
    Retirar {
        /// Identidade lexical do bloco gerado
        bloco: String,
        /// Número SEI do documento na lista do bloco
        #[arg(long, value_parser = crate::documento::NumeroDocumento::novo)]
        documento: crate::documento::NumeroDocumento,
        /// Envia uma vez e confere por releitura
        #[arg(long)]
        confirmar: bool,
    },
    /// Lista blocos da unidade na página atualmente observada
    Listar {
        /// Tipo de bloco oferecido pelo menu Web
        #[arg(long, value_enum, default_value = "assinatura")]
        tipo: bloco::TipoBloco,
        /// Página 1: validação da página atual; páginas adicionais em desenvolvimento
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
    },
    /// Inclui documento (bloco de assinatura) ou processo (interno/reunião) em bloco; sem --confirmar, só prévia
    #[command(group(clap::ArgGroup::new("alvo").required(true).args(["documento", "processo"])))]
    Incluir {
        /// Número do bloco publicado pela lista da unidade
        bloco: u64,
        /// Número SEI do documento (bloco de assinatura)
        #[arg(long, value_parser = crate::documento::NumeroDocumento::novo)]
        documento: Option<crate::documento::NumeroDocumento>,
        /// NUP do processo (bloco interno ou de reunião)
        #[arg(long)]
        processo: Option<String>,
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
