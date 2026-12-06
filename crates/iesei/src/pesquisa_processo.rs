//! Tipos oferecidos e páginas observadas por critérios da pesquisa processual.
use crate::instalacao::Instalacao;
use crate::observacao::UnidadeExibida;
use rusqlite::{Connection, OptionalExtension, params};

/// ID e limites como publicados no formulário; vazio representa filtro omitido.
#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub tipo_id: &'a str,
    pub de: &'a str,
    pub ate: &'a str,
    pub id_contato: &'a str,
    pub papel: &'a str,
    pub descricao: &'a str,
    pub observacao: &'a str,
}

/// Registra uma opção do seletor de pesquisa, independente do resultado.
///
/// # Errors
/// Propaga falha SQLite.
pub fn registrar_tipo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    id: &str,
    nome: &str,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT INTO pesquisa_processo_tipo (origem, cenario, unidade, id_tipo, nome)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(origem, cenario, unidade, id_tipo) DO UPDATE SET nome=excluded.nome",
        params![instalacao.url_base(), cenario, unidade.as_str(), id, nome],
    )?;
    Ok(())
}

/// Opções conhecidas da pesquisa na unidade, sem inferir oferta pelo cadastro.
///
/// # Errors
/// Propaga falha SQLite.
pub fn tipos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
) -> rusqlite::Result<Vec<(String, String)>> {
    let mut consulta = banco.prepare(
        "SELECT id_tipo, nome FROM pesquisa_processo_tipo
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY id_tipo",
    )?;
    consulta
        .query_map(
            params![instalacao.url_base(), cenario, unidade.as_str()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?
        .collect()
}

/// Registra somente a observação negativa explícita do cenário.
///
/// # Errors
/// Propaga a falha SQLite (inclusive critérios inteiramente vazios).
pub fn registrar_sem_resultado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT INTO pesquisa_processo_pagina
         (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, 1, 0, 0)
         ON CONFLICT(origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, pagina)
         DO UPDATE SET total=excluded.total",
        params![
            instalacao.url_base(),
            cenario,
            unidade.as_str(),
            criterios.tipo_id,
            criterios.de,
            criterios.ate,
            criterios.id_contato,
            criterios.papel,
            criterios.descricao,
            criterios.observacao
        ],
    )?;
    Ok(())
}

/// Estado observado da chave completa, independentemente da página solicitada.
#[derive(Debug, PartialEq, Eq)]
pub enum Coorte {
    Desconhecida,
    Vazia,
    Positiva,
    Contraditoria,
}

/// Classifica a coorte sem apagar observações.
/// # Errors
/// Propaga a falha SQLite.
pub fn coorte(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> rusqlite::Result<Coorte> {
    let (zero, positiva): (bool, bool) = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_processo_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND pagina=1 AND total=0),
         EXISTS(SELECT 1 FROM pesquisa_processo_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND total>0)",
        params![
            instalacao.url_base(),
            cenario,
            unidade.as_str(),
            criterios.tipo_id,
            criterios.de,
            criterios.ate,
            criterios.id_contato,
            criterios.papel,
            criterios.descricao,
            criterios.observacao
        ],
        |linha| Ok((linha.get(0)?, linha.get(1)?)),
    )?;
    Ok(match (zero, positiva) {
        (false, false) => Coorte::Desconhecida,
        (true, false) => Coorte::Vazia,
        (false, true) => Coorte::Positiva,
        (true, true) => Coorte::Contraditoria,
    })
}

/// Faixa publicada e identidades das linhas efetivamente observadas.
#[derive(Debug, PartialEq, Eq)]
pub struct Pagina {
    pub numero: u32,
    pub inicio: u64,
    pub fim: u64,
    pub total: u64,
    pub ids: Vec<String>,
}

/// Persiste uma página positiva sem inventar processos ausentes da faixa.
///
/// # Errors
/// Propaga falhas SQLite e recusa faixa ou identidade inconsistente.
pub fn registrar_pagina(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    let quantidade = u64::try_from(pagina.ids.len()).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if pagina.total == 0
        || pagina.inicio == 0
        || pagina.fim < pagina.inicio
        || quantidade > pagina.fim - pagina.inicio + 1
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let inicio = i64::try_from(pagina.inicio).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let fim = i64::try_from(pagina.fim).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let total = i64::try_from(pagina.total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO pesquisa_processo_pagina
         (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            instalacao.url_base(),
            cenario,
            unidade.as_str(),
            criterios.tipo_id,
            criterios.de,
            criterios.ate,
            criterios.id_contato,
            criterios.papel,
            criterios.descricao,
            criterios.observacao,
            pagina.numero,
            inicio,
            fim,
            total
        ],
    )?;
    for (posicao, id) in pagina.ids.iter().enumerate() {
        if crate::documentos_simulados::ler_processo(&tx, instalacao, cenario, id)?.is_none() {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "INSERT INTO pesquisa_processo_pagina_linha
             (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, pagina, posicao, id_procedimento)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                instalacao.url_base(),
                cenario,
                unidade.as_str(),
                criterios.tipo_id,
                criterios.de,
                criterios.ate,
                criterios.id_contato,
                criterios.papel,
                criterios.descricao,
                criterios.observacao,
                pagina.numero,
                i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?,
                id
            ],
        )?;
    }
    tx.commit()
}

/// Recupera apenas a faixa positiva registrada para o deslocamento solicitado.
///
/// # Errors
/// Propaga a falha SQLite.
pub fn consultar_pagina(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    deslocamento: u64,
) -> rusqlite::Result<Option<Pagina>> {
    let inicio = deslocamento
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    let inicio_sql = i64::try_from(inicio).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let dados: Option<(u32, i64, i64)> = banco
        .query_row(
            "SELECT pagina, fim, total FROM pesquisa_processo_pagina
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
             AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND inicio=?11 AND total>0",
            params![
                instalacao.url_base(),
                cenario,
                unidade.as_str(),
                criterios.tipo_id,
                criterios.de,
                criterios.ate,
                criterios.id_contato,
                criterios.papel,
                criterios.descricao,
                criterios.observacao,
                inicio_sql
            ],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((numero, fim, total)) = dados else {
        return Ok(None);
    };
    let mut consulta = banco.prepare(
        "SELECT id_procedimento FROM pesquisa_processo_pagina_linha
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND pagina=?11 ORDER BY posicao",
    )?;
    let ids = consulta
        .query_map(
            params![
                instalacao.url_base(),
                cenario,
                unidade.as_str(),
                criterios.tipo_id,
                criterios.de,
                criterios.ate,
                criterios.id_contato,
                criterios.papel,
                criterios.descricao,
                criterios.observacao,
                numero
            ],
            |r| r.get(0),
        )?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(Some(Pagina {
        numero,
        inicio,
        fim: u64::try_from(fim).map_err(|_| rusqlite::Error::InvalidQuery)?,
        total: u64::try_from(total).map_err(|_| rusqlite::Error::InvalidQuery)?,
        ids,
    }))
}

#[cfg(test)]
mod tests;
