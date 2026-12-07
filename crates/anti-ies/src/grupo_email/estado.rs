//! Estado SQLite do catálogo sintético de grupos de e-mail.
use rusqlite::{Connection, params};

pub(super) struct Escopo<'a> {
    pub(super) origem: &'a str,
    pub(super) cenario: &'a str,
    pub(super) unidade: &'a str,
}

pub(super) struct Grupo {
    pub(super) id: String,
    pub(super) nome: String,
    pub(super) descricao: String,
}

pub(super) struct Membro {
    pub(super) email: String,
    pub(super) descricao: String,
}

pub(super) fn oferecido(banco: &Connection, e: &Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_grupo_email_catalogo WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![e.origem, e.cenario, e.unidade], |r| r.get(0),
    )
}

pub(super) fn listar(banco: &Connection, e: &Escopo<'_>) -> rusqlite::Result<Vec<Grupo>> {
    let mut stmt = banco.prepare(
        "SELECT id_grupo, nome, descricao FROM sim_grupo_email
        WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY nome, id_grupo",
    )?;
    stmt.query_map(params![e.origem, e.cenario, e.unidade], |r| {
        Ok(Grupo {
            id: r.get(0)?,
            nome: r.get(1)?,
            descricao: r.get(2)?,
        })
    })?
    .collect()
}

pub(super) fn obter(
    banco: &Connection,
    e: &Escopo<'_>,
    id: &str,
) -> rusqlite::Result<(Grupo, Vec<Membro>)> {
    let grupo = banco.query_row(
        "SELECT id_grupo, nome, descricao FROM sim_grupo_email
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![e.origem, e.cenario, e.unidade, id],
        |r| {
            Ok(Grupo {
                id: r.get(0)?,
                nome: r.get(1)?,
                descricao: r.get(2)?,
            })
        },
    )?;
    let mut stmt = banco.prepare(
        "SELECT email, descricao FROM sim_grupo_email_membro
        WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4 ORDER BY posicao",
    )?;
    let membros = stmt
        .query_map(params![e.origem, e.cenario, e.unidade, id], |r| {
            Ok(Membro {
                email: r.get(0)?,
                descricao: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok((grupo, membros))
}

pub(super) fn gravar(
    banco: &Connection,
    e: &Escopo<'_>,
    alvo: Option<&str>,
    nome: &str,
    descricao: &str,
    membros: &[Membro],
) -> rusqlite::Result<String> {
    let tx = banco.unchecked_transaction()?;
    let id = if let Some(alvo) = alvo {
        if tx.execute(
            "UPDATE sim_grupo_email SET nome=?5, descricao=?6
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
            params![e.origem, e.cenario, e.unidade, alvo, nome, descricao],
        )? != 1
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "DELETE FROM sim_grupo_email_membro
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
            params![e.origem, e.cenario, e.unidade, alvo],
        )?;
        alvo.to_owned()
    } else {
        let id: i64 = tx.query_row(
            "UPDATE sim_grupo_email_catalogo SET proximo_id=proximo_id+1
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 RETURNING proximo_id-1",
            params![e.origem, e.cenario, e.unidade],
            |r| r.get(0),
        )?;
        let id = id.to_string();
        tx.execute(
            "INSERT INTO sim_grupo_email VALUES (?1,?2,?3,?4,?5,?6)",
            params![e.origem, e.cenario, e.unidade, id, nome, descricao],
        )?;
        id
    };
    for (i, m) in membros.iter().enumerate() {
        let posicao = i64::try_from(i + 1)
            .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        tx.execute(
            "INSERT INTO sim_grupo_email_membro VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                e.origem,
                e.cenario,
                e.unidade,
                id,
                posicao,
                m.email,
                m.descricao
            ],
        )?;
    }
    tx.commit()?;
    Ok(id)
}

pub(super) fn excluir(banco: &Connection, e: &Escopo<'_>, id: &str) -> rusqlite::Result<()> {
    let tx = banco.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM sim_grupo_email_membro WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![e.origem, e.cenario, e.unidade, id],
    )?;
    if tx.execute(
        "DELETE FROM sim_grupo_email WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![e.origem, e.cenario, e.unidade, id],
    )? != 1
    {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    tx.commit()
}
