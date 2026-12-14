//! Interessados, destinatários, assuntos e remetente persistidos para documentos simulados.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemCadastro {
    pub id: String,
    pub rotulo: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ParticipantesDocumento {
    pub interessados: Vec<ItemCadastro>,
    pub destinatarios: Vec<ItemCadastro>,
    pub assuntos: Vec<ItemCadastro>,
    pub remetente: Option<ItemCadastro>,
}

fn validar_natureza(natureza: char) -> rusqlite::Result<&'static str> {
    match natureza {
        'I' => Ok("I"),
        'E' => Ok("E"),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

fn ler_papel(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    nat: &str,
    id_documento: i64,
    papel: &str,
) -> rusqlite::Result<Vec<ItemCadastro>> {
    let mut stmt = banco.prepare(
        "SELECT id_item, rotulo FROM sim_documento_item
         WHERE origem=?1 AND cenario=?2 AND natureza=?3 AND id_documento=?4 AND papel=?5
         ORDER BY posicao",
    )?;
    stmt.query_map(
        params![origem.url_base(), cenario, nat, id_documento, papel],
        |r| {
            Ok(ItemCadastro {
                id: r.get(0)?,
                rotulo: r.get(1)?,
            })
        },
    )?
    .collect()
}

fn gravar_papel(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    nat: &str,
    id_documento: i64,
    papel: &str,
    itens: &[ItemCadastro],
) -> rusqlite::Result<()> {
    banco.execute(
        "DELETE FROM sim_documento_item
         WHERE origem=?1 AND cenario=?2 AND natureza=?3 AND id_documento=?4 AND papel=?5",
        params![origem.url_base(), cenario, nat, id_documento, papel],
    )?;
    for (posicao, item) in itens.iter().enumerate() {
        if item.id.trim().is_empty() || item.rotulo.trim().is_empty() {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let pos = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
        banco.execute(
            "INSERT INTO sim_documento_item
             (origem, cenario, natureza, id_documento, papel, posicao, id_item, rotulo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                origem.url_base(),
                cenario,
                nat,
                id_documento,
                papel,
                pos,
                item.id,
                item.rotulo,
            ],
        )?;
    }
    Ok(())
}

/// Lê os participantes e assuntos persistidos do documento simulado.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    natureza: char,
    id_documento: i64,
) -> rusqlite::Result<ParticipantesDocumento> {
    let nat = validar_natureza(natureza)?;
    let interessados = ler_papel(banco, origem, cenario, nat, id_documento, "interessado")?;
    let destinatarios = ler_papel(banco, origem, cenario, nat, id_documento, "destinatario")?;
    let assuntos = ler_papel(banco, origem, cenario, nat, id_documento, "assunto")?;
    let remetente = banco
        .query_row(
            "SELECT id_remetente, rotulo FROM sim_documento_remetente
             WHERE origem=?1 AND cenario=?2 AND natureza=?3 AND id_documento=?4",
            params![origem.url_base(), cenario, nat, id_documento],
            |r| {
                Ok(ItemCadastro {
                    id: r.get(0)?,
                    rotulo: r.get(1)?,
                })
            },
        )
        .optional()?;
    Ok(ParticipantesDocumento {
        interessados,
        destinatarios,
        assuntos,
        remetente,
    })
}

/// Persiste interessados, destinatários, assuntos e remetente do documento simulado.
///
/// # Errors
/// Propaga falhas SQLite ou recusa itens com identidade ou rótulo vazio.
pub fn gravar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    natureza: char,
    id_documento: i64,
    dados: &ParticipantesDocumento,
) -> rusqlite::Result<()> {
    let nat = validar_natureza(natureza)?;
    gravar_papel(
        banco,
        origem,
        cenario,
        nat,
        id_documento,
        "interessado",
        &dados.interessados,
    )?;
    gravar_papel(
        banco,
        origem,
        cenario,
        nat,
        id_documento,
        "destinatario",
        &dados.destinatarios,
    )?;
    gravar_papel(
        banco,
        origem,
        cenario,
        nat,
        id_documento,
        "assunto",
        &dados.assuntos,
    )?;
    banco.execute(
        "DELETE FROM sim_documento_remetente
         WHERE origem=?1 AND cenario=?2 AND natureza=?3 AND id_documento=?4",
        params![origem.url_base(), cenario, nat, id_documento],
    )?;
    if let Some(rem) = &dados.remetente {
        if rem.id.trim().is_empty() || rem.rotulo.trim().is_empty() {
            return Err(rusqlite::Error::InvalidQuery);
        }
        banco.execute(
            "INSERT INTO sim_documento_remetente
             (origem, cenario, natureza, id_documento, id_remetente, rotulo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                origem.url_base(),
                cenario,
                nat,
                id_documento,
                rem.id,
                rem.rotulo
            ],
        )?;
    }
    Ok(())
}
