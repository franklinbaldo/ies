//! Resultado negativo explicitamente observado no cenário de busca documental.
//! Ausência de linha não comprova ausência de documentos no SEI real.
use crate::instalacao::Instalacao;
use crate::observacao::UnidadeExibida;
use rusqlite::{Connection, OptionalExtension, params};

pub mod contato;
mod unico;
pub use unico::{DestinoDocumento, registrar_nome_externo_unico};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resultado {
    SemResultado,
}

/// Estado da observação da coorte completa, independente da página pedida.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coorte {
    Redirecionada(DestinoDocumento),
    Positiva,
    Vazia,
    Desconhecida,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroPesquisaDocumento {
    Sqlite(#[from] rusqlite::Error),
    EntradaInvalida,
    CoorteContraditoria,
}

/// Critérios literais da coorte documental; vazio significa filtro omitido.
#[derive(Clone, Copy)]
pub struct Criterios<'a> {
    pub termo: &'a str,
    pub q: &'a str,
    pub numero_proprio: &'a str,
    pub nome_na_arvore: &'a str,
    pub tipo_documental: &'a str,
    pub descricao: &'a str,
    pub observacao: &'a str,
}

fn valido(cenario: &str, criterios: Criterios<'_>) -> bool {
    let Criterios {
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        tipo_documental,
        descricao,
        observacao,
    } = criterios;
    if !matches!(tipo_documental, "ambos" | "gerados" | "externos")
        || cenario.is_empty()
        || (termo.is_empty()
            && q.is_empty()
            && numero_proprio.is_empty()
            && nome_na_arvore.is_empty()
            && descricao.is_empty()
            && observacao.is_empty())
        || nome_na_arvore.encode_utf16().count() > 50
        || descricao.encode_utf16().count() > 250
        || observacao.encode_utf16().count() > 250
    {
        return false;
    }
    [
        termo,
        q,
        numero_proprio,
        nome_na_arvore,
        descricao,
        observacao,
    ]
    .into_iter()
    .all(|filtro| {
        (filtro.is_empty() || !filtro.trim().is_empty()) && !filtro.chars().any(char::is_control)
    })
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
    } = criterios;
    if !valido(cenario, criterios) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    banco.execute(
        "INSERT INTO pesquisa_documento_sem_resultado
         (origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
         ON CONFLICT(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao) DO NOTHING",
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
        ],
    )?;
    Ok(())
}

/// Consulta legada de resultado negativo. `None` não distingue coorte positiva
/// de desconhecida; para essa distinção, use [`coorte`].
///
/// # Errors
/// Propaga erro SQL e recusa contexto inválido ou observações contraditórias.
pub fn consultar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> Result<Option<Resultado>, ErroPesquisaDocumento> {
    Ok(
        (coorte(banco, instalacao, cenario, unidade, criterios)? == Coorte::Vazia)
            .then_some(Resultado::SemResultado),
    )
}

/// Distingue redirecionamento, zero, página positiva e ausência de observação.
///
/// # Errors
/// Propaga erro SQL e recusa contexto inválido ou observações contraditórias.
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
    } = criterios;
    if !valido(cenario, criterios) {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let (negativo, positivo, documento, processo) = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_documento_sem_resultado
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND q=?5 AND numero_proprio=?6 AND nome_na_arvore=?7 AND tipo_documental=?8 AND descricao=?9 AND observacao=?10),
         EXISTS(SELECT 1 FROM pesquisa_documento_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND q=?5 AND numero_proprio=?6 AND nome_na_arvore=?7 AND tipo_documental=?8 AND descricao=?9 AND observacao=?10),
         unico.id_documento, unico.id_procedimento
         FROM (SELECT 1)
         LEFT JOIN pesquisa_documento_nome_externo_unico AS unico
           ON unico.origem=?1 AND unico.cenario=?2 AND unico.unidade=?3 AND unico.nome_na_arvore=?7
           AND ?4='' AND ?5='' AND ?6='' AND ?8='externos' AND ?9='' AND ?10=''",
        params![instalacao.url_base(), cenario, unidade.as_str(), termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao],
        |linha| Ok((
            linha.get::<_, bool>(0)?, linha.get::<_, bool>(1)?,
            linha.get::<_, Option<String>>(2)?, linha.get::<_, Option<String>>(3)?,
        )),
    )?;
    match (negativo, positivo, documento, processo) {
        (false, false, Some(id_documento), Some(id_procedimento)) => {
            let destino = DestinoDocumento {
                id_documento,
                id_procedimento,
            };
            if !destino.valido() {
                return Err(ErroPesquisaDocumento::EntradaInvalida);
            }
            Ok(Coorte::Redirecionada(destino))
        }
        (true, false, None, None) => Ok(Coorte::Vazia),
        (false, true, None, None) => Ok(Coorte::Positiva),
        (false, false, None, None) => Ok(Coorte::Desconhecida),
        _ => Err(ErroPesquisaDocumento::CoorteContraditoria),
    }
}
#[cfg(test)]
#[path = "pesquisa_documento/testes_coorte.rs"]
mod tests;

/// Um documento da página observada. A identidade e o conteúdo vivem em
/// `documento_simulado`; aqui ficam somente os dados da listagem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinhaPaginada {
    pub id_documento: String,
    pub rotulo: String,
    pub unidade: Option<String>,
    /// Valor do metadado de data. A coorte de geração imprime o rótulo "Data:".
    pub inclusao: Option<String>,
    pub id_anexo: Option<String>,
}

/// A faixa vem da barra da resposta; pode conter menos linhas que a faixa.
/// Uma página não registrada é desconhecida, nunca vazia por inferência.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaginaObservada {
    pub pagina: u32,
    pub inicio: u64,
    pub fim: u64,
    pub total_declarado: u64,
    pub linhas: Vec<LinhaPaginada>,
}

pub(crate) fn validar_pagina(pagina: &PaginaObservada) -> bool {
    use std::collections::HashSet;
    let mut ids = HashSet::new();
    pagina.pagina > 0
        && pagina.inicio > 0
        && pagina.fim >= pagina.inicio
        && pagina.total_declarado >= pagina.fim
        && u64::try_from(pagina.linhas.len()).is_ok_and(|n| n <= pagina.fim - pagina.inicio + 1)
        && pagina.linhas.iter().all(|linha| {
            !linha.id_documento.is_empty()
                && linha.id_documento.bytes().all(|b| b.is_ascii_digit())
                && !linha.rotulo.trim().is_empty()
                && ids.insert(linha.id_documento.as_str())
                && linha
                    .id_anexo
                    .as_ref()
                    .is_none_or(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        })
}

pub(crate) fn inteiro(numero: u64) -> Result<i64, ErroPesquisaDocumento> {
    i64::try_from(numero).map_err(|_| ErroPesquisaDocumento::EntradaInvalida)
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
        "INSERT INTO pesquisa_documento_pagina
         (origem, cenario, unidade, termo, pagina, inicio, fim, total, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
         ON CONFLICT(origem, cenario, unidade, termo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao, pagina)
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
        ],
    )?;
    tx.execute(
        "DELETE FROM pesquisa_documento_pagina_linha
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11",
        params![origem, cenario, unidade.as_str(), termo, numero, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao],
    )?;
    for (indice, linha) in pagina.linhas.iter().enumerate() {
        tx.execute(
            "INSERT INTO pesquisa_documento_pagina_linha
             (origem, cenario, unidade, termo, pagina, posicao,
              id_documento, rotulo, unidade_linha, inclusao, id_anexo, q, numero_proprio, nome_na_arvore, tipo_documental, descricao, observacao)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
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
    } = criterios;
    if !valido(cenario, criterios) || numero == 0 {
        return Err(ErroPesquisaDocumento::EntradaInvalida);
    }
    let origem = instalacao.url_base();
    let dados: Option<(i64, i64, i64)> = banco
        .query_row(
            "SELECT inicio, fim, total FROM pesquisa_documento_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11",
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
            ],
            |linha| Ok((linha.get(0)?, linha.get(1)?, linha.get(2)?)),
        )
        .optional()?;
    let Some((inicio, fim, total)) = dados else {
        return Ok(None);
    };
    let mut consulta = banco.prepare(
        "SELECT id_documento, rotulo, unidade_linha, inclusao, id_anexo
         FROM pesquisa_documento_pagina_linha
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND pagina=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11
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
            "SELECT pagina FROM pesquisa_documento_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 AND inicio=?5 AND q=?6 AND numero_proprio=?7 AND nome_na_arvore=?8 AND tipo_documental=?9 AND descricao=?10 AND observacao=?11",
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
