//! Conclusão do processo na unidade da sessão, no banco do anti-IES.
//!
//! Observado nas cassettes (docs/como-o-sei-funciona/conclusao-do-processo.md):
//! concluir fecha o andamento só na unidade da sessão; as outras unidades
//! continuam abertas. O efeito é a linha de `processo_abertura` da unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroConclusao {
    Sqlite(#[from] rusqlite::Error),
    /// O processo não está aberto na unidade: não há o que concluir.
    NaoAbertoNaUnidade,
}

/// Retira `unidade` de `aberto_em`, uma vez.
///
/// # Errors
/// `NaoAbertoNaUnidade` sem escrita, ou o erro SQLite.
pub fn concluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<(), ErroConclusao> {
    let removidas = banco.execute(
        "DELETE FROM processo_abertura
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![instalacao.url_base(), cenario, id, unidade],
    )?;
    if removidas == 0 {
        return Err(ErroConclusao::NaoAbertoNaUnidade);
    }
    Ok(())
}
