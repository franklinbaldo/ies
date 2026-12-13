use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

/// Lista os `id_procedimento` registrados para `nup` no cenário.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ids_por_nup(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    nup: &str,
) -> rusqlite::Result<Vec<String>> {
    let mut consulta = banco.prepare(
        "SELECT id_procedimento FROM sim_processo
         WHERE origem=?1 AND cenario=?2 AND nup=?3 ORDER BY id_procedimento",
    )?;
    let linhas = consulta.query_map(params![instalacao.url_base(), cenario, nup], |r| r.get(0))?;
    linhas.collect()
}
