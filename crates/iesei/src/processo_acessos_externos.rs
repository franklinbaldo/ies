//! Disponibilizações externas publicadas por processo e unidade na bancada.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};
use std::collections::HashSet;

pub mod liberacao;

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub destinatario: String,
    pub email: String,
    pub unidade_que_liberou: String,
    pub liberada_em: String,
    pub validade: String,
    pub visualizacao: String,
    pub cancelada_em: String,
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

/// Substitui atomicamente a lista observada, inclusive quando vazia.
///
/// # Errors
/// Recusa um escopo inválido, um processo ausente, IDs inválidos ou falhas SQLite.
pub fn guardar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    itens: &[Item],
) -> rusqlite::Result<()> {
    let mut ids = HashSet::new();
    if cenario.is_empty()
        || unidade.trim().is_empty()
        || !decimal(processo)
        || itens
            .iter()
            .any(|item| !decimal(&item.id) || !ids.insert(item.id.as_str()))
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, processo, unidade];
    let tx = banco.transaction()?;
    if !tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM sim_processo
          WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)",
        params![origem, cenario, processo],
        |linha| linha.get::<_, bool>(0),
    )? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.execute(
        "INSERT OR IGNORE INTO sim_processo_acesso_externo
         (origem, cenario, id_procedimento, unidade) VALUES (?1,?2,?3,?4)",
        escopo,
    )?;
    tx.execute(
        "DELETE FROM sim_processo_acesso_externo_item
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        escopo,
    )?;
    for (posicao, item) in itens.iter().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_processo_acesso_externo_item
             (origem, cenario, id_procedimento, unidade, posicao, id_acesso, destinatario, email,
              unidade_que_liberou, liberada_em, validade, visualizacao, cancelada_em)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                origem,
                cenario,
                processo,
                unidade,
                posicao,
                item.id,
                item.destinatario,
                item.email,
                item.unidade_que_liberou,
                item.liberada_em,
                item.validade,
                item.visualizacao,
                item.cancelada_em
            ],
        )?;
    }
    tx.commit()
}

/// Lê a lista completa da unidade. A ausência da observação é distinta de zero itens.
///
/// # Errors
/// Propaga falhas de leitura do banco.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
) -> rusqlite::Result<Option<Vec<Item>>> {
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, processo, unidade];
    if !banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM sim_processo_acesso_externo
          WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4)",
        escopo,
        |linha| linha.get::<_, bool>(0),
    )? {
        return Ok(None);
    }
    banco
        .prepare(
            "SELECT id_acesso, destinatario, email, unidade_que_liberou, liberada_em,
                validade, visualizacao, cancelada_em
         FROM sim_processo_acesso_externo_item
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         ORDER BY posicao",
        )?
        .query_map(escopo, |linha| {
            Ok(Item {
                id: linha.get(0)?,
                destinatario: linha.get(1)?,
                email: linha.get(2)?,
                unidade_que_liberou: linha.get(3)?,
                liberada_em: linha.get(4)?,
                validade: linha.get(5)?,
                visualizacao: linha.get(6)?,
                cancelada_em: linha.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map(Some)
}

/// Cancela uma disponibilização ativa na unidade com uma única atualização.
///
/// # Errors
/// Propaga falhas SQLite. Um acesso ausente ou já cancelado retorna falso.
pub fn cancelar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    acesso: &str,
) -> rusqlite::Result<bool> {
    let alteradas = banco.execute(
        "UPDATE sim_processo_acesso_externo_item
         SET cancelada_em = strftime('%d/%m/%Y %H:%M', 'now')
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3
           AND unidade=?4 AND id_acesso=?5 AND cancelada_em=''",
        params![instalacao.url_base(), cenario, processo, unidade, acesso],
    )?;
    Ok(alteradas == 1)
}
