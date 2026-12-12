//! Nível de acesso e hipótese legal persistidos para documentos simulados (#1725).
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NivelSimulado {
    pub nivel: u8,
    pub hipotese_id: Option<String>,
    pub hipotese_nome: Option<String>,
}

/// Persiste o nível de acesso (`0` público ou `1` restrito) de um documento simulado.
///
/// # Errors
/// Retorna erro de entrada inválida para combinações inconsistentes ou propaga a causa SQLite.
pub fn gravar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    natureza: char,
    id_documento: i64,
    nivel: u8,
    hipotese: Option<(&str, &str)>,
) -> rusqlite::Result<()> {
    let nat = match natureza {
        'I' => "I",
        'E' => "E",
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    let (hipotese_id, hipotese_nome) = match (nivel, hipotese) {
        (0, None) => (None, None),
        (1, Some((id, nome))) if !id.is_empty() && !nome.is_empty() => (Some(id), Some(nome)),
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    banco.execute(
        "INSERT INTO sim_documento_nivel
         (origem, cenario, natureza, id_documento, nivel, hipotese_id, hipotese_nome)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(origem, cenario, natureza, id_documento)
         DO UPDATE SET nivel=excluded.nivel,
                       hipotese_id=excluded.hipotese_id,
                       hipotese_nome=excluded.hipotese_nome",
        params![
            origem.url_base(),
            cenario,
            nat,
            id_documento,
            nivel,
            hipotese_id,
            hipotese_nome
        ],
    )?;
    Ok(())
}

/// Lê o nível de acesso persistido para o documento simulado.
///
/// # Errors
/// Propaga a falha original do SQLite.
pub fn ler(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    natureza: char,
    id_documento: i64,
) -> rusqlite::Result<Option<NivelSimulado>> {
    let nat = match natureza {
        'I' => "I",
        'E' => "E",
        _ => return Err(rusqlite::Error::InvalidQuery),
    };
    banco
        .query_row(
            "SELECT nivel, hipotese_id, hipotese_nome FROM sim_documento_nivel
             WHERE origem=?1 AND cenario=?2 AND natureza=?3 AND id_documento=?4",
            params![origem.url_base(), cenario, nat, id_documento],
            |r| {
                Ok(NivelSimulado {
                    nivel: r.get(0)?,
                    hipotese_id: r.get(1)?,
                    hipotese_nome: r.get(2)?,
                })
            },
        )
        .optional()
}
