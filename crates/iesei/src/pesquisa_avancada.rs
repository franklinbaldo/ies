//! Observações da pesquisa por unidade geradora, assunto ou restrição por órgão em processos.
use crate::instalacao::Instalacao;
use crate::observacao::UnidadeExibida;
use crate::pesquisa_processo::{Pagina, chave_orgaos};
use rusqlite::{Connection, OptionalExtension, params};

fn inteiro_sql<T>(numero: T) -> rusqlite::Result<i64>
where
    i64: TryFrom<T>,
{
    i64::try_from(numero).map_err(|_| rusqlite::Error::InvalidQuery)
}

#[derive(Clone, Copy)]
pub struct Escopo<'a> {
    pub instalacao: &'a Instalacao,
    pub cenario: &'a str,
    pub unidade: &'a UnidadeExibida,
}

#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub orgaos: &'a [&'a str],
    pub unidade_geradora: &'a str,
    pub assunto: &'a str,
    pub de: &'a str,
    pub ate: &'a str,
    pub restringe_orgao: bool,
}

#[derive(Clone, Copy)]
pub enum Seletor {
    Unidade,
    Assunto,
}

impl Seletor {
    fn chave(self) -> &'static str {
        match self {
            Self::Unidade => "unidade",
            Self::Assunto => "assunto",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Sugestao {
    pub id: String,
    pub rotulo: String,
}

/// Guarda uma página íntegra, inclusive zero quando a resposta o declarou.
///
/// # Errors
/// Recusa faixa, contagem ou identidade inconsistente e propaga falhas SQLite.
pub fn guardar_pagina(
    banco: &mut Connection,
    escopo: Escopo<'_>,
    filtros: Criterios<'_>,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    let orgaos = chave_orgaos(filtros.orgaos)?;
    if pagina.inicio == 0 || pagina.fim > pagina.total {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let quantidade = if pagina.total == 0 {
        0
    } else {
        pagina
            .fim
            .checked_sub(pagina.inicio)
            .ok_or(rusqlite::Error::InvalidQuery)?
            + 1
    };
    if usize::try_from(quantidade).ok() != Some(pagina.ids.len()) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = banco.transaction()?;
    let chave = tx.query_row(
        "INSERT INTO pesquisa_avancada_pagina
           (origem, cenario, unidade, orgaos, unidade_geradora, assunto,
            data_inicio, data_fim, restringe_orgao, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13) RETURNING chave",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            orgaos,
            filtros.unidade_geradora,
            filtros.assunto,
            filtros.de,
            filtros.ate,
            filtros.restringe_orgao,
            pagina.numero,
            inteiro_sql(pagina.inicio)?,
            inteiro_sql(pagina.fim)?,
            inteiro_sql(pagina.total)?,
        ],
        |r| r.get::<_, i64>(0),
    )?;
    for (posicao, id) in pagina.ids.iter().enumerate() {
        if crate::documentos_simulados::ler_processo(&tx, escopo.instalacao, escopo.cenario, id)?
            .is_none()
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "INSERT INTO pesquisa_avancada_linha (chave, posicao, id_procedimento)
             VALUES (?1, ?2, ?3)",
            params![chave, inteiro_sql(posicao)?, id],
        )?;
    }
    tx.commit()
}

/// Consulta o deslocamento da combinação observada, com zero explícito em uma página.
///
/// # Errors
/// Recusa totais divergentes entre páginas da mesma coorte e propaga
/// falhas SQLite ou critérios inválidos.
pub fn consultar_pagina(
    banco: &Connection,
    escopo: Escopo<'_>,
    filtros: Criterios<'_>,
    deslocamento: u64,
) -> rusqlite::Result<Option<Pagina>> {
    let inicio = deslocamento
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    let orgaos = chave_orgaos(filtros.orgaos)?;
    let cabecalho = banco
        .query_row(
            "SELECT chave, pagina, fim, total,
                EXISTS(SELECT 1 FROM pesquisa_avancada_pagina AS outra
                 WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4
                   AND unidade_geradora=?5 AND assunto=?6 AND data_inicio=?7 AND data_fim=?8
                   AND restringe_orgao=?9 AND outra.total <> atual.total)
             FROM pesquisa_avancada_pagina AS atual
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4
           AND unidade_geradora=?5 AND assunto=?6 AND data_inicio=?7 AND data_fim=?8
           AND restringe_orgao=?9 AND inicio=?10",
            params![
                escopo.instalacao.url_base(),
                escopo.cenario,
                escopo.unidade.as_str(),
                orgaos,
                filtros.unidade_geradora,
                filtros.assunto,
                filtros.de,
                filtros.ate,
                filtros.restringe_orgao,
                inteiro_sql(inicio)?,
            ],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, bool>(4)?,
                ))
            },
        )
        .optional()?;
    let Some((chave, numero, fim, total, contraditoria)) = cabecalho else {
        return Ok(None);
    };
    if contraditoria {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut consulta = banco.prepare(
        "SELECT id_procedimento FROM pesquisa_avancada_linha WHERE chave=?1 ORDER BY posicao",
    )?;
    let ids = consulta
        .query_map([chave], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Some(Pagina {
        numero,
        inicio,
        fim: u64::try_from(fim).map_err(|_| rusqlite::Error::InvalidQuery)?,
        total: u64::try_from(total).map_err(|_| rusqlite::Error::InvalidQuery)?,
        ids,
    }))
}

/// Guarda, na ordem original, as sugestões de um autocomplete observado.
///
/// # Errors
/// Recusa sugestões vazias ou repetidas e propaga falha SQLite.
pub fn guardar_sugestoes(
    banco: &mut Connection,
    escopo: Escopo<'_>,
    seletor: Seletor,
    orgaos: &str,
    termo: &str,
    sugestoes: &[Sugestao],
) -> rusqlite::Result<()> {
    if sugestoes.is_empty()
        || sugestoes.iter().any(|item| {
            [&item.id, &item.rotulo]
                .iter()
                .any(|valor| valor.trim().is_empty() || valor.chars().any(char::is_control))
        })
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = banco.transaction()?;
    for (posicao, item) in sugestoes.iter().enumerate() {
        tx.execute(
            "INSERT INTO pesquisa_avancada_sugestao
               (origem, cenario, unidade, campo, orgaos_ajax, termo, posicao, id, rotulo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                escopo.instalacao.url_base(),
                escopo.cenario,
                escopo.unidade.as_str(),
                seletor.chave(),
                orgaos,
                termo,
                inteiro_sql(posicao)?,
                item.id,
                item.rotulo,
            ],
        )?;
    }
    tx.commit()
}

/// Recupera os itens observados para esse termo e contexto.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn sugestoes(
    banco: &Connection,
    escopo: Escopo<'_>,
    seletor: Seletor,
    orgaos: &str,
    termo: &str,
) -> rusqlite::Result<Vec<Sugestao>> {
    let mut consulta = banco.prepare(
        "SELECT id, rotulo FROM pesquisa_avancada_sugestao
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND campo=?4 AND orgaos_ajax=?5 AND termo=?6
         ORDER BY posicao",
    )?;
    consulta
        .query_map(
            params![
                escopo.instalacao.url_base(),
                escopo.cenario,
                escopo.unidade.as_str(),
                seletor.chave(),
                orgaos,
                termo,
            ],
            |r| {
                Ok(Sugestao {
                    id: r.get(0)?,
                    rotulo: r.get(1)?,
                })
            },
        )?
        .collect()
}

/// Indica se o formulário tem evidência para publicar o seletor neste cenário.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn oferece(banco: &Connection, escopo: Escopo<'_>, seletor: Seletor) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_avancada_sugestao
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND campo=?4)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            seletor.chave()
        ],
        |r| r.get(0),
    )
}

/// Indica se uma observação processual confirma a caixa no formulário do escopo.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn oferece_restricao(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_avancada_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND restringe_orgao=1)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str()
        ],
        |r| r.get(0),
    )
}
