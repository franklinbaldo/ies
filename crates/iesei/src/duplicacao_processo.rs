//! Duplicação seletiva no banco descartável do anti-IES.
use crate::{instalacao::Instalacao, processos};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Oferecido {
    pub id: String,
    pub numero: String,
    pub tipo: String,
}

/// Lista, em ordem estável, os documentos internos com revisão disponível.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
) -> rusqlite::Result<Vec<Oferecido>> {
    let mut consulta = banco.prepare(
        "SELECT d.id_documento, d.numero, d.tipo FROM documento_simulado d
         WHERE d.origem=?1 AND d.cenario=?2 AND d.id_procedimento=?3
           AND EXISTS (SELECT 1 FROM documento_revisao r
                       WHERE r.origem=d.origem AND r.cenario=d.cenario
                         AND r.id_documento=d.id_documento)
           AND NOT EXISTS (SELECT 1 FROM documento_cancelamento c
                           WHERE c.origem=d.origem AND c.cenario=d.cenario
                             AND c.id_documento=d.id_documento)
         ORDER BY d.id_documento",
    )?;
    consulta
        .query_map(params![instalacao.url_base(), cenario, processo], |r| {
            Ok(Oferecido {
                id: r.get(0)?,
                numero: r.get(1)?,
                tipo: r.get(2)?,
            })
        })?
        .collect()
}

pub struct Pedido<'a> {
    pub origem: &'a str,
    pub unidade: &'a str,
    pub documento: &'a str,
    pub oferecidos: &'a [Oferecido],
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroDuplicacao {
    Sqlite(#[from] rusqlite::Error),
    EstadoDoProcesso(#[from] processos::ErroProcessos),
    OfertaAlterada,
    ProcessoNaoAberto,
}

fn seguinte(numero: i64) -> rusqlite::Result<i64> {
    numero.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)
}

/// Cria o novo processo e uma revisão inicial do documento escolhido.
///
/// # Errors
/// Recusa uma oferta desatualizada e origem fechada na unidade ativa.
/// Qualquer falha desfaz os registros da cópia juntos.
pub fn duplicar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pedido: Pedido<'_>,
) -> Result<String, ErroDuplicacao> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let origem = instalacao.url_base();
    let processo = processos::ler(&tx, instalacao, cenario, pedido.origem)?
        .filter(|proc| proc.pode_incluir_documento(pedido.unidade))
        .ok_or(ErroDuplicacao::ProcessoNaoAberto)?;
    let atuais = oferta(&tx, instalacao, cenario, pedido.origem)?;
    if atuais != pedido.oferecidos || !atuais.iter().any(|doc| doc.id == pedido.documento) {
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
    let id_documento = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(MAX(CAST(id_documento AS INTEGER), CAST(numero AS INTEGER))) AS limite
            FROM documento_simulado WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(1000000 + id_documento) FROM sim_documento WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(8000000000000 + id) FROM externo_documento WHERE origem=?1 AND cenario=?2
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?;
    let numero_documento = format!("{:07}", seguinte(id_documento)?);
    let id_documento = id_documento.to_string();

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
    let inseridos = tx.execute(
        "INSERT INTO documento_simulado
         (origem, cenario, id_documento, id_procedimento, numero_processo, numero, tipo)
         SELECT origem, cenario, ?5, ?6, ?7, ?8, tipo FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4",
        params![
            origem,
            cenario,
            processo.id,
            pedido.documento,
            id_documento,
            novo_processo,
            nup,
            numero_documento,
        ],
    )?;
    let revisoes = tx.execute(
        "INSERT INTO documento_revisao
         (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
         SELECT origem, cenario, ?4, 1, usuario, unidade, modificacao, html_corpo
         FROM documento_revisao WHERE origem=?1 AND cenario=?2 AND id_documento=?3
         ORDER BY versao DESC LIMIT 1",
        params![origem, cenario, pedido.documento, id_documento],
    )?;
    if inseridos != 1 || revisoes != 1 {
        return Err(ErroDuplicacao::OfertaAlterada);
    }
    tx.commit()?;
    Ok(novo_processo)
}
