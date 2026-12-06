//! Projeção da lista integral de destinos, separada do autocomplete.
use crate::grupos_envio::Escopo;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

#[derive(Debug, PartialEq, Eq)]
pub struct Unidade {
    pub id: String,
    pub sigla: String,
    pub descricao: String,
    pub orgao: String,
}

/// Registra uma lista observada, inclusive quando vazia.
///
/// # Errors
/// Propaga erros SQLite e reverte a lista inteira se alguma linha for recusada.
pub fn semear(
    banco: &Connection,
    escopo: Escopo<'_>,
    unidades: &[Unidade],
) -> rusqlite::Result<()> {
    let origem = escopo.instalacao.url_base();
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT INTO sim_lupa_unidade_lista VALUES (?1, ?2, ?3)",
        params![origem, escopo.cenario, escopo.unidade],
    )?;
    for (posicao, unidade) in unidades.iter().enumerate() {
        let posicao = i64::try_from(posicao)
            .map_err(|erro| rusqlite::Error::ToSqlConversionFailure(Box::new(erro)))?;
        tx.execute(
            "INSERT INTO sim_lupa_unidade VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                origem,
                escopo.cenario,
                escopo.unidade,
                unidade.id,
                unidade.sigla,
                unidade.descricao,
                unidade.orgao,
                posicao,
            ],
        )?;
    }
    tx.commit()
}

/// Indica se o cenário registra uma lista integral.
///
/// # Errors
/// Propaga erros SQLite.
pub fn publicada(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_lupa_unidade_lista
         WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade],
        |linha| linha.get(0),
    )
}

/// Lê as unidades na ordem observada. Uma lista ausente retorna `None`.
///
/// # Errors
/// Propaga erros SQLite.
pub fn listar(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<Option<Vec<Unidade>>> {
    if !publicada(banco, escopo)? {
        return Ok(None);
    }
    banco
        .prepare(
            "SELECT id, sigla, descricao, orgao FROM sim_lupa_unidade
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY posicao",
        )?
        .query_map(
            params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade],
            |linha| {
                Ok(Unidade {
                    id: linha.get(0)?,
                    sigla: linha.get(1)?,
                    descricao: linha.get(2)?,
                    orgao: linha.get(3)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map(Some)
}
