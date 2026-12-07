//! Catálogo sintético de grupos de blocos da unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, params};

#[derive(Clone, Copy)]
pub struct Escopo<'a> {
    pub instalacao: &'a Instalacao,
    pub cenario: &'a str,
    pub unidade: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Grupo {
    pub id: String,
    pub nome: String,
}

#[must_use]
pub fn nome_valido(nome: &str) -> bool {
    !nome.trim().is_empty()
        && !nome.chars().any(char::is_control)
        && nome.encode_utf16().count() <= 100
}

fn registrar_id(tx: &Transaction<'_>, escopo: Escopo<'_>, id: i64) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO sim_grupo_bloco_sequencia VALUES (?1,?2,?3)
         ON CONFLICT(origem,cenario)
         DO UPDATE SET maior_id = MAX(sim_grupo_bloco_sequencia.maior_id, excluded.maior_id)",
        params![escopo.instalacao.url_base(), escopo.cenario, id],
    )
    .map(|_| ())
}

/// Indica se o catálogo foi semeado para a unidade.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn catalogo_existe(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_grupo_bloco_catalogo WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade], |r| r.get(0),
    )
}

/// Substitui a lista de grupos para preparar o cenário de teste.
///
/// # Errors
/// Recusa identidades inválidas ou repetidas, nomes inválidos e falhas do SQLite.
pub fn semear(
    banco: &mut Connection,
    escopo: Escopo<'_>,
    grupos: &[Grupo],
) -> rusqlite::Result<()> {
    if escopo.cenario.is_empty()
        || escopo.unidade.trim().is_empty()
        || grupos.iter().any(|g| {
            g.id.is_empty()
                || !g.id.bytes().all(|b| b.is_ascii_digit())
                || g.id.parse::<i64>().is_err()
                || !nome_valido(&g.nome)
        })
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = escopo.instalacao.url_base();
    let chaves = params![origem, escopo.cenario, escopo.unidade];
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT OR IGNORE INTO sim_grupo_bloco_catalogo VALUES (?1,?2,?3)",
        chaves,
    )?;
    tx.execute(
        "DELETE FROM sim_grupo_bloco WHERE origem=?1 AND cenario=?2 AND unidade=?3",
        chaves,
    )?;
    for grupo in grupos {
        tx.execute(
            "INSERT INTO sim_grupo_bloco VALUES (?1,?2,?3,?4,?5)",
            params![origem, escopo.cenario, escopo.unidade, grupo.id, grupo.nome],
        )?;
    }
    if let Some(maior) = grupos
        .iter()
        .filter_map(|grupo| grupo.id.parse().ok())
        .max()
    {
        registrar_id(&tx, escopo, maior)?;
    }
    tx.commit()
}

/// Lê a lista da unidade. `None` indica catálogo ausente.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn listar(banco: &Connection, escopo: Escopo<'_>) -> rusqlite::Result<Option<Vec<Grupo>>> {
    if !catalogo_existe(banco, escopo)? {
        return Ok(None);
    }
    let mut stmt = banco.prepare(
        "SELECT id_grupo,nome FROM sim_grupo_bloco
        WHERE origem=?1 AND cenario=?2 AND unidade=?3 ORDER BY nome COLLATE NOCASE,id_grupo",
    )?;
    stmt.query_map(
        params![escopo.instalacao.url_base(), escopo.cenario, escopo.unidade],
        |r| {
            Ok(Grupo {
                id: r.get(0)?,
                nome: r.get(1)?,
            })
        },
    )?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map(Some)
}

/// Persiste um grupo na mesma transação que conferiu a unidade da sessão.
///
/// # Errors
/// Recusa nome inválido, catálogo ausente e falhas do SQLite.
pub fn criar_na_transacao(
    tx: &Transaction<'_>,
    escopo: Escopo<'_>,
    nome: &str,
) -> rusqlite::Result<String> {
    if !nome_valido(nome) || !catalogo_existe(tx, escopo)? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = escopo.instalacao.url_base();
    let maior: i64 = tx.query_row(
        "SELECT COALESCE((SELECT maior_id FROM sim_grupo_bloco_sequencia WHERE origem=?1 AND cenario=?2),0)",
        params![origem, escopo.cenario],
        |r| r.get(0),
    )?;
    let novo = maior.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)?;
    let id = novo.to_string();
    tx.execute(
        "INSERT INTO sim_grupo_bloco VALUES (?1,?2,?3,?4,?5)",
        params![origem, escopo.cenario, escopo.unidade, id, nome],
    )?;
    registrar_id(tx, escopo, novo)?;
    Ok(id)
}

/// Renomeia o grupo lexical da unidade dentro da transação já aberta.
///
/// # Errors
/// Recusa nomes inválidos e propaga falhas do SQLite.
pub fn alterar_na_transacao(
    tx: &Transaction<'_>,
    escopo: Escopo<'_>,
    id: &str,
    nome: &str,
) -> rusqlite::Result<bool> {
    if !nome_valido(nome) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.execute(
        "UPDATE sim_grupo_bloco SET nome=?5
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade,
            id,
            nome
        ],
    )
    .map(|n| n == 1)
}

/// Exclui apenas o grupo lexical da unidade dentro da transação já aberta.
///
/// # Errors
/// Recusa ID inválido, catálogo ausente e falhas do SQLite.
pub fn excluir_na_transacao(
    tx: &Transaction<'_>,
    escopo: Escopo<'_>,
    id: &str,
) -> rusqlite::Result<bool> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) || !catalogo_existe(tx, escopo)? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.execute(
        "DELETE FROM sim_grupo_bloco
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![
            escopo.instalacao.url_base(),
            escopo.cenario,
            escopo.unidade,
            id
        ],
    )
    .map(|n| n == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grupo(id: &str) -> Grupo {
        Grupo {
            id: id.to_owned(),
            nome: "Mesmo nome".to_owned(),
        }
    }

    #[test]
    fn excluir_preserva_identidade_lexical_escopo_e_catalogo_vazio() {
        let mut banco = Connection::open_in_memory().unwrap();
        banco.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        banco
            .execute_batch(concat!(
                include_str!("../migrations/0078_grupos_bloco.sql"),
                "\n",
                include_str!("../migrations/0080_sequencia_grupos_bloco.sql")
            ))
            .unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let alvo = Escopo {
            instalacao: &instalacao,
            cenario: "c",
            unidade: "A",
        };
        let vizinho = Escopo {
            unidade: "B",
            ..alvo
        };
        let outro_cenario = Escopo {
            cenario: "d",
            ..alvo
        };
        for escopo in [alvo, vizinho, outro_cenario] {
            semear(&mut banco, escopo, &[grupo("007"), grupo("7")]).unwrap();
        }

        {
            let tx = banco.transaction().unwrap();
            assert!(excluir_na_transacao(&tx, alvo, "007").unwrap());
            assert_eq!(listar(&tx, alvo).unwrap(), Some(vec![grupo("7")]));
            tx.rollback().unwrap();
        }
        assert_eq!(
            listar(&banco, alvo).unwrap(),
            Some(vec![grupo("007"), grupo("7")])
        );
        let tx = banco.transaction().unwrap();
        assert!(excluir_na_transacao(&tx, alvo, "007").unwrap());
        assert!(!excluir_na_transacao(&tx, alvo, "007").unwrap());
        assert_eq!(listar(&tx, alvo).unwrap(), Some(vec![grupo("7")]));
        assert!(excluir_na_transacao(&tx, alvo, "7").unwrap());
        assert!(excluir_na_transacao(&tx, alvo, "").is_err());
        tx.commit().unwrap();
        assert_eq!(listar(&banco, alvo).unwrap(), Some(vec![]));
        for escopo in [vizinho, outro_cenario] {
            assert_eq!(
                listar(&banco, escopo).unwrap(),
                Some(vec![grupo("007"), grupo("7")])
            );
        }
    }

    #[test]
    fn criacao_preserva_a_sequencia_aplicada_a_um_catalogo_preexistente() {
        let mut banco = Connection::open_in_memory().unwrap();
        banco
            .execute_batch(include_str!("../migrations/0078_grupos_bloco.sql"))
            .unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "teste",
            unidade: "UNIDADE",
        };
        banco
            .execute(
                "INSERT INTO sim_grupo_bloco_catalogo VALUES (?1,?2,?3)",
                params![instalacao.url_base(), escopo.cenario, escopo.unidade],
            )
            .unwrap();
        banco
            .execute(
                "INSERT INTO sim_grupo_bloco VALUES (?1,?2,?3,'009','Existente')",
                params![instalacao.url_base(), escopo.cenario, escopo.unidade],
            )
            .unwrap();
        banco
            .execute_batch(include_str!(
                "../migrations/0080_sequencia_grupos_bloco.sql"
            ))
            .unwrap();
        let tx = banco.transaction().unwrap();
        assert!(excluir_na_transacao(&tx, escopo, "009").unwrap());
        assert_eq!(criar_na_transacao(&tx, escopo, "Novo").unwrap(), "10");
        tx.commit().unwrap();
        let tx = banco.transaction().unwrap();
        assert!(excluir_na_transacao(&tx, escopo, "10").unwrap());
        assert_eq!(criar_na_transacao(&tx, escopo, "Seguinte").unwrap(), "11");
        tx.commit().unwrap();
    }
}
