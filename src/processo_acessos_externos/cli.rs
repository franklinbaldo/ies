use crate::documento::NumeroDocumento;
use crate::processo::NumeroProcesso;
use clap::Args;

/// Parâmetros de linha de comando para liberar acesso externo a um processo.
#[derive(Args, Debug, Clone)]
pub(crate) struct LiberarAcessoExternoArgs {
    #[arg(value_parser = NumeroProcesso::novo)]
    pub(crate) numero: NumeroProcesso,
    /// Nome oferecido pelo autocomplete do SEI.
    #[arg(long)]
    pub(crate) destinatario: String,
    /// E-mail, quando o contato não é usuário externo cadastrado.
    #[arg(long)]
    pub(crate) email: Option<String>,
    /// Validade em dias.
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    pub(crate) dias: u32,
    /// Motivo da disponibilização.
    #[arg(long)]
    pub(crate) motivo: String,
    /// ID ou rótulo do remetente oferecido pela unidade.
    #[arg(long)]
    pub(crate) de: Option<String>,
    /// Documentos específicos para liberação parcial (repita `--documento NUMERO`).
    #[arg(long = "documento", value_name = "NUMERO", value_parser = NumeroDocumento::novo)]
    pub(crate) documentos: Vec<NumeroDocumento>,
    #[arg(long)]
    pub(crate) confirmar: bool,
}
