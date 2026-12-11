//! Conferência estrutural do ZIP e conferência nominal na exportação seletiva.
use std::collections::BTreeSet;
use std::io::{self, Read, Seek, SeekFrom};
use zip::ZipArchive;

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroZip {
    ZipInvalido,
    SelecaoZipDivergente,
    ZipExpandidoAcimaDoLimite,
}

fn numero_nominal(nome: &str) -> Option<&str> {
    let (base, extensao) = nome.rsplit_once('.')?;
    if extensao.is_empty() || nome.contains(['/', '\\', '\0']) {
        return None;
    }
    if let Some(ordenado) = base.strip_prefix('[') {
        let (ordem, resto) = ordenado.split_once("]-")?;
        if ordem.is_empty() || !ordem.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let (numero, tipo) = resto.split_once('_')?;
        if tipo.is_empty() {
            return None;
        }
        Some(numero)
    } else {
        Some(base)
    }
}

pub(super) fn conferir<R: Read + Seek>(
    mut leitor: R,
    documentos: &[String],
    limite: u64,
) -> Result<(), ErroZip> {
    leitor
        .seek(SeekFrom::Start(0))
        .map_err(|_| ErroZip::ZipInvalido)?;
    let mut zip = ZipArchive::new(leitor).map_err(|_| ErroZip::ZipInvalido)?;
    if !documentos.is_empty() && (zip.has_duplicate_names() || zip.len() != documentos.len()) {
        return Err(ErroZip::SelecaoZipDivergente);
    }
    zip.validate_header_consistency()
        .map_err(|_| ErroZip::ZipInvalido)?;
    if documentos.is_empty() {
        return Ok(());
    }
    let mut pendentes: BTreeSet<_> = documentos.iter().map(String::as_str).collect();
    let mut restante = limite;
    for i in 0..zip.len() {
        let mut membro = zip.by_index(i).map_err(|_| ErroZip::ZipInvalido)?;
        let nome = membro.name().map_err(|_| ErroZip::ZipInvalido)?;
        if !membro.is_file() || !numero_nominal(nome.as_ref()).is_some_and(|n| pendentes.remove(n))
        {
            return Err(ErroZip::SelecaoZipDivergente);
        }
        let tamanho = membro.size();
        if tamanho > restante {
            return Err(ErroZip::ZipExpandidoAcimaDoLimite);
        }
        let lido = io::copy(
            &mut membro.by_ref().take(restante.saturating_add(1)),
            &mut io::sink(),
        )
        .map_err(|_| ErroZip::ZipInvalido)?;
        if lido > restante {
            return Err(ErroZip::ZipExpandidoAcimaDoLimite);
        }
        if lido != tamanho {
            return Err(ErroZip::ZipInvalido);
        }
        restante -= lido;
    }
    if !pendentes.is_empty() {
        return Err(ErroZip::SelecaoZipDivergente);
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod acervo;
