//! Coortes sintéticas documentais com contato ativo, sem inferência de resultados.
use super::{
    Coorte, ErroPesquisaDocumento, LinhaPaginada, PaginaObservada, inteiro, validar_pagina,
};
use crate::instalacao::Instalacao;
use crate::observacao::UnidadeExibida;
use rusqlite::{Connection, OptionalExtension, params};

/// A chave inclui o ID lexical e o conjunto canônico de papéis.
#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub termo: &'a str,
    pub q: &'a str,
    pub numero_proprio: &'a str,
    pub nome_na_arvore: &'a str,
    pub tipo_documental: &'a str,
    pub descricao: &'a str,
    pub observacao: &'a str,
    pub id_contato: &'a str,
    pub papel: &'a str,
}

fn valido(cenario: &str, c: Criterios<'_>) -> bool {
    !c.id_contato.trim().is_empty()
        && !c.id_contato.chars().any(char::is_control)
        && matches!(
            c.papel,
            "interessado"
                | "remetente"
                | "destinatario"
                | "interessado,remetente"
                | "interessado,destinatario"
                | "remetente,destinatario"
                | "interessado,remetente,destinatario"
        )
        && super::valido(
            cenario,
            super::Criterios {
                termo: if c.termo.is_empty() {
                    c.id_contato
                } else {
                    c.termo
                },
                q: c.q,
                numero_proprio: c.numero_proprio,
                nome_na_arvore: c.nome_na_arvore,
                tipo_documental: c.tipo_documental,
                descricao: c.descricao,
                observacao: c.observacao,
            },
        )
}

/// Registra somente uma busca cuja resposta negativa foi observada no cenário.
///
/// # Errors
/// Retorna a causa SQLite ou a invalidez do termo/contexto.
pub fn registrar_sem_resultado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> Result<(), ErroPesquisaDocumento> {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
        id_contato,
        papel,
    } = criterios;
    if !valido(cenario, criterios) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    banco.execute(
        "INSERT INTO pesquisa_documento_contato_sem_resultado
         (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel) DO NOTHING",
        params![
            instalacao.url_base(),
            cenario,
            unidade.as_str(),
            termo,
            q,
            numero_proprio,
            nome_na_arvore,
            tipo_documental,
            descricao,
            observacao,
            id_contato,
            papel,
        ],
    )?;
    Ok(())
}

/// Distingue coorte positiva, zero explícito e ausência, sem redirecionamento.
///
/// # Errors
/// Recusa critério inválido ou observações contraditórias.
pub fn coorte(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> Result<Coorte, ErroPesquisaDocumento> {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
        id_contato,
        papel,
    } = criterios;
    if !valido(cenario, criterios) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let (negativo, positivo) = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_documento_contato_sem_resultado
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND q=?5 AND numero_proprio=?6 AND nome_na_arvore=?7 AND tipo_documental=?8 AND descricao=?9 AND observacao=?10 AND id_contato=?11 AND papel=?12),
         EXISTS(SELECT 1 FROM pesquisa_documento_contato_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND q=?5 AND numero_proprio=?6 AND nome_na_arvore=?7 AND tipo_documental=?8 AND descricao=?9 AND observacao=?10 AND id_contato=?11 AND papel=?12)",
        params![instalacao.url_base(), cenario, unidade.as_str(), termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel],
        |linha| Ok((linha.get::<_, bool>(0)?, linha.get::<_, bool>(1)?)),
    )?;
    match (negativo, positivo) {
        (true, false) => Ok(Coorte::Vazia),
        (false, true) => Ok(Coorte::Positiva),
        (false, false) => Ok(Coorte::Desconhecida),
        (true, true) => Err(ErroPesquisaDocumento::CoorteContraditoria),
    }
}

/// Persiste a página e suas linhas como uma observação substituível, atômica
/// e idempotente, sem materializar documentos novos.
///
/// # Errors
/// Recusa faixa/linhas inconsistentes e propaga a causa SQLite.
pub fn registrar_pagina(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    pagina: &PaginaObservada,
) -> Result<(), ErroPesquisaDocumento> {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
        id_contato,
        papel,
    } = criterios;
    if !valido(cenario, criterios) || !validar_pagina(pagina) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let origem = instalacao.url_base();
    let numero = i64::from(pagina.pagina);
    let inicio = inteiro(pagina.inicio)?;
    let fim = inteiro(pagina.fim)?;
    let total = inteiro(pagina.total_declarado)?;
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO pesquisa_documento_contato_pagina
         (origem, cenario, unidade, termo, pagina, inicio, fim, total, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
         ON CONFLICT(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel, pagina)
         DO UPDATE SET inicio=excluded.inicio, fim=excluded.fim, total=excluded.total",
        params![
            origem,
            cenario,
            unidade.as_str(),
            termo,
            numero,
            inicio,
            fim,
            total,
            q,
            numero_proprio,
            nome_na_arvore,
            tipo_documental,
            descricao,
            observacao,
            id_contato,
            papel,
        ],
    )?;
    tx.execute(
        "DELETE FROM pesquisa_documento_contato_pagina_linha
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11 AND id_contato=?12 AND papel=?13",
        params![origem, cenario, unidade.as_str(), termo, numero, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel],
    )?;
    for (indice, linha) in pagina.linhas.iter().enumerate() {
        tx.execute(
            "INSERT INTO pesquisa_documento_contato_pagina_linha
             (origem, cenario, unidade, termo, pagina, posicao,
              id_documento, rotulo, unidade_linha, inclusao, id_anexo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, id_contato, papel)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            params![
                origem,
                cenario,
                unidade.as_str(),
                termo,
                numero,
                i64::try_from(indice).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?,
                linha.id_documento,
                linha.rotulo,
                linha.unidade,
                linha.inclusao,
                linha.id_anexo,
                q,
                numero_proprio,
                nome_na_arvore,
                tipo_documental,
                descricao,
                observacao,
                id_contato,
                papel,
            ],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Recupera apenas a página explicitamente registrada neste cenário.
///
/// # Errors
/// Propaga falha SQLite e recusa números armazenados inconsistentes.
pub fn consultar_pagina(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    numero: u32,
) -> Result<Option<PaginaObservada>, ErroPesquisaDocumento> {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
        id_contato,
        papel,
    } = criterios;
    if !valido(cenario, criterios) || numero == 0 {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let origem = instalacao.url_base();
    let dados: Option<(i64, i64, i64)> = banco
        .query_row(
            "SELECT inicio, fim, total FROM pesquisa_documento_contato_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11 AND id_contato=?12 AND papel=?13",
            params![
                origem,
                cenario,
                unidade.as_str(),
                termo,
                i64::from(numero),
                q,
                numero_proprio,
                nome_na_arvore,
                tipo_documental,
                descricao,
                observacao,
                id_contato,
                papel,
            ],
            |linha| Ok((linha.get(0)?, linha.get(1)?, linha.get(2)?)),
        )
        .optional()?;
    let Some((inicio, fim, total)) = dados else {
        return Ok(None);
    };
    let mut consulta = banco.prepare(
        "SELECT id_documento, rotulo, unidade_linha, inclusao, id_anexo
         FROM pesquisa_documento_contato_pagina_linha
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11 AND id_contato=?12 AND papel=?13
         ORDER BY posicao",
    )?;
    let registros = consulta.query_map(
        params![
            origem,
            cenario,
            unidade.as_str(),
            termo,
            i64::from(numero),
            q,
            numero_proprio,
            nome_na_arvore,
            tipo_documental,
            descricao,
            observacao,
            id_contato,
            papel,
        ],
        |r| {
            Ok(LinhaPaginada {
                id_documento: r.get(0)?,
                rotulo: r.get(1)?,
                unidade: r.get(2)?,
                inclusao: r.get(3)?,
                id_anexo: r.get(4)?,
            })
        },
    )?;
    let linhas = registros.collect::<rusqlite::Result<Vec<_>>>()?;
    let pagina = PaginaObservada {
        pagina: numero,
        inicio: u64::try_from(inicio).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?,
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

/// Resolve o deslocamento publicado pelo formulário (`hdnInicio`).
/// Não adivinha uma página se ela não foi armazenada.
///
/// # Errors
/// Propaga falha SQLite e deslocamento fora da capacidade do banco.
pub fn consultar_por_inicio(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    deslocamento: u64,
) -> Result<Option<PaginaObservada>, ErroPesquisaDocumento> {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
        id_contato,
        papel,
    } = criterios;
    if !valido(cenario, criterios) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let inicio = inteiro(
        deslocamento
            .checked_add(1)
            .ok_or(ErroPesquisaDocumento::EntradaInvalida)?,
    )?;
    let numero: Option<i64> = banco
        .query_row(
            "SELECT pagina FROM pesquisa_documento_contato_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND inicio=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11 AND id_contato=?12 AND papel=?13",
            params![
                instalacao.url_base(),
                cenario,
                unidade.as_str(),
                termo,
                inicio,
                q,
                numero_proprio,
                nome_na_arvore,
                tipo_documental,
                descricao,
                observacao,
                id_contato,
                papel,
            ],
            |r| r.get(0),
        )
        .optional()?;
    numero
        .map(|n| {
            let n = u32::try_from(n).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)?;
            consultar_pagina(banco, instalacao, cenario, unidade, criterios, n)?
                .ok_or(ErroPesquisaDocumento::EntradaInvalida)
        })
        .transpose()
}
