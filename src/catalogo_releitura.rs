//! Apresentação da evidência independente do aceite da escrita.

pub(crate) fn descrever<T>(
    resultado: &anyhow::Result<T>,
    efeito: impl FnOnce(&T) -> String,
) -> String {
    match resultado {
        Ok(valor) => efeito(valor),
        Err(erro) => format!("inconclusiva ({erro:#})"),
    }
}

pub(crate) fn verificacao(resultado: &anyhow::Result<()>) -> String {
    descrever(resultado, |()| "estado solicitado observado".to_owned())
}
