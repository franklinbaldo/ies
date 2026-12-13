//! Favoritos (Modelos / Protocolos Modelo) registrados para a unidade no SQLite do anti-IES.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FavoritoSimulado {
    pub id: String,
    pub protocolo: String,
    pub tipo: String,
    pub usuario: String,
    pub data: String,
    pub descricao: String,
    pub grupo: String,
}

/// Registra ou substitui um favorito simulado na unidade.
///
/// # Errors
/// Propaga falha SQLite.
pub fn registrar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    item: &FavoritoSimulado,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT OR REPLACE INTO sim_favorito
         (origem, cenario, unidade, id_favorito, protocolo, tipo, usuario, data, descricao, grupo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            instalacao.url_base(),
            cenario,
            unidade,
            item.id,
            item.protocolo,
            item.tipo,
            item.usuario,
            item.data,
            item.descricao,
            item.grupo,
        ],
    )?;
    Ok(())
}

/// Lista todos os favoritos simulados da unidade ordenados numericamente por ID descendente.
///
/// # Errors
/// Propaga falha SQLite.
pub fn listar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Vec<FavoritoSimulado>> {
    let mut stmt = banco.prepare(
        "SELECT id_favorito, protocolo, tipo, usuario, data, descricao, grupo
         FROM sim_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3
         ORDER BY CAST(id_favorito AS INTEGER) DESC, id_favorito DESC",
    )?;
    let linhas = stmt.query_map(params![instalacao.url_base(), cenario, unidade], |linha| {
        Ok(FavoritoSimulado {
            id: linha.get(0)?,
            protocolo: linha.get(1)?,
            tipo: linha.get(2)?,
            usuario: linha.get(3)?,
            data: linha.get(4)?,
            descricao: linha.get(5)?,
            grupo: linha.get(6)?,
        })
    })?;
    linhas.collect()
}
