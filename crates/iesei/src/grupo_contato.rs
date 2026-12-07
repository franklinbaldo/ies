//! Catálogo sintético de grupos de contatos, semeado por cenário e unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

#[derive(Clone, Copy)]
pub struct Escopo<'a> {
    pub instalacao: &'a Instalacao,
    pub cenario: &'a str,
    pub unidade: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Linha {
    pub id: String,
    pub nome: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Membro {
    pub id: String,
    pub nome: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Grupo {
    pub id: String,
    pub nome: String,
    pub descricao: String,
    pub membros: Vec<Membro>,
}

fn id_valido(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// Verifica se a unidade oferece o catálogo, mesmo sem grupos.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn oferecido(banco: &Connection, contexto: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_grupo_contato_catalogo WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![contexto.instalacao.url_base(), contexto.cenario, contexto.unidade],
        |linha| linha.get(0),
    )
}

/// Registra um catálogo inicial e seus contatos para a bancada.
///
/// # Errors
/// Recusa escopo, grupos ou contatos inválidos e propaga falhas do SQLite.
pub fn semear(
    banco: &mut Connection,
    contexto: Escopo<'_>,
    grupos: &[Grupo],
) -> rusqlite::Result<()> {
    if contexto.cenario.is_empty()
        || contexto.unidade.trim().is_empty()
        || grupos.iter().any(|grupo| {
            !id_valido(&grupo.id)
                || grupo.nome.trim().is_empty()
                || grupo
                    .membros
                    .iter()
                    .any(|m| !id_valido(&m.id) || m.nome.trim().is_empty())
        })
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = contexto.instalacao.url_base();
    let cenario = contexto.cenario;
    let unidade = contexto.unidade;
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO sim_grupo_contato_catalogo VALUES (?1,?2,?3)",
        params![origem, cenario, unidade],
    )?;
    for grupo in grupos {
        tx.execute(
            "INSERT INTO sim_grupo_contato VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                origem,
                cenario,
                unidade,
                grupo.id,
                grupo.nome,
                grupo.descricao
            ],
        )?;
        for (i, membro) in grupo.membros.iter().enumerate() {
            let posicao = i64::try_from(i + 1).map_err(|_| rusqlite::Error::InvalidQuery)?;
            tx.execute(
                "INSERT INTO sim_grupo_contato_membro VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    origem,
                    cenario,
                    unidade,
                    grupo.id,
                    posicao,
                    membro.id,
                    membro.nome
                ],
            )?;
        }
    }
    tx.commit()
}

/// Lê o catálogo da unidade, incluindo catálogo sem linhas.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn listar(banco: &Connection, contexto: Escopo<'_>) -> rusqlite::Result<Option<Vec<Linha>>> {
    if !oferecido(banco, contexto)? {
        return Ok(None);
    }
    let mut stmt = banco.prepare(
        "SELECT id_grupo,nome FROM sim_grupo_contato
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY nome COLLATE NOCASE,id_grupo",
    )?;
    stmt.query_map(
        params![
            contexto.instalacao.url_base(),
            contexto.cenario,
            contexto.unidade
        ],
        |linha| {
            Ok(Linha {
                id: linha.get(0)?,
                nome: linha.get(1)?,
            })
        },
    )?
    .collect::<rusqlite::Result<_>>()
    .map(Some)
}

/// Lê dados e membros do grupo lexical da unidade.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn obter(
    banco: &Connection,
    contexto: Escopo<'_>,
    id: &str,
) -> rusqlite::Result<Option<Grupo>> {
    let origem = contexto.instalacao.url_base();
    let chaves = params![origem, contexto.cenario, contexto.unidade, id];
    let Some((nome, descricao)) = banco.query_row(
        "SELECT nome,descricao FROM sim_grupo_contato WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        chaves,
        |linha| Ok((linha.get(0)?, linha.get(1)?)),
    ).optional()? else { return Ok(None); };
    let mut stmt = banco.prepare(
        "SELECT id_contato,nome FROM sim_grupo_contato_membro
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4 ORDER BY posicao",
    )?;
    let membros = stmt
        .query_map(chaves, |linha| {
            Ok(Membro {
                id: linha.get(0)?,
                nome: linha.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(Grupo {
        id: id.to_owned(),
        nome,
        descricao,
        membros,
    }))
}

/// Remove somente este grupo e os vínculos de membros na mesma transação.
///
/// # Errors
/// Recusa ID inválido e propaga falhas do SQLite.
pub fn excluir(tx: &Transaction<'_>, contexto: Escopo<'_>, id: &str) -> rusqlite::Result<bool> {
    if !id_valido(id) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = contexto.instalacao.url_base();
    let chaves = params![origem, contexto.cenario, contexto.unidade, id];
    let removidos = tx.execute(
        "DELETE FROM sim_grupo_contato WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        chaves,
    )?;
    if removidos == 1 {
        tx.execute(
            "DELETE FROM sim_grupo_contato_membro WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
            chaves,
        )?;
    }
    Ok(removidos == 1)
}
