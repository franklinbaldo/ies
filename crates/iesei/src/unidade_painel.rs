//! Quadros observados do Painel de Controle da unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quadro {
    pub titulo: String,
    pub rotulo: String,
    pub colunas: Vec<String>,
    pub linhas: Vec<Linha>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Linha {
    pub rotulo: String,
    pub valores: Vec<String>,
}

fn valido(quadros: &[Quadro]) -> bool {
    !quadros.is_empty()
        && quadros.iter().all(|quadro| {
            !quadro.titulo.trim().is_empty()
                && !quadro.rotulo.trim().is_empty()
                && !quadro.colunas.is_empty()
                && quadro.linhas.iter().all(|linha| {
                    !linha.rotulo.trim().is_empty()
                        && (linha.valores.is_empty() || linha.valores.len() == quadro.colunas.len())
                })
        })
}

/// Guarda os quadros de uma unidade na ordem exibida.
///
/// # Errors
/// Retorna erro se o escopo ou os quadros forem inválidos, ou se o SQLite falhar.
pub fn guardar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    quadros: &[Quadro],
) -> rusqlite::Result<()> {
    if cenario.trim().is_empty() || unidade.trim().is_empty() || !valido(quadros) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let dados = serde_json::to_string(quadros).map_err(|_| rusqlite::Error::InvalidQuery)?;
    banco.execute(
        "INSERT INTO painel_unidade (origem, cenario, unidade, quadros) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (origem, cenario, unidade) DO UPDATE SET quadros = excluded.quadros",
        params![origem.url_base(), cenario, unidade, dados],
    )?;
    Ok(())
}

/// Consulta os quadros observados da unidade.
///
/// # Errors
/// Propaga erro do SQLite e recusa observações inconsistentes.
pub fn ler(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<Option<Vec<Quadro>>> {
    let dados: Option<String> = banco.query_row(
        "SELECT quadros FROM painel_unidade WHERE origem = ?1 AND cenario = ?2 AND unidade = ?3",
        params![origem.url_base(), cenario, unidade],
        |r| r.get(0),
    ).optional()?;
    dados
        .map(|dados| {
            let quadros: Vec<Quadro> =
                serde_json::from_str(&dados).map_err(|_| rusqlite::Error::InvalidQuery)?;
            if !valido(&quadros) {
                return Err(rusqlite::Error::InvalidQuery);
            }
            Ok(quadros)
        })
        .transpose()
}
