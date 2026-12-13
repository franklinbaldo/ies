//! Duplicação de múltiplos documentos selecionados no mesmo processo.
use super::{ErroDuplicacao, Oferecido, oferta, seguinte};
use crate::{instalacao::Instalacao, processos};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use std::collections::BTreeSet;

pub struct PedidoVarios<'a> {
    pub origem: &'a str,
    pub unidade: &'a str,
    pub documentos: &'a [&'a str],
    pub oferecidos: &'a [Oferecido],
}

/// Cria o novo processo e copia a revisão atual de todos os documentos selecionados.
///
/// # Errors
/// Recusa seleção vazia, duplicada, oferta desatualizada ou origem fechada.
pub fn duplicar_varios(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pedido: PedidoVarios<'_>,
) -> Result<String, ErroDuplicacao> {
    if pedido.documentos.is_empty() {
        return Err(ErroDuplicacao::OfertaAlterada);
    }
    let distintos: BTreeSet<_> = pedido.documentos.iter().copied().collect();
    if distintos.len() != pedido.documentos.len() {
        return Err(ErroDuplicacao::OfertaAlterada);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let origem = instalacao.url_base();
    let processo = processos::ler(&tx, instalacao, cenario, pedido.origem)?
        .filter(|proc| proc.pode_incluir_documento(pedido.unidade))
        .ok_or(ErroDuplicacao::ProcessoNaoAberto)?;
    let atuais = oferta(&tx, instalacao, cenario, pedido.origem)?;
    if atuais != pedido.oferecidos
        || !pedido
            .documentos
            .iter()
            .all(|doc_id| atuais.iter().any(|doc| doc.id == *doc_id))
    {
        return Err(ErroDuplicacao::OfertaAlterada);
    }

    let novo_processo = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(CAST(id_procedimento AS INTEGER)) AS limite
            FROM sim_processo WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(CAST(id_procedimento AS INTEGER))
            FROM processo_excluido WHERE origem=?1 AND cenario=?2
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?
    .to_string();
    let sequencia = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(CAST(substr(nup, 7, 6) AS INTEGER)) AS limite FROM sim_processo
            WHERE origem=?1 AND cenario=?2 AND nup LIKE '99999.______/%'
            UNION ALL
            SELECT MAX(CAST(substr(nup, 7, 6) AS INTEGER)) FROM processo_excluido
            WHERE origem=?1 AND cenario=?2 AND nup LIKE '99999.______/%'
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?;
    if sequencia > 999_999 {
        return Err(rusqlite::Error::InvalidQuery.into());
    }
    let nup = format!("99999.{sequencia:06}/2026-00");
    let base_documento = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(MAX(CAST(id_documento AS INTEGER), CAST(numero AS INTEGER))) AS limite
            FROM documento_simulado WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(1000000 + id_documento) FROM sim_documento WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(8000000000000 + id) FROM externo_documento WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(MAX(CAST(id_documento AS INTEGER), CAST(numero AS INTEGER)))
            FROM documento_excluido WHERE origem=?1 AND cenario=?2
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?;

    tx.execute(
        "INSERT INTO sim_processo (origem, cenario, id_procedimento, nup, unidade)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![origem, cenario, novo_processo, nup, pedido.unidade],
    )?;
    tx.execute(
        "INSERT INTO processo_simulado (origem, cenario, id_procedimento)
         VALUES (?1, ?2, ?3)",
        params![origem, cenario, novo_processo],
    )?;
    tx.execute(
        "INSERT INTO processo_abertura (origem, cenario, id_procedimento, posicao, unidade)
         VALUES (?1, ?2, ?3, 0, ?4)",
        params![origem, cenario, novo_processo, pedido.unidade],
    )?;

    for (idx, doc_id) in pedido.documentos.iter().enumerate() {
        let passo = i64::try_from(idx * 2).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let id_num = base_documento
            .checked_add(passo)
            .ok_or(rusqlite::Error::InvalidQuery)?;
        let num_doc = format!("{:07}", seguinte(id_num)?);
        let novo_id_doc = id_num.to_string();
        let inseridos = tx.execute(
            "INSERT INTO documento_simulado
             (origem, cenario, id_documento, id_procedimento, numero_processo, numero, tipo)
             SELECT origem, cenario, ?5, ?6, ?7, ?8, tipo FROM documento_simulado
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4",
            params![
                origem,
                cenario,
                processo.id,
                doc_id,
                novo_id_doc,
                novo_processo,
                nup,
                num_doc,
            ],
        )?;
        let revisoes = tx.execute(
            "INSERT INTO documento_revisao
             (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
             SELECT origem, cenario, ?4, 1, usuario, unidade, modificacao, html_corpo
             FROM documento_revisao WHERE origem=?1 AND cenario=?2 AND id_documento=?3
             ORDER BY versao DESC LIMIT 1",
            params![origem, cenario, doc_id, novo_id_doc],
        )?;
        if inseridos != 1 || revisoes != 1 {
            return Err(ErroDuplicacao::OfertaAlterada);
        }
    }
    tx.commit()?;
    Ok(novo_processo)
}
