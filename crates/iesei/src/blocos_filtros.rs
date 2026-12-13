//! Filtros sintéticos da listagem de blocos no banco de testes.
use crate::blocos::{Linha, Pagina, Tipo};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiltroLista {
    pub palavras: String,
    pub grupo: String,
    pub estados: Vec<String>,
}

/// Associa um bloco listado a um grupo sintético para ensaios de filtro.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn associar_grupo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    id_grupo: &str,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT INTO sim_bloco_linha_grupo (origem, cenario, tipo, numero, id_grupo)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(origem, cenario, tipo, numero)
         DO UPDATE SET id_grupo = excluded.id_grupo",
        params![
            instalacao.url_base(),
            cenario,
            tipo.nome(),
            numero,
            id_grupo
        ],
    )?;
    Ok(())
}

/// Persiste ou limpa (`None`) o filtro ativo da sessão simulada.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn gravar_filtro(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    filtro: Option<&FiltroLista>,
) -> rusqlite::Result<()> {
    let origem = instalacao.url_base();
    let tipo_nome = tipo.nome();
    match filtro {
        None => {
            tx.execute(
                "DELETE FROM sim_bloco_filtro_sessao WHERE origem=?1 AND cenario=?2 AND tipo=?3",
                params![origem, cenario, tipo_nome],
            )?;
        }
        Some(f) => {
            let estados = f.estados.join("|");
            tx.execute(
                "INSERT INTO sim_bloco_filtro_sessao (origem, cenario, tipo, palavras, grupo, estados)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(origem, cenario, tipo) DO UPDATE SET
                   palavras = excluded.palavras,
                   grupo = excluded.grupo,
                   estados = excluded.estados",
                params![origem, cenario, tipo_nome, f.palavras, f.grupo, estados],
            )?;
        }
    }
    Ok(())
}

/// Lê o filtro ativo da sessão simulada, se houver.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn ler_filtro(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
) -> rusqlite::Result<Option<FiltroLista>> {
    banco
        .query_row(
            "SELECT palavras, grupo, estados FROM sim_bloco_filtro_sessao
             WHERE origem=?1 AND cenario=?2 AND tipo=?3",
            params![instalacao.url_base(), cenario, tipo.nome()],
            |r| {
                let palavras: String = r.get(0)?;
                let grupo: String = r.get(1)?;
                let estados_raw: String = r.get(2)?;
                let estados = if estados_raw.is_empty() {
                    Vec::new()
                } else {
                    estados_raw.split('|').map(str::to_owned).collect()
                };
                Ok(FiltroLista {
                    palavras,
                    grupo,
                    estados,
                })
            },
        )
        .optional()
}

/// Filtra todas as linhas registradas para `(origem, cenario, tipo)` e pagina.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn listar_filtrado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero_pagina: usize,
    filtro: &FiltroLista,
) -> rusqlite::Result<(Vec<usize>, Pagina)> {
    let origem = instalacao.url_base();
    let tipo_nome = tipo.nome();
    let tamanho_pagina: usize = banco
        .query_row(
            "SELECT COUNT(*) FROM sim_bloco_linha
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND pagina=1",
            params![origem, cenario, tipo_nome],
            |r| r.get::<_, i64>(0),
        )
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0)
        .unwrap_or(50);

    let mut stmt_grupos = banco.prepare(
        "SELECT numero, id_grupo FROM sim_bloco_linha_grupo
         WHERE origem=?1 AND cenario=?2 AND tipo=?3",
    )?;
    let mapa_grupos: HashMap<String, String> = stmt_grupos
        .query_map(params![origem, cenario, tipo_nome], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    let mut stmt_linhas = banco.prepare(
        "SELECT numero, estado, descricao FROM sim_bloco_linha
         WHERE origem=?1 AND cenario=?2 AND tipo=?3
         ORDER BY pagina, posicao",
    )?;
    let todas = stmt_linhas
        .query_map(params![origem, cenario, tipo_nome], |r| {
            Ok(Linha {
                numero: r.get(0)?,
                estado: r.get(1)?,
                descricao: r.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    let busca = filtro.palavras.trim().to_lowercase();
    let filtradas: Vec<Linha> = todas
        .into_iter()
        .filter(|linha| {
            if !filtro.estados.iter().any(|e| e == &linha.estado) {
                return false;
            }
            if !busca.is_empty()
                && !linha.descricao.to_lowercase().contains(&busca)
                && !linha.numero.to_lowercase().contains(&busca)
            {
                return false;
            }
            match filtro.grupo.as_str() {
                "" => true,
                "null" => !mapa_grupos.contains_key(&linha.numero),
                id_alvo => mapa_grupos
                    .get(&linha.numero)
                    .is_some_and(|g| g == id_alvo),
            }
        })
        .collect();

    let total = filtradas.len();
    if total == 0 {
        return Ok((
            vec![1],
            Pagina {
                tipo,
                total: 0,
                faixa: None,
                linhas: Vec::new(),
            },
        ));
    }
    let total_paginas = total.div_ceil(tamanho_pagina);
    let observadas: Vec<usize> = (1..=total_paginas).collect();
    if numero_pagina == 0 || numero_pagina > total_paginas {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let inicio_idx = (numero_pagina - 1) * tamanho_pagina;
    let fim_idx = (inicio_idx + tamanho_pagina).min(total);
    let linhas = filtradas[inicio_idx..fim_idx].to_vec();
    let pagina = Pagina {
        tipo,
        total,
        faixa: Some((inicio_idx + 1, fim_idx)),
        linhas,
    };
    Ok((observadas, pagina))
}
