//! Projeção da lista integral de destinos, separada do autocomplete.
use crate::grupos_envio::Escopo;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forma {
    UnB,
    Go,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Unidade {
    pub id: String,
    pub sigla: String,
    pub descricao: String,
    pub orgao: String,
}

pub struct Lista {
    pub forma: Forma,
    pub unidades: Vec<Unidade>,
}

/// Registra uma lista observada, inclusive quando vazia.
///
/// # Errors
/// Propaga erros SQLite e reverte a lista inteira se alguma linha for recusada.
pub fn semear(
    banco: &Connection,
    escopo: Escopo<'_>,
    forma: Forma,
    unidades: &[Unidade],
) -> rusqlite::Result<()> {
    let origem = escopo.instalacao.url_base();
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT INTO sim_lupa_unidade_lista VALUES (?1, ?2, ?3, ?4)",
        params![origem, escopo.cenario, escopo.unidade, forma == Forma::Go],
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

/// Lê a forma da lista. Uma lista ausente retorna `None`.
///
/// # Errors
/// Propaga erros SQLite.
pub fn forma(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<Option<Forma>> {
    banco
        .query_row(
            "SELECT paginada FROM sim_lupa_unidade_lista
         WHERE origem=?1 AND cenario=?2 AND unidade=?3",
            params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade],
            |linha| Ok(if linha.get(0)? { Forma::Go } else { Forma::UnB }),
        )
        .optional()
}

/// Lê as unidades na ordem observada. Uma lista ausente retorna `None`.
///
/// # Errors
/// Propaga erros SQLite.
pub fn listar(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<Option<Lista>> {
    let Some(forma) = forma(banco, escopo)? else {
        return Ok(None);
    };
    let unidades = banco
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
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(Lista { forma, unidades }))
}
