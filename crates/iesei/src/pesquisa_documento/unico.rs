//! A resposta de documento único guarda somente as identidades observadas.
use super::ErroPesquisaDocumento;
use crate::pesquisa_avancada::Escopo;
use rusqlite::{Connection, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestinoDocumento {
    pub id_documento: String,
    pub id_procedimento: String,
}

impl DestinoDocumento {
    pub(super) fn valido(&self) -> bool {
        [&self.id_documento, &self.id_procedimento]
            .iter()
            .all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    }
}

/// Registra o destino observado da busca inicial por nome em documentos externos.
///
/// # Errors
/// Recusa contexto e identidades inválidos ou um destino divergente na mesma chave.
pub fn registrar_nome_externo_unico(
    banco: &Connection,
    escopo: Escopo<'_>,
    nome: &str,
    destino: &DestinoDocumento,
) -> Result<(), ErroPesquisaDocumento> {
    if escopo.cenario.is_empty()
        || nome.trim().is_empty()
        || nome.encode_utf16().count() > 50
        || nome.chars().any(char::is_control)
        || !destino.valido()
    {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let gravados = banco.execute(
        "INSERT INTO pesquisa_documento_nome_externo_unico
              (origem, cenario, unidade, nome_na_arvore, id_documento, id_procedimento)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(origem, cenario, unidade, nome_na_arvore) DO UPDATE
             SET id_documento=excluded.id_documento
             WHERE id_documento=excluded.id_documento AND id_procedimento=excluded.id_procedimento",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            nome,
            destino.id_documento,
            destino.id_procedimento,
        ],
    )?;
    if gravados != 1 {
        return Err(ErroPesquisaDocumento::CoorteContraditoria);
    }
    Ok(())
}
