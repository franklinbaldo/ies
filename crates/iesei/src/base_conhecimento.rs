//! Resultados observados da Base de Conhecimento por instalação e cenário.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct BaseConhecimento {
    pub unidade: String,
    pub consultas: Vec<Consulta>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Consulta {
    pub termo: String,
    pub total: u32,
    pub resultados: Vec<Artigo>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Artigo {
    pub id: u64,
    pub titulo: String,
    pub texto: Option<String>,
}

/// Guarda a projeção saneada de um caso de leitura.
///
/// # Errors
/// Propaga falhas de codificação e SQLite.
pub fn guardar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    base: &BaseConhecimento,
) -> rusqlite::Result<()> {
    let observacao = serde_json::to_string(base)
        .map_err(|erro| rusqlite::Error::ToSqlConversionFailure(Box::new(erro)))?;
    banco.execute(
        "INSERT INTO sim_base_conhecimento (origem, cenario, observacao) VALUES (?1, ?2, ?3)
         ON CONFLICT (origem, cenario) DO UPDATE SET observacao=excluded.observacao",
        params![instalacao.url_base(), cenario, observacao],
    )?;
    Ok(())
}

/// Lê a projeção guardada para o cenário e a instalação.
///
/// # Errors
/// Propaga falhas de SQLite e dados que não correspondem ao modelo.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<Option<BaseConhecimento>> {
    banco
        .query_row(
            "SELECT observacao FROM sim_base_conhecimento WHERE origem=?1 AND cenario=?2",
            params![instalacao.url_base(), cenario],
            |linha| {
                let observacao: String = linha.get(0)?;
                serde_json::from_str(&observacao).map_err(|erro| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(erro),
                    )
                })
            },
        )
        .optional()
}
