//! #880/R444, candidato privado não compilado; cadastro sintético independente.
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

pub const ORIGEM: &str = "https://sei.test/sei";
pub const ESQUEMA: &str = include_str!("ies880-r444-cadastro.sql");
const INSERIR: &str = include_str!("ies880-r445-insert.sql");

#[derive(Clone, Copy)]
pub struct Escopo<'a> {
    pub origem: &'a str,
    pub cenario: &'a str,
    pub unidade: &'a str,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum Erro {
    Sql(#[from] rusqlite::Error),
    Invalido,
    Ausente,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    pub id: i64,
    pub nome: String,
    pub codigo: String,
    pub rotulo: String,
    pub descricao: String,
    pub ativo: bool,
}

fn escopo_valido(e: Escopo<'_>) -> bool {
    e.origem == ORIGEM && !e.cenario.is_empty() && !e.unidade.is_empty()
}

fn existe(b: &Connection, e: Escopo<'_>) -> rusqlite::Result<bool> {
    b.query_row(
        "SELECT EXISTS(SELECT 1 FROM marcador_cadastro_escopo
         WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![e.origem, e.cenario, e.unidade],
        |r| r.get(0),
    )
}

/// Lista completa da bancada ou ausência explícita. Nunca consultar 0034.
/// # Errors
/// Escopo inválido ou erro de armazenamento.
pub fn listar(b: &Connection, e: Escopo<'_>) -> Result<Option<Vec<Item>>, Erro> {
    if !escopo_valido(e) {
        return Err(Erro::Invalido);
    }
    let tx = b.unchecked_transaction()?;
    if !existe(&tx, e)? {
        return Ok(None);
    }
    let itens = {
        let mut stmt = tx.prepare(
            "SELECT m.id,m.nome,m.codigo,c.rotulo,m.descricao,m.ativo
             FROM marcador_cadastro_item m LEFT JOIN marcador_cadastro_cor c ON m.codigo=c.codigo
             WHERE m.origem=?1 AND m.cenario=?2 AND m.unidade=?3 ORDER BY m.id",
        )?;
        stmt.query_map(params![e.origem, e.cenario, e.unidade], |r| {
            Ok(Item {
                id: r.get(0)?,
                nome: r.get(1)?,
                codigo: r.get(2)?,
                rotulo: r.get(3)?,
                descricao: r.get(4)?,
                ativo: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?
    };
    tx.commit()?;
    Ok(Some(itens))
}

/// Paleta canônica exclusivamente sintética, sem inferir aliases do SEI.
/// # Errors
/// Propaga erro SQLite.
pub fn cores(b: &Connection) -> rusqlite::Result<Vec<(String, String)>> {
    let mut stmt = b.prepare("SELECT codigo,rotulo FROM marcador_cadastro_cor ORDER BY codigo")?;
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// Insere exatamente uma linha, devolvendo o ID do RETURNING só após COMMIT.
/// # Errors
/// Ausência de escopo, duplicidade ativa, texto/cor inválidos ou erro SQL.
pub fn criar(
    b: &Connection,
    e: Escopo<'_>,
    nome: &str,
    codigo: &str,
    descricao: &str,
) -> Result<i64, Erro> {
    if !escopo_valido(e)
        || nome.is_empty()
        || nome.trim() != nome
        || nome.encode_utf16().count() > 50
        || nome.chars().any(char::is_control)
        || descricao.encode_utf16().count() > 250
        || descricao.contains(['\r', '\0'])
        || codigo.is_empty()
        || !codigo.bytes().all(|c| c.is_ascii_digit())
    {
        return Err(Erro::Invalido);
    }
    let tx = Transaction::new_unchecked(b, TransactionBehavior::Immediate)?;
    if !existe(&tx, e)? {
        return Err(Erro::Ausente);
    }
    let id: Option<i64> = tx
        .query_row(
            INSERIR,
            params![
                e.origem,
                e.cenario,
                e.unidade,
                nome,
                nome.to_lowercase(),
                codigo,
                descricao
            ],
            |r| r.get(0),
        )
        .optional()?;
    let id = id.ok_or(Erro::Invalido)?;
    tx.commit()?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cadastro_separado_e_id_emitido_so_apos_commit() {
        let b = Connection::open_in_memory().unwrap();
        b.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        b.execute_batch(ESQUEMA).unwrap();
        let e = Escopo {
            origem: ORIGEM,
            cenario: "T",
            unidade: "A",
        };
        assert_eq!(listar(&b, e).unwrap(), None);
        b.execute_batch(
            "INSERT INTO marcador_cadastro_escopo VALUES ('https://sei.test/sei','T','A');
          INSERT INTO marcador_cadastro_cor VALUES ('0','Cinza');",
        )
        .unwrap();
        assert_eq!(listar(&b, e).unwrap(), Some(vec![]));
        b.execute_batch(include_str!("../migrations/0001_controle_resumido.sql"))
            .unwrap();
        b.execute_batch("INSERT INTO controle_resumido(origem,cenario,unidade) VALUES ('https://sei.test/sei','T','A')").unwrap();
        let id = criar(&b, e, "Á&B", "0", "\nx+y").unwrap();
        assert!(criar(&b, e, "á&b", "0", "outro").is_err());
        assert!(criar(&b, e, "Novo", "9", "").is_err());
        assert_eq!(
            listar(&b, e).unwrap().unwrap(),
            vec![Item {
                id,
                nome: "Á&B".into(),
                codigo: "0".into(),
                rotulo: "Cinza".into(),
                descricao: "\nx+y".into(),
                ativo: true
            }]
        );
    }
}
