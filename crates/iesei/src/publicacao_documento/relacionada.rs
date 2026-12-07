//! Série destinada à publicação relacionada e vínculo com o documento criado.
use crate::cancelamento_documento::{Situacao, consultar};
use crate::documentos_simulados::{Documento, ErroDocumentosSimulados, criar_na_transacao};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

/// Registra uma publicação concluída que oferece criação relacionada.
///
/// # Errors
/// Propaga erro SQLite. Retorna falso quando a publicação ou série não existe.
pub fn registrar_oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    origem: &str,
    serie: &str,
) -> rusqlite::Result<bool> {
    let alterados = banco.execute(
        "UPDATE sim_publicacao_documento SET id_serie_relacionada=?5
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
           AND agendamento IS NULL AND id_serie_relacionada IS NULL
           AND EXISTS(SELECT 1 FROM sim_tipo
                      WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_serie=?5)
           AND EXISTS(SELECT 1 FROM documento_simulado
                      WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4)",
        params![instalacao.url_base(), cenario, processo, origem, serie],
    )?;
    Ok(alterados == 1)
}

/// Consulta a série publicada para este documento no processo.
///
/// # Errors
/// Propaga a falha SQLite.
pub fn serie_oferecida(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    origem: &str,
) -> rusqlite::Result<Option<String>> {
    banco
        .query_row(
            "SELECT id_serie_relacionada FROM sim_publicacao_documento
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
           AND id_serie_relacionada IS NOT NULL",
            params![instalacao.url_base(), cenario, processo, origem],
            |linha| linha.get(0),
        )
        .optional()
}

pub struct Cadastro<'a> {
    pub origem: &'a str,
    pub serie: &'a str,
    pub descricao: &'a str,
}

/// Cria o documento interno e persiste o vínculo na mesma transação.
///
/// # Errors
/// Propaga as falhas da criação, da validação ou da escrita SQLite.
pub fn criar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    cadastro: Cadastro<'_>,
) -> Result<Option<Documento>, ErroDocumentosSimulados> {
    let transacao = banco.unchecked_transaction()?;
    if serie_oferecida(&transacao, instalacao, cenario, processo, cadastro.origem)?.as_deref()
        != Some(cadastro.serie)
        || consultar(&transacao, instalacao, cenario, cadastro.origem, processo)?
            != Some(Situacao::Disponivel)
    {
        return Ok(None);
    }
    let documento = criar_na_transacao(
        &transacao,
        instalacao,
        cenario,
        processo,
        cadastro.serie,
        cadastro.descricao,
    )?;
    transacao.execute(
        "INSERT INTO sim_publicacao_relacionada (origem, cenario, processo, documento_origem, documento_novo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![instalacao.url_base(), cenario, processo, cadastro.origem, documento.id],
    )?;
    transacao.commit()?;
    Ok(Some(documento))
}
