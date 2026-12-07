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
    pub restringe: bool,
    pub descricao: &'a str,
    pub observacao: &'a str,
}

fn criterios_validos(cenario: &str, filtros: Criterios<'_>) -> bool {
    let textos = [filtros.q, filtros.descricao, filtros.observacao];
    !cenario.is_empty()
        && textos.iter().all(|texto| {
            texto.is_empty() || (!texto.trim().is_empty() && !texto.chars().any(char::is_control))
        })
        && [filtros.de, filtros.ate]
            .iter()
            .all(|data| !data.trim().is_empty() && !data.chars().any(char::is_control))
        && [filtros.descricao, filtros.observacao]
            .iter()
            .all(|texto| texto.encode_utf16().count() <= 250)
}
/// Registra um zero observado para a combinação integral dos critérios.
///
/// # Errors
/// Recusa órgãos inválidos e períodos vazios e propaga falhas do SQLite.
pub fn guardar_zero(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<()> {
    if !criterios_validos(escopo.cenario, criterios) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let inseridos = banco.execute(
        "INSERT INTO pesquisa_avancada_documental_zero
              (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao)
          SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10
          WHERE NOT EXISTS (
              SELECT 1 FROM pesquisa_avancada_documental_pagina
              WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4
                AND restringe=?5 AND q=?6 AND data_inicio=?7 AND data_fim=?8 AND descricao=?9 AND observacao=?10
          )
          ON CONFLICT DO NOTHING",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.restringe,
            criterios.q,
            criterios.de,
            criterios.ate,
            criterios.descricao,
            criterios.observacao,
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
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND restringe=?5
            AND q=?6 AND data_inicio=?7 AND data_fim=?8 AND descricao=?9 AND observacao=?10)",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.restringe,
            criterios.q,
            criterios.de,
            criterios.ate,
            criterios.descricao,
            criterios.observacao,
        ],
        |linha| linha.get(0),
    )
}

/// Verifica se toda a coorte tem um único total ou nenhuma página registrada.
/// Mantém a leitura bruta das páginas disponível para diagnóstico.
/// # Errors
/// Propaga órgãos inválidos e falhas do SQLite.
pub fn coorte_consistente(
    banco: &Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
) -> rusqlite::Result<bool> {
    let totais: i64 = banco.query_row(
        "SELECT COUNT(DISTINCT total) FROM pesquisa_avancada_documental_pagina
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND restringe=?5
            AND q=?6 AND data_inicio=?7 AND data_fim=?8 AND descricao=?9 AND observacao=?10",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?,
            criterios.restringe,
            criterios.q,
            criterios.de,
            criterios.ate,
            criterios.descricao,
            criterios.observacao,
        ],
        |linha| linha.get(0),
    )?;
    Ok(totais == 0 || (totais == 1 && !tem_zero(banco, escopo, criterios)?))
}

/// Guarda uma página observada, inclusive uma faixa com linhas ausentes.
///
/// # Errors
/// Recusa uma página inconsistente ou um zero conflitante e propaga falhas do SQLite.
pub fn guardar_pagina(
    banco: &mut Connection,
    escopo: Escopo<'_>,
    criterios: Criterios<'_>,
    pagina: &PaginaObservada,
) -> Result<(), ErroPesquisaDocumento> {
    if !criterios_validos(escopo.cenario, criterios) || !validar_pagina(pagina) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let tx = banco.transaction()?;
    if tem_zero(&tx, escopo, criterios)? {
        return Err(ErroPesquisaDocumento::CoorteContraditoria);
    }
    let chave = tx.query_row(
        "INSERT INTO pesquisa_avancada_documental_pagina
           (origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
         ON CONFLICT(origem, cenario, unidade, orgaos, restringe, q, data_inicio, data_fim, descricao, observacao, pagina)
         DO UPDATE SET inicio=excluded.inicio, fim=excluded.fim, total=excluded.total
         RETURNING chave",
        params![
            escopo.instalacao.url_base(), escopo.cenario, escopo.unidade.as_str(),
            chave_orgaos(criterios.orgaos)?, criterios.restringe, criterios.q, criterios.de, criterios.ate, criterios.descricao, criterios.observacao,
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
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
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
    deslocamento: u64,
) -> Result<Option<PaginaObservada>, ErroPesquisaDocumento> {
    let inicio = deslocamento
        .checked_add(1)
        .ok_or(ErroPesquisaDocumento::EntradaInvalida)?;
    let cabecalho = banco
        .query_row(
            "SELECT chave, pagina, fim, total FROM pesquisa_avancada_documental_pagina
          WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND orgaos=?4 AND restringe=?5
            AND q=?6 AND data_inicio=?7 AND data_fim=?8 AND descricao=?9 AND observacao=?10 AND inicio=?11",
            params![
                escopo.instalacao.url_base(),
                escopo.cenario,
                escopo.unidade.as_str(),
                chave_orgaos(criterios.orgaos)?,
                criterios.restringe,
                criterios.q,
                criterios.de,
                criterios.ate,
                criterios.descricao,
                criterios.observacao,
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
    if tem_zero(banco, escopo, criterios)? {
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
