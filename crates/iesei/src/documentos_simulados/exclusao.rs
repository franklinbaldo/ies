//! Exclusão de documento interno e suas próprias revisões na bancada.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// Confere a posse e a oferta pelo mesmo identificador publicado na árvore.
///
/// # Errors
/// Propaga falhas de leitura do SQLite.
pub fn oferecida(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> rusqlite::Result<bool> {
    let fk: bool = banco.pragma_query_value(None, "foreign_keys", |linha| linha.get(0))?;
    if !fk {
        return Ok(false);
    }
    match super::conferir_abertura(banco, instalacao, cenario, processo) {
        Ok(()) => {}
        Err(super::ErroDocumentosSimulados::Sqlite(erro)) => return Err(erro),
        Err(_) => return Ok(false),
    }
    banco.query_row(
        "SELECT EXISTS (
           SELECT 1 FROM documento_simulado d
           JOIN sim_documento s ON s.origem=d.origem AND s.cenario=d.cenario
             AND s.id_procedimento=d.id_procedimento AND CAST(s.id_documento AS TEXT)=d.id_documento
           JOIN sim_processo p ON p.origem=d.origem AND p.cenario=d.cenario
             AND p.id_procedimento=d.id_procedimento
           WHERE d.origem=?1 AND d.cenario=?2 AND d.id_procedimento=?3 AND d.id_documento=?4
             AND NOT EXISTS (SELECT 1 FROM documento_editor
                 WHERE origem=d.origem AND cenario=d.cenario AND id_documento=d.id_documento
                   AND assinaturas>0)
             AND NOT EXISTS (SELECT 1 FROM documento_cancelamento
                 WHERE origem=d.origem AND cenario=d.cenario AND id_documento=d.id_documento)
             AND NOT EXISTS (SELECT 1 FROM ciencia_documental
                 WHERE origem=d.origem AND cenario=d.cenario AND id_documento=d.id_documento)
             AND NOT EXISTS (SELECT 1 FROM ciencia_documental_lista_invisivel
                 WHERE origem=d.origem AND cenario=d.cenario AND id_documento=d.id_documento)
             AND NOT EXISTS (SELECT 1 FROM sim_documento_movido
                 WHERE origem=d.origem AND cenario=d.cenario AND id_documento=d.id_documento)
             AND NOT EXISTS (SELECT 1 FROM sim_bloco_item
                 WHERE origem=d.origem AND cenario=d.cenario AND processo=p.nup AND documento=d.numero)
             AND NOT EXISTS (SELECT 1 FROM sim_publicacao_documento
                 WHERE origem=d.origem AND cenario=d.cenario AND processo=d.id_procedimento
                   AND documento=d.id_documento
                   AND (agendamento IS NOT NULL OR id_serie_relacionada IS NOT NULL))
             AND NOT EXISTS (SELECT 1 FROM pesquisa_avancada_documental_linha l
                 JOIN pesquisa_avancada_documental_pagina t ON t.chave=l.chave
                 WHERE t.origem=d.origem AND t.cenario=d.cenario AND l.id_documento=d.id_documento)
         )",
        params![instalacao.url_base(), cenario, processo, documento],
        |linha| linha.get(0),
    )
}

/// Reconfere a elegibilidade e remove as duas identidades e suas revisões.
///
/// # Errors
/// Uma falha SQLite desfaz o conjunto, inclusive se outro registro referenciar
/// o documento. A sequência da tabela de documentos segue monotônica.
pub fn aplicar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
) -> rusqlite::Result<bool> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    if !oferecida(&tx, instalacao, cenario, processo, documento)? {
        return Ok(false);
    }
    let origem = instalacao.url_base();
    for tabela in [
        "versao_inacessivel",
        "documento_editor",
        "documento_revisao",
    ] {
        tx.execute(
            &format!("DELETE FROM {tabela} WHERE origem=?1 AND cenario=?2 AND id_documento=?3"),
            params![origem, cenario, documento],
        )?;
    }
    tx.execute(
        "DELETE FROM sim_publicacao_documento
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
           AND agendamento IS NULL AND id_serie_relacionada IS NULL",
        params![origem, cenario, processo, documento],
    )?;
    let identidade = tx.execute(
        "DELETE FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4",
        params![origem, cenario, processo, documento],
    )?;
    let cadastro = tx.execute(
        "DELETE FROM sim_documento
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND CAST(id_documento AS TEXT)=?4",
        params![origem, cenario, processo, documento],
    )?;
    if identidade != 1 || cadastro != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.commit()?;
    Ok(true)
}
