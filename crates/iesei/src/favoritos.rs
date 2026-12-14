//! Favoritos (Modelos / Protocolos Modelo) registrados para a unidade no SQLite do anti-IES.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FavoritoSimulado {
    pub id: String,
    pub protocolo: String,
    pub tipo: String,
    pub usuario: String,
    pub data: String,
    pub descricao: String,
    pub grupo: String,
}

/// Registra ou substitui um favorito simulado na unidade.
///
/// # Errors
/// Propaga falha SQLite.
pub fn registrar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    item: &FavoritoSimulado,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT OR REPLACE INTO sim_favorito
         (origem, cenario, unidade, id_favorito, protocolo, tipo, usuario, data, descricao, grupo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            instalacao.url_base(),
            cenario,
            unidade,
            item.id,
            item.protocolo,
            item.tipo,
            item.usuario,
            item.data,
            item.descricao,
            item.grupo,
        ],
    )?;
    Ok(())
}

/// Lista todos os favoritos simulados da unidade ordenados numericamente por ID descendente.
///
/// # Errors
/// Propaga falha SQLite.
pub fn listar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Vec<FavoritoSimulado>> {
    let mut stmt = banco.prepare(
        "SELECT id_favorito, protocolo, tipo, usuario, data, descricao, grupo
         FROM sim_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3
         ORDER BY CAST(id_favorito AS INTEGER) DESC, id_favorito DESC",
    )?;
    let linhas = stmt.query_map(params![instalacao.url_base(), cenario, unidade], |linha| {
        Ok(FavoritoSimulado {
            id: linha.get(0)?,
            protocolo: linha.get(1)?,
            tipo: linha.get(2)?,
            usuario: linha.get(3)?,
            data: linha.get(4)?,
            descricao: linha.get(5)?,
            grupo: linha.get(6)?,
        })
    })?;
    linhas.collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrupoFavoritoSimulado {
    pub id: String,
    pub nome: String,
}

/// Busca um favorito simulado pelo ID.
///
/// # Errors
/// Propaga falha SQLite.
pub fn obter(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
) -> rusqlite::Result<Option<FavoritoSimulado>> {
    let mut stmt = banco.prepare(
        "SELECT id_favorito, protocolo, tipo, usuario, data, descricao, grupo
         FROM sim_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_favorito = ?4",
    )?;
    let mut rows = stmt.query_map(
        params![instalacao.url_base(), cenario, unidade, id],
        |linha| {
            Ok(FavoritoSimulado {
                id: linha.get(0)?,
                protocolo: linha.get(1)?,
                tipo: linha.get(2)?,
                usuario: linha.get(3)?,
                data: linha.get(4)?,
                descricao: linha.get(5)?,
                grupo: linha.get(6)?,
            })
        },
    )?;
    rows.next().transpose()
}

/// Cria um novo favorito simulado com ID sequencial e retorna o item gravado.
///
/// # Errors
/// Propaga falha SQLite.
#[allow(clippy::too_many_arguments)]
pub fn criar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    protocolo: &str,
    tipo: &str,
    usuario: &str,
    data: &str,
    descricao: &str,
    grupo: &str,
) -> rusqlite::Result<FavoritoSimulado> {
    let proximo: i64 = banco.query_row(
        "SELECT COALESCE(MAX(CAST(id_favorito AS INTEGER)), 0) + 1
         FROM sim_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3",
        params![instalacao.url_base(), cenario, unidade],
        |row| row.get(0),
    )?;
    let item = FavoritoSimulado {
        id: proximo.to_string(),
        protocolo: protocolo.to_owned(),
        tipo: tipo.to_owned(),
        usuario: usuario.to_owned(),
        data: data.to_owned(),
        descricao: descricao.to_owned(),
        grupo: grupo.to_owned(),
    };
    registrar(banco, instalacao, cenario, unidade, &item)?;
    Ok(item)
}

/// Atualiza descrição e grupo de um favorito simulado existente.
///
/// # Errors
/// Propaga falha SQLite.
pub fn alterar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
    descricao: &str,
    grupo: &str,
) -> rusqlite::Result<bool> {
    let linhas = banco.execute(
        "UPDATE sim_favorito SET descricao = ?5, grupo = ?6
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_favorito = ?4",
        params![
            instalacao.url_base(),
            cenario,
            unidade,
            id,
            descricao,
            grupo
        ],
    )?;
    Ok(linhas > 0)
}

/// Exclui um favorito simulado pelo ID.
///
/// # Errors
/// Propaga falha SQLite.
pub fn excluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
) -> rusqlite::Result<bool> {
    let linhas = banco.execute(
        "DELETE FROM sim_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_favorito = ?4",
        params![instalacao.url_base(), cenario, unidade, id],
    )?;
    Ok(linhas > 0)
}

/// Registra ou substitui um grupo de favoritos simulado na unidade.
///
/// # Errors
/// Propaga falha SQLite.
pub fn registrar_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    grupo: &GrupoFavoritoSimulado,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT OR REPLACE INTO sim_grupo_favorito
         (origem, cenario, unidade, id_grupo, nome)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            instalacao.url_base(),
            cenario,
            unidade,
            grupo.id,
            grupo.nome
        ],
    )?;
    Ok(())
}

/// Lista todos os grupos de favoritos simulados ordenados por nome ascendente.
///
/// # Errors
/// Propaga falha SQLite.
pub fn listar_grupos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Vec<GrupoFavoritoSimulado>> {
    let mut stmt = banco.prepare(
        "SELECT id_grupo, nome
         FROM sim_grupo_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3
         ORDER BY LOWER(nome) ASC, CAST(id_grupo AS INTEGER) ASC",
    )?;
    let linhas = stmt.query_map(params![instalacao.url_base(), cenario, unidade], |linha| {
        Ok(GrupoFavoritoSimulado {
            id: linha.get(0)?,
            nome: linha.get(1)?,
        })
    })?;
    linhas.collect()
}

/// Cria um novo grupo de favoritos simulado na unidade.
///
/// # Errors
/// Propaga falha SQLite (incluindo unicidade de nome).
pub fn criar_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    nome: &str,
) -> rusqlite::Result<GrupoFavoritoSimulado> {
    let proximo: i64 = banco.query_row(
        "SELECT COALESCE(MAX(CAST(id_grupo AS INTEGER)), 0) + 1
         FROM sim_grupo_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3",
        params![instalacao.url_base(), cenario, unidade],
        |row| row.get(0),
    )?;
    let grupo = GrupoFavoritoSimulado {
        id: proximo.to_string(),
        nome: nome.to_owned(),
    };
    registrar_grupo(banco, instalacao, cenario, unidade, &grupo)?;
    Ok(grupo)
}

/// Atualiza o nome de um grupo de favoritos simulado e propaga para favoritos vinculados.
///
/// # Errors
/// Propaga falha SQLite.
pub fn alterar_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
    novo_nome: &str,
) -> rusqlite::Result<bool> {
    let antigo: Option<String> = banco
        .query_row(
            "SELECT nome FROM sim_grupo_favorito
             WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_grupo = ?4",
            params![instalacao.url_base(), cenario, unidade, id],
            |r| r.get(0),
        )
        .ok();
    let Some(antigo) = antigo else {
        return Ok(false);
    };
    banco.execute(
        "UPDATE sim_grupo_favorito SET nome = ?5
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_grupo = ?4",
        params![instalacao.url_base(), cenario, unidade, id, novo_nome],
    )?;
    banco.execute(
        "UPDATE sim_favorito SET grupo = ?5
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND grupo = ?4",
        params![instalacao.url_base(), cenario, unidade, antigo, novo_nome],
    )?;
    Ok(true)
}

/// Exclui um grupo de favoritos simulado pelo ID.
///
/// # Errors
/// Propaga falha SQLite.
pub fn excluir_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
) -> rusqlite::Result<bool> {
    let linhas = banco.execute(
        "DELETE FROM sim_grupo_favorito
         WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3 AND id_grupo = ?4",
        params![instalacao.url_base(), cenario, unidade, id],
    )?;
    Ok(linhas > 0)
}
