//! Observações de documentos gerados por órgão e data de geração.
use crate::pesquisa_avancada::Escopo;
use crate::pesquisa_documento::{
    ErroPesquisaDocumento, LinhaPaginada, PaginaObservada, inteiro, validar_pagina,
};
use crate::pesquisa_processo::chave_orgaos;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub orgaos: &'a [&'a str],
    pub q: &'a str,
    pub de: &'a str,
    pub ate: &'a str,
}

/// Registra um zero observado para a combinação integral dos critérios.
///
/// # Errors
/// Recusa órgãos inválidos e filtros vazios e propaga falhas do SQLite.
pub fn guardar_zero(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<()> {
    if escopo.cenario.is_empty()
        || [criterios.q, criterios.de, criterios.ate]
            .iter()
            .any(|valor| valor.trim().is_empty() || valor.chars().any(char::is_control))
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let inseridos = banco.execute(
        "INSERT INTO pesquisa_avancada_documental_zero
              (origem, cenario, unidade, orgaos, q, data_inicio, data_fim)
          SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7
          WHERE NOT EXISTS (
              SELECT 1 FROM pesquisa_avancada_documental_pagina
              WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4
                AND q=?5 AND data_inicio=?6 AND data_fim=?7 AND restringe=1
          )
          ON CONFLICT DO NOTHING",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.q,
            criterios.de,
            criterios.ate,
        ],
    )?;
    if inseridos == 0 && !tem_zero(banco, escopo, criterios)? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
}

/// Consulta se os controles da pesquisa documental foram observados no escopo.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn oferece(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM pesquisa_avancada_documental_zero
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 UNION ALL
          SELECT 1 FROM pesquisa_avancada_documental_pagina
          WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str()
        ],
        |linha| linha.get(0),
    )
}

/// Recupera apenas um zero registrado para os mesmos critérios.
///
/// # Errors
/// Propaga órgãos inválidos e falhas do SQLite.
pub fn tem_zero(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM pesquisa_avancada_documental_zero
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND q=?5
            AND data_inicio=?6 AND data_fim=?7)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.q,
            criterios.de,
            criterios.ate,
        ],
        |linha| linha.get(0),
    )
}

/// Guarda uma página observada, inclusive uma faixa com linhas ausentes.
///
/// # Errors
/// Recusa uma página inconsistente ou um zero conflitante e propaga falhas do SQLite.
pub fn guardar_pagina(
    banco: &mut Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
    restringe: bool,
    pagina: &PaginaObservada,
) -> Result<(), ErroPesquisaDocumento> {
    if !validar_pagina(pagina) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let tx = banco.transaction()?;
    if restringe && tem_zero(&tx, escopo, criterios)? {
        return Err(ErroPesquisaDocumento::CoorteContraditoria);
    }
    let chave = tx.query_row(
        "INSERT INTO pesquisa_avancada_documental_pagina
           (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, pagina)
         DO UPDATE SET inicio=excluded.inicio, fim=excluded.fim, total=excluded.total
         RETURNING chave",
        params![
            escopo.instalacao.url_base(), escopo.cenario, escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?, restringe, criterios.q, criterios.de, criterios.ate,
            pagina.pagina, inteiro(pagina.inicio)?, inteiro(pagina.fim)?, inteiro(pagina.total_declarado)?,
        ],
        |linha| linha.get::<_, i64>(0),
    )?;
    tx.execute(
        "DELETE FROM pesquisa_avancada_documental_linha WHERE chave=?1",
        [chave],
    )?;
    for (posicao, linha) in pagina.linhas.iter().enumerate() {
        tx.execute(
            "INSERT INTO pesquisa_avancada_documental_linha
               (chave, posicao, id_documento, rotulo, unidade_linha, data_documento, id_anexo)
             SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7
          WHERE NOT EXISTS (
              SELECT 1 FROM pesquisa_avancada_documental_pagina
              WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4
                AND q=?5 AND data_inicio=?6 AND data_fim=?7 AND restringe=1
          )",
            params![
                chave,
                i64::try_from(posicao).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?,
                linha.id_documento,
                linha.rotulo,
                linha.unidade,
                linha.inclusao,
                linha.id_anexo,
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Recupera somente o deslocamento registrado para a combinação completa.
///
/// # Errors
/// Propaga falhas do SQLite ou metadados inconsistentes.
pub fn consultar_pagina(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
    restringe: bool,
    deslocamento: u64,
) -> Result<Option<PaginaObservada>, ErroPesquisaDocumento> {
    let inicio = deslocamento
        .checked_add(1)
        .ok_or(ErroPesquisaDocumento::EntradaInvalida)?;
    let cabecalho = banco
        .query_row(
            "SELECT chave, pagina, fim, total FROM pesquisa_avancada_documental_pagina
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND restringe=?5
            AND q=?6 AND data_inicio=?7 AND data_fim=?8 AND inicio=?9",
            params![
                escopo.instalacao.url_base(),
                escopo.cenario,
                escopo.unidade.as_str(),
                chave_orgaos(criterios.orgaos)?,
                restringe,
                criterios.q,
                criterios.de,
                criterios.ate,
                inteiro(inicio)?,
            ],
            |linha| {
                Ok((
                    linha.get::<_, i64>(0)?,
                    linha.get(1)?,
                    linha.get::<_, i64>(2)?,
                    linha.get::<_, i64>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((chave, pagina, fim, total)) = cabecalho else {
        return Ok(None);
    };
    if restringe && tem_zero(banco, escopo, criterios)? {
        return Err(ErroPesquisaDocumento::CoorteContraditoria);
    }
    let mut consulta = banco.prepare(
        "SELECT id_documento, rotulo, unidade_linha, data_documento, id_anexo
           FROM pesquisa_avancada_documental_linha WHERE chave=?1 ORDER BY posicao",
    )?;
    let linhas = consulta
        .query_map([chave], |linha| {
            Ok(LinhaPaginada {
                id_documento: linha.get(0)?,
                rotulo: linha.get(1)?,
                unidade: linha.get(2)?,
                inclusao: linha.get(3)?,
                id_anexo: linha.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let pagina = PaginaObservada {
        pagina,
        inicio,
        fim: u64::try_from(fim).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?,
        total_declarado: u64::try_from(total)
            .map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?,
        linhas,
    };
    if !validar_pagina(&pagina) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    Ok(Some(pagina))
}
