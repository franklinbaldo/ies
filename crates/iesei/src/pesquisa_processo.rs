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

/// Critérios associados à seleção lexical efetivamente submetida.
#[derive(Clone, Copy)]
pub struct CriteriosComOrgaos<'a> {
    pub base: Criterios<'a>,
    pub orgaos: &'a [&'a str],
}

impl<'a> std::ops::Deref for CriteriosComOrgaos<'a> {
    type Target = Criterios<'a>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl<'a> Criterios<'a> {
    fn legado(self) -> CriteriosComOrgaos<'a> {
        CriteriosComOrgaos {
            base: self,
            orgaos: ORGAOS_LEGADOS,
        }
    }
}

/// Seleção padrão do anti-IES anterior à extensão.
pub const ORGAOS_LEGADOS: &[&str] = &["0"];

/// Chave JSON de conjunto lexical, sem dependência de ordem ou inteiros.
///
/// # Errors
/// Recusa seleção vazia, IDs vazios, repetidos ou com caracteres de controle.
pub fn chave_orgaos(ids: &[&str]) -> rusqlite::Result<String> {
    let conjunto: std::collections::BTreeSet<_> = ids.iter().copied().collect();
    if ids.is_empty()
        || conjunto.len() != ids.len()
        || ids
            .iter()
            .any(|id| id.is_empty() || id.chars().any(char::is_control))
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // Somente aspas e barra inversa exigem escape após recusar controles.
    let mut json = String::from("[");
    for (i, id) in conjunto.iter().enumerate() {
        if i != 0 {
            json.push(',');
        }
        json.push('"');
        for c in id.chars() {
            if matches!(c, '"' | '\\') {
                json.push('\\');
            }
            json.push(c);
        }
        json.push('"');
    }
    json.push(']');
    Ok(json)
}

/// Catálogo sintético da pesquisa, independente das linhas observadas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orgao {
    pub id: String,
    pub nome: String,
    pub selecionado: bool,
}

/// Substitui atomicamente o catálogo completo do cenário/unidade.
///
/// # Errors
/// Recusa catálogo inválido ou sem padrão explícito; propaga falhas SQLite.
pub fn registrar_orgaos(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    orgaos: &[Orgao],
) -> rusqlite::Result<()> {
    let ids: Vec<_> = orgaos.iter().map(|o| o.id.as_str()).collect();
    chave_orgaos(&ids)?;
    if !orgaos.iter().any(|o| o.selecionado)
        || orgaos
            .iter()
            .any(|o| o.nome.trim().is_empty() || o.nome.chars().any(char::is_control))
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = banco.transaction()?;
    tx.execute(
        "DELETE FROM pesquisa_processo_orgao WHERE origem=?1 AND cenario=?2 AND unidade=?3",
        params![instalacao.url_base(), cenario, unidade.as_str()],
    )?;
    for (posicao, orgao) in orgaos.iter().enumerate() {
        tx.execute(
            "INSERT INTO pesquisa_processo_orgao
             (origem, cenario, unidade, id_orgao, nome, posicao, selecionado)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                instalacao.url_base(),
                cenario,
                unidade.as_str(),
                orgao.id,
                orgao.nome,
                i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?,
                orgao.selecionado
            ],
        )?;
    }
    tx.commit()
}

/// Catálogo conhecido; sem registro, preserva apenas o padrão sintético legado.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn listar_orgaos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
) -> rusqlite::Result<Vec<Orgao>> {
    let mut consulta = banco.prepare(
        "SELECT id_orgao, nome, selecionado FROM pesquisa_processo_orgao
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY posicao",
    )?;
    let orgaos = consulta
        .query_map(
            params![instalacao.url_base(), cenario, unidade.as_str()],
            |r| {
                Ok(Orgao {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                    selecionado: r.get(2)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if orgaos.is_empty() {
        return Ok(vec![Orgao {
            id: "0".to_owned(),
            nome: "ORGAO".to_owned(),
            selecionado: true,
        }]);
    }
    Ok(orgaos)
}

/// Para órgão isolado, uma restrição depende do catálogo efetivamente servido.
fn validar_criterio_orgao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: CriteriosComOrgaos<'_>,
    chave: &str,
) -> rusqlite::Result<()> {
    if [
        criterios.tipo_id,
        criterios.de,
        criterios.ate,
        criterios.id_contato,
        criterios.descricao,
        criterios.observacao,
    ]
    .iter()
    .any(|valor| !valor.is_empty())
    {
        return Ok(());
    }
    let catalogo = listar_orgaos(banco, instalacao, cenario, unidade)?;
    let todos: Vec<_> = catalogo.iter().map(|o| o.id.as_str()).collect();
    let padrao: Vec<_> = catalogo
        .iter()
        .filter(|o| o.selecionado)
        .map(|o| o.id.as_str())
        .collect();
    if criterios.orgaos.iter().any(|id| !todos.contains(id))
        || chave == chave_orgaos(&todos)?
        || chave == chave_orgaos(&padrao)?
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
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
pub fn registrar_sem_resultado_com_orgaos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: CriteriosComOrgaos<'_>,
) -> rusqlite::Result<()> {
    let chave = chave_orgaos(criterios.orgaos)?;
    validar_criterio_orgao(banco, instalacao, cenario, unidade, criterios, &chave)?;
    banco.execute(
        "INSERT INTO pesquisa_processo_pagina
         (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 1, 1, 0, 0)
         ON CONFLICT(origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina)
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
            criterios.observacao,
            chave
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
pub fn coorte_com_orgaos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: CriteriosComOrgaos<'_>,
) -> rusqlite::Result<Coorte> {
    let chave = chave_orgaos(criterios.orgaos)?;
    let (zero, positiva): (bool, bool) = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_processo_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND orgaos=?11 AND pagina=1 AND total=0),
         EXISTS(SELECT 1 FROM pesquisa_processo_pagina
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND orgaos=?11 AND total>0)",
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
            chave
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
pub fn registrar_pagina_com_orgaos(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: CriteriosComOrgaos<'_>,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    let chave = chave_orgaos(criterios.orgaos)?;
    validar_criterio_orgao(banco, instalacao, cenario, unidade, criterios, &chave)?;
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
         (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, inicio, fim, total)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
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
            chave,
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
             (origem, cenario, unidade, id_tipo, data_inicio, data_fim, id_contato, papel, descricao, observacao, orgaos, pagina, posicao, id_procedimento)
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
                chave,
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
pub fn consultar_pagina_com_orgaos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: CriteriosComOrgaos<'_>,
    deslocamento: u64,
) -> rusqlite::Result<Option<Pagina>> {
    let chave = chave_orgaos(criterios.orgaos)?;
    let inicio = deslocamento
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    let inicio_sql = i64::try_from(inicio).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let dados: Option<(u32, i64, i64)> = banco
        .query_row(
            "SELECT pagina, fim, total FROM pesquisa_processo_pagina
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_tipo=?4
             AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND orgaos=?11 AND inicio=?12 AND total>0",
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
                chave,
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
         AND data_inicio=?5 AND data_fim=?6 AND id_contato=?7 AND papel=?8 AND descricao=?9 AND observacao=?10 AND orgaos=?11 AND pagina=?12 ORDER BY posicao",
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
                chave,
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

/// Compatibilidade com a seleção sintética legada.
/// # Errors
/// Propaga falhas de validação e SQLite.
pub fn registrar_sem_resultado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> rusqlite::Result<()> {
    registrar_sem_resultado_com_orgaos(banco, instalacao, cenario, unidade, criterios.legado())
}

/// Compatibilidade com a seleção sintética legada.
/// # Errors
/// Propaga falhas de validação e SQLite.
pub fn coorte(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
) -> rusqlite::Result<Coorte> {
    coorte_com_orgaos(banco, instalacao, cenario, unidade, criterios.legado())
}

/// Compatibilidade com a seleção sintética legada.
/// # Errors
/// Propaga falhas de validação e SQLite.
pub fn registrar_pagina(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    pagina: &Pagina,
) -> rusqlite::Result<()> {
    registrar_pagina_com_orgaos(
        banco,
        instalacao,
        cenario,
        unidade,
        criterios.legado(),
        pagina,
    )
}

/// Compatibilidade com a seleção sintética legada.
/// # Errors
/// Propaga falhas de validação e SQLite.
pub fn consultar_pagina(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
    criterios: Criterios<'_>,
    deslocamento: u64,
) -> rusqlite::Result<Option<Pagina>> {
    consultar_pagina_com_orgaos(
        banco,
        instalacao,
        cenario,
        unidade,
        criterios.legado(),
        deslocamento,
    )
}

#[cfg(test)]
mod tests;
