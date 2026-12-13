//! Catálogo sintético de grupos de contatos, semeado por cenário e unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};

#[cfg(test)]
mod alteracao_tests;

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

#[must_use]
pub fn nome_valido(valor: &str) -> bool {
    !valor.trim().is_empty()
        && !valor.chars().any(char::is_control)
        && valor.encode_utf16().count() <= 50
}

#[must_use]
pub fn descricao_valida(valor: &str) -> bool {
    !valor.chars().any(|c| c.is_control() && c != '\n') && valor.encode_utf16().count() <= 250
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
    if contexto.cenario.is_empty() || contexto.unidade.trim().is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut ultimo_id = 0;
    for grupo in grupos {
        let id = grupo
            .id
            .parse::<i64>()
            .map_err(|_| rusqlite::Error::InvalidQuery)?;
        if !id_valido(&grupo.id)
            || grupo.nome.trim().is_empty()
            || grupo
                .membros
                .iter()
                .any(|m| !id_valido(&m.id) || m.nome.trim().is_empty())
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
        ultimo_id = ultimo_id.max(id);
    }
    let origem = contexto.instalacao.url_base();
    let cenario = contexto.cenario;
    let unidade = contexto.unidade;
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO sim_grupo_contato_catalogo (origem,cenario,unidade,ultimo_id) VALUES (?1,?2,?3,?4)",
        params![origem, cenario, unidade, ultimo_id],
    )?;
    for grupo in grupos {
        inserir(&tx, contexto, grupo)?;
    }
    tx.commit()
}

fn inserir(tx: &Transaction<'_>, contexto: Escopo<'_>, grupo: &Grupo) -> rusqlite::Result<()> {
    let origem = contexto.instalacao.url_base();
    let cenario = contexto.cenario;
    let unidade = contexto.unidade;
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
    Ok(())
}

/// Persiste um cadastro e o membro com o próximo ID do mesmo catálogo.
///
/// # Errors
/// Recusa dados inválidos, catálogo ausente e falhas do SQLite.
pub fn criar(
    transacao: &Transaction<'_>,
    contexto: Escopo<'_>,
    nome: &str,
    descricao: &str,
    membro: Membro,
) -> rusqlite::Result<String> {
    if !nome_valido(nome)
        || !descricao_valida(descricao)
        || !id_valido(&membro.id)
        || membro.nome.trim().is_empty()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = contexto.instalacao.url_base();
    let chaves = params![origem, contexto.cenario, contexto.unidade];
    let anterior: i64 = transacao.query_row(
        "SELECT ultimo_id FROM sim_grupo_contato_catalogo WHERE origem=?1 AND cenario=?2 AND unidade=?3",
        chaves, |linha| linha.get(0),
    )?;
    let ultimo_id = anterior
        .checked_add(1)
        .ok_or(rusqlite::Error::InvalidQuery)?;
    transacao.execute(
        "UPDATE sim_grupo_contato_catalogo SET ultimo_id=?4 WHERE origem=?1 AND cenario=?2 AND unidade=?3",
        params![origem, contexto.cenario, contexto.unidade, ultimo_id],
    )?;
    let grupo = Grupo {
        id: ultimo_id.to_string(),
        nome: nome.to_owned(),
        descricao: descricao.to_owned(),
        membros: vec![membro],
    };
    inserir(transacao, contexto, &grupo)?;
    Ok(grupo.id)
}

/// Atualiza a descrição e o único membro sem mudar o nome ou a identidade.
///
/// # Errors
/// Recusa dados incompatíveis com o estado atual e propaga falhas do SQLite.
pub fn alterar(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    id: &str,
    nome: &str,
    descricao: &str,
    membro: &Membro,
) -> rusqlite::Result<bool> {
    if !id_valido(id)
        || !descricao_valida(descricao)
        || !id_valido(&membro.id)
        || membro.nome.trim().is_empty()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let Some(atual) = obter(tx, contexto, id)? else {
        return Ok(false);
    };
    let [anterior] = atual.membros.as_slice() else {
        return Err(rusqlite::Error::InvalidQuery);
    };
    if atual.nome != nome || atual.descricao == descricao || anterior.id == membro.id {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = contexto.instalacao.url_base();
    let escritos = tx.execute(
        "UPDATE sim_grupo_contato_membro SET id_contato=?5,nome=?6
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4 AND id_contato=?7",
        params![
            origem,
            contexto.cenario,
            contexto.unidade,
            id,
            membro.id,
            membro.nome,
            anterior.id
        ],
    )?;
    let descricoes = tx.execute(
        "UPDATE sim_grupo_contato SET descricao=?5
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem, contexto.cenario, contexto.unidade, id, descricao],
    )?;
    if escritos != 1 || descricoes != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(true)
}

/// Cria grupo com um ou mais membros mantendo a sequência numérica da unidade.
///
/// # Errors
/// Recusa nome, descrição ou membros inválidos/duplicados e propaga falhas do SQLite.
pub fn criar_varios(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    nome: &str,
    descricao: &str,
    membros: &[Membro],
) -> rusqlite::Result<String> {
    let Some((primeiro, restantes)) = membros.split_first() else {
        return Err(rusqlite::Error::InvalidQuery);
    };
    let mut ids = std::collections::HashSet::with_capacity(membros.len());
    for membro in membros {
        if membro.id.trim().is_empty()
            || membro.nome.trim().is_empty()
            || !ids.insert(membro.id.as_str())
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
    }
    let id_grupo = criar(
        tx,
        contexto,
        nome,
        descricao,
        Membro {
            id: primeiro.id.clone(),
            nome: primeiro.nome.clone(),
        },
    )?;
    let origem = contexto.instalacao.url_base();
    for (deslocamento, membro) in restantes.iter().enumerate() {
        let posicao = i64::try_from(deslocamento + 2).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_grupo_contato_membro (origem,cenario,unidade,id_grupo,posicao,id_contato,nome)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                origem,
                contexto.cenario,
                contexto.unidade,
                id_grupo,
                posicao,
                membro.id,
                membro.nome,
            ],
        )?;
    }
    Ok(id_grupo)
}

/// Atualiza nome, descrição e/ou membros de grupo existente, preservando o ID lexical.
///
/// # Errors
/// Recusa entrada inválida ou sem alteração efetiva e propaga falhas do SQLite.
pub fn alterar_varios(
    tx: &Transaction<'_>,
    contexto: Escopo<'_>,
    id: &str,
    nome: &str,
    descricao: &str,
    membros: &[Membro],
) -> rusqlite::Result<bool> {
    if !id_valido(id) || !nome_valido(nome) || !descricao_valida(descricao) || membros.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut ids = std::collections::HashSet::with_capacity(membros.len());
    for membro in membros {
        if membro.id.trim().is_empty()
            || membro.nome.trim().is_empty()
            || !ids.insert(membro.id.as_str())
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
    }
    let Some(atual) = obter(tx, contexto, id)? else {
        return Ok(false);
    };
    if atual.nome == nome && atual.descricao == descricao && atual.membros == membros {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = contexto.instalacao.url_base();
    tx.execute(
        "DELETE FROM sim_grupo_contato_membro
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem, contexto.cenario, contexto.unidade, id],
    )?;
    for (indice, membro) in membros.iter().enumerate() {
        let posicao = i64::try_from(indice + 1).map_err(|_| rusqlite::Error::InvalidQuery)?;
        tx.execute(
            "INSERT INTO sim_grupo_contato_membro (origem,cenario,unidade,id_grupo,posicao,id_contato,nome)
             VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                origem,
                contexto.cenario,
                contexto.unidade,
                id,
                posicao,
                membro.id,
                membro.nome,
            ],
        )?;
    }
    let atualizados = tx.execute(
        "UPDATE sim_grupo_contato SET nome=?5,descricao=?6
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![
            origem,
            contexto.cenario,
            contexto.unidade,
            id,
            nome,
            descricao
        ],
    )?;
    if atualizados != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(true)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn grupo(id: &str) -> Grupo {
        Grupo {
            id: id.to_owned(),
            nome: "Grupo de ensaio".into(),
            descricao: String::new(),
            membros: vec![],
        }
    }

    fn proximo(banco: &Connection, escopo: Escopo<'_>) -> i64 {
        banco.query_row(
            "SELECT ultimo_id + 1 FROM sim_grupo_contato_catalogo WHERE origem=?1 AND cenario=?2 AND unidade=?3",
            params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade],
            |linha| linha.get(0),
        ).unwrap()
    }

    #[test]
    fn excluir_maior_id_preserva_sequencia_por_instalacao_cenario_e_unidade() {
        let mut banco = Connection::open_in_memory().unwrap();
        banco
            .execute_batch(include_str!("../migrations/0084_grupos_contato.sql"))
            .unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let outra_instalacao = Instalacao::interpretar("https://sei.exemplo.test/sei").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "teste",
            unidade: "ATIVA",
        };
        let outra_unidade = Escopo {
            unidade: "OUTRA",
            ..escopo
        };
        let outro_cenario = Escopo {
            cenario: "Outro",
            ..escopo
        };
        let outro_local = Escopo {
            instalacao: &outra_instalacao,
            ..escopo
        };
        for (chave, id) in [
            (escopo, "023"),
            (outra_unidade, "47"),
            (outro_cenario, "32"),
            (outro_local, "11"),
        ] {
            semear(&mut banco, chave, &[grupo(id)]).unwrap();
        }
        let tx = banco.transaction().unwrap();
        assert!(excluir(&tx, escopo, "023").unwrap());
        tx.commit().unwrap();
        assert_eq!(listar(&banco, escopo).unwrap(), Some(vec![]));
        assert_eq!(proximo(&banco, escopo), 24);
        assert_eq!(proximo(&banco, outra_unidade), 48);
        assert_eq!(proximo(&banco, outro_cenario), 33);
        assert_eq!(proximo(&banco, outro_local), 12);
    }

    #[test]
    fn falha_de_insercao_reverte_grupo_membro_e_sequencia() {
        for fk in ["OFF", "ON"] {
            for tabela in ["sim_grupo_contato", "sim_grupo_contato_membro"] {
                let mut banco = Connection::open_in_memory().unwrap();
                banco
                    .execute_batch(&format!("PRAGMA foreign_keys={fk}"))
                    .unwrap();
                banco
                    .execute_batch(include_str!("../migrations/0084_grupos_contato.sql"))
                    .unwrap();
                let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
                let ativo = Escopo {
                    instalacao: &instalacao,
                    cenario: "teste",
                    unidade: "ATIVA",
                };
                let outro = Escopo {
                    unidade: "OUTRA",
                    ..ativo
                };
                semear(&mut banco, ativo, &[grupo("023")]).unwrap();
                semear(&mut banco, outro, &[grupo("47")]).unwrap();
                banco
                    .execute_batch(&format!(
                        "CREATE TRIGGER falha BEFORE INSERT ON {tabela}
                         WHEN NEW.unidade='ATIVA'
                         BEGIN SELECT RAISE(ABORT, 'falha'); END;"
                    ))
                    .unwrap();
                let membro = || Membro {
                    id: "020".into(),
                    nome: "Contato".into(),
                };
                {
                    let tx = banco.transaction().unwrap();
                    assert!(criar(&tx, ativo, "Novo", "", membro()).is_err());
                    // O chamador abandona a transação inteira ao receber erro.
                }
                assert_eq!(proximo(&banco, ativo), 24);
                assert_eq!(proximo(&banco, outro), 48);
                assert_eq!(obter(&banco, ativo, "023").unwrap(), Some(grupo("023")));
                assert_eq!(obter(&banco, outro, "47").unwrap(), Some(grupo("47")));
                assert_eq!(obter(&banco, ativo, "24").unwrap(), None);
                let membros: i64 = banco
                    .query_row("SELECT count(*) FROM sim_grupo_contato_membro", [], |r| {
                        r.get(0)
                    })
                    .unwrap();
                assert_eq!(membros, 0);
                banco.execute_batch("DROP TRIGGER falha").unwrap();
                let tx = banco.transaction().unwrap();
                assert_eq!(criar(&tx, ativo, "Novo", "", membro()).unwrap(), "24");
                tx.commit().unwrap();
                assert_eq!(proximo(&banco, ativo), 25);
                assert_eq!(proximo(&banco, outro), 48);
                assert_eq!(
                    obter(&banco, ativo, "24").unwrap().unwrap().membros,
                    vec![membro()]
                );
            }
        }
    }
}
