//! Zero observado para documentos gerados, restritos por órgão e data de geração.
use crate::pesquisa_avancada::Escopo;
use crate::pesquisa_processo::chave_orgaos;
use rusqlite::{Connection, params};

#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub orgaos: &'a [&'a str],
    pub q: &'a str,
    pub de: &'a str,
    pub ate: &'a str,
}

/// Registra um zero observado para a combinação integral dos critérios.
///
/// # Errors
/// Recusa órgãos inválidos e filtros vazios e propaga falhas do SQLite.
pub fn guardar_zero(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<()> {
    if escopo.cenario.is_empty()
        || [criterios.q, criterios.de, criterios.ate]
            .iter()
            .any(|valor| valor.trim().is_empty() || valor.chars().any(char::is_control))
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    banco.execute(
        "INSERT INTO pesquisa_avancada_documental_zero
              (origem, cenario, unidade, orgaos, q, data_inicio, data_fim)
          VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
          ON CONFLICT DO NOTHING",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.q,
            criterios.de,
            criterios.ate,
        ],
    )?;
    Ok(())
}

/// Consulta se os controles da pesquisa documental foram observados no escopo.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn oferece(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM pesquisa_avancada_documental_zero
          WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str()
        ],
        |linha| linha.get(0),
    )
}

/// Recupera apenas um zero registrado para os mesmos critérios.
///
/// # Errors
/// Propaga órgãos inválidos e falhas do SQLite.
pub fn tem_zero(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM pesquisa_avancada_documental_zero
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND q=?5
            AND data_inicio=?6 AND data_fim=?7)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.q,
            criterios.de,
            criterios.ate,
        ],
        |linha| linha.get(0),
    )
}
