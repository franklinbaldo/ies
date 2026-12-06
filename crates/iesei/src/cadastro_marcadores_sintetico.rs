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
        || !campos_validos(Campos {
            nome,
            codigo,
            descricao,
        })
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

/// Valores de um marcador na bancada, sem identidade nem escopo.
#[derive(Clone, Copy)]
pub struct Campos<'a> {
    pub nome: &'a str,
    pub codigo: &'a str,
    pub descricao: &'a str,
}

fn campos_validos(c: Campos<'_>) -> bool {
    !c.nome.is_empty()
        && c.nome.trim() == c.nome
        && c.nome.encode_utf16().count() <= 50
        && !c.nome.chars().any(char::is_control)
        && c.descricao.encode_utf16().count() <= 250
        && !c.descricao.contains(['\r', '\0'])
        && !c.codigo.is_empty()
        && c.codigo.bytes().all(|b| b.is_ascii_digit())
}

/// Atualiza um marcador ativo somente se o snapshot apresentado ainda coincide.
/// Retorna o ID apenas após commit; no-op e snapshot divergente são recusados.
/// # Errors
/// Escopo, ID, campos ou snapshot inválidos, ou falha de armazenamento.
pub fn alterar(
    b: &Connection,
    e: Escopo<'_>,
    id: i64,
    antes: Campos<'_>,
    depois: Campos<'_>,
) -> Result<i64, Erro> {
    if !escopo_valido(e) || id <= 0 || !campos_validos(depois) {
        return Err(Erro::Invalido);
    }
    let tx = Transaction::new_unchecked(b, TransactionBehavior::Immediate)?;
    if !existe(&tx, e)? {
        return Err(Erro::Ausente);
    }
    let atualizado: Option<i64> = tx
        .query_row(
            include_str!("ies880-r465-alterar.sql"),
            params![
                e.origem,
                e.cenario,
                e.unidade,
                id,
                antes.nome,
                antes.codigo,
                antes.descricao,
                depois.nome,
                depois.nome.to_lowercase(),
                depois.codigo,
                depois.descricao
            ],
            |r| r.get(0),
        )
        .optional()?;
    let atualizado = atualizado.ok_or(Erro::Invalido)?;
    tx.commit()?;
    Ok(atualizado)
}

/// Troca somente o estado do ID no catálogo sintético.
/// # Errors
/// ID/escopo inválido, estado já atingido, nome ativo duplicado ou erro SQL.
pub fn mudar_estado(b: &Connection, e: Escopo<'_>, id: i64, ativo: bool) -> Result<i64, Erro> {
    if !escopo_valido(e) || id <= 0 {
        return Err(Erro::Invalido);
    }
    let tx = Transaction::new_unchecked(b, TransactionBehavior::Immediate)?;
    let atualizado: Option<i64> = tx
        .query_row(
            include_str!("ies880-r483-estado.sql"),
            params![e.origem, e.cenario, e.unidade, id, ativo],
            |r| r.get(0),
        )
        .optional()?;
    let atualizado = atualizado.ok_or(Erro::Invalido)?;
    tx.commit()?;
    Ok(atualizado)
}

/// Exclui a identidade sintética se nome, estado e unidade ainda coincidirem.
/// # Errors
/// Identidade ausente, snapshot divergente, escopo inválido ou erro SQL.
pub fn excluir(
    b: &Connection,
    e: Escopo<'_>,
    id: i64,
    nome: &str,
    ativo: bool,
) -> Result<i64, Erro> {
    if !escopo_valido(e) || id <= 0 {
        return Err(Erro::Invalido);
    }
    let tx = Transaction::new_unchecked(b, TransactionBehavior::Immediate)?;
    let atualizado: Option<i64> = tx
        .query_row(
            include_str!("ies880-r488-excluir.sql"),
            params![e.origem, e.cenario, e.unidade, id, ativo, nome],
            |r| r.get(0),
        )
        .optional()?;
    let atualizado = atualizado.ok_or(Erro::Invalido)?;
    tx.commit()?;
    Ok(atualizado)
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
        let anterior = Campos {
            nome: "Á&B",
            codigo: "0",
            descricao: "\nx+y",
        };
        let novo = Campos {
            nome: "Editado",
            codigo: "0",
            descricao: "",
        };
        assert_eq!(alterar(&b, e, id, anterior, novo).unwrap(), id);
        assert!(alterar(&b, e, id, anterior, novo).is_err());
        assert!(alterar(&b, e, id, novo, novo).is_err());
        let itens = listar(&b, e).unwrap().unwrap();
        assert_eq!(itens.len(), 1);
        assert_eq!(itens[0].id, id);
        assert_eq!(itens[0].nome, "Editado");
        assert_eq!(itens[0].descricao, "");
        assert!(itens[0].ativo);
        assert_eq!(mudar_estado(&b, e, id, false).unwrap(), id);
        assert!(mudar_estado(&b, e, id, false).is_err());
        let inativos = listar(&b, e).unwrap().unwrap();
        assert_eq!(inativos[0].id, id);
        assert!(!inativos[0].ativo);
        let outro = criar(&b, e, "Editado", "0", "Outro").unwrap();
        assert!(mudar_estado(&b, e, id, true).is_err());
        assert_eq!(mudar_estado(&b, e, outro, false).unwrap(), outro);
        assert_eq!(mudar_estado(&b, e, id, true).unwrap(), id);
        let finais = listar(&b, e).unwrap().unwrap();
        assert_eq!(finais[0], itens[0]);
        assert!(!finais[1].ativo);
    }
}
