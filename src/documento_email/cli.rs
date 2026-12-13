use crate::documento::NumeroDocumento;
use crate::processo::NumeroProcesso;
use clap::Args;

/// Parâmetros de linha de comando para enviar processo por e-mail.
#[derive(Args, Debug, Clone)]
pub(crate) struct ProcessoEnviarEmailArgs {
    #[arg(value_parser = NumeroProcesso::novo)]
    pub(crate) numero: NumeroProcesso,
    #[arg(long)]
    pub(crate) de: String,
    /// Destinatário(s) de e-mail (repita `--para EMAIL`).
    #[arg(long, required = true)]
    pub(crate) para: Vec<String>,
    /// Envia destinatários como cópia oculta (`chkSinCCO`).
    #[arg(long)]
    pub(crate) cco: bool,
    /// Documentos do processo a anexar ao e-mail (repita `--documento NUMERO`).
    #[arg(long = "documento", value_name = "NUMERO", value_parser = NumeroDocumento::novo)]
    pub(crate) documentos: Vec<NumeroDocumento>,
    #[arg(long)]
    pub(crate) assunto: String,
    #[arg(long)]
    pub(crate) mensagem: String,
    #[arg(long)]
    pub(crate) confirmar: bool,
}

/// Parâmetros de linha de comando para enviar documento por e-mail.
#[derive(Args, Debug, Clone)]
pub(crate) struct DocumentoEnviarEmailArgs {
    #[arg(value_parser = NumeroDocumento::novo)]
    pub(crate) numero: NumeroDocumento,
    #[arg(long)]
    pub(crate) de: String,
    /// Destinatário(s) de e-mail (repita `--para EMAIL`).
    #[arg(long, required = true)]
    pub(crate) para: Vec<String>,
    /// Envia destinatários como cópia oculta (`chkSinCCO`).
    #[arg(long)]
    pub(crate) cco: bool,
    #[arg(long)]
    pub(crate) assunto: String,
    #[arg(long)]
    pub(crate) mensagem: String,
    #[arg(long)]
    pub(crate) confirmar: bool,
}
