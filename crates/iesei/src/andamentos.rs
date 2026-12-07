//! Estado observado do histórico de processo no SQLite efêmero.
//! Ausência de observação não significa histórico vazio.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linha {
    pub ocorrido_em: String,
    pub unidade: String,
    pub usuario: String,
    pub descricao: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Historico {
    pub total_declarado: u64,
    pub linhas: Vec<Linha>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroAndamentos {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
}

fn valido(id: &str, historico: &Historico) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| b.is_ascii_digit())
        && !historico.linhas.is_empty()
        && usize::try_from(historico.total_declarado)
            .is_ok_and(|total| total >= historico.linhas.len())
        && historico.linhas.iter().all(|linha| {
            !linha.ocorrido_em.trim().is_empty()
                && !linha.descricao.trim().is_empty()
                && !linha.unidade.trim().is_empty()
                && !linha.usuario.trim().is_empty()
        })
}

/// Persiste exatamente as linhas observadas, em ordem, com substituição atômica.
///
/// # Errors
/// Preserva a causa SQLite ou recusa observação inconsistente.
pub fn guardar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    historico: &Historico,
) -> Result<(), ErroAndamentos> {
    let tx = banco.unchecked_transaction()?;
    guardar_no_banco(&tx, instalacao, cenario, id, historico)?;
    tx.commit()?;
    Ok(())
}

fn guardar_no_banco(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    historico: &Historico,
) -> Result<(), ErroAndamentos> {
    if cenario.is_empty() || !valido(id, historico) {
        return Err(ErroAndamentos::DadoInvalido);
    }
    let origem = instalacao.url_base();
    let total =
        i64::try_from(historico.total_declarado).map_err(|_| ErroAndamentos::DadoInvalido)?;
    banco.execute(
        "INSERT INTO andamento_historico (origem, cenario, id_procedimento, total_declarado)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (origem, cenario, id_procedimento) DO UPDATE SET
         total_declarado=excluded.total_declarado",
        params![origem, cenario, id, total],
    )?;
    banco.execute(
        "DELETE FROM andamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        params![origem, cenario, id],
    )?;
    for (posicao, linha) in historico.linhas.iter().enumerate() {
        banco.execute(
            "INSERT INTO andamento_linha
             (origem, cenario, id_procedimento, posicao, ocorrido_em, unidade, usuario, descricao)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                origem,
                cenario,
                id,
                i64::try_from(posicao).map_err(|_| ErroAndamentos::DadoInvalido)?,
                linha.ocorrido_em,
                linha.unidade,
                linha.usuario,
                linha.descricao,
            ],
        )?;
    }
    Ok(())
}

/// Acrescenta uma linha ao histórico observado, preservando todas as anteriores.
/// O simulador é sequencial e a linha nova explicita metadados sintéticos.
///
/// # Errors
/// Propaga causas SQLite ou recusa observação incoerente.
pub fn acrescentar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    linha: Linha,
) -> Result<(), ErroAndamentos> {
    acrescentar_com(banco, instalacao, cenario, id, |_, _| Ok(linha))
}

/// Registra a correspondência sintética sem guardar endereços ou a mensagem.
///
/// # Errors
/// Propaga falhas SQLite e recusa histórico incompleto.
pub fn acrescentar_correspondencia(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<(), ErroAndamentos> {
    acrescentar_com(banco, instalacao, cenario, id, |historico, numero| {
        if historico.total_declarado != historico.linhas.len() as u64 {
            return Err(ErroAndamentos::DadoInvalido);
        }
        let anterior = historico
            .linhas
            .first()
            .ok_or(ErroAndamentos::DadoInvalido)?;
        Ok(Linha {
            ocorrido_em: "09/11/2026 10:01".to_owned(),
            unidade: anterior.unidade.clone(),
            usuario: anterior.usuario.clone(),
            descricao: format!("Envio de correspondência eletrônica {numero} (E-mail)"),
        })
    })
}

fn acrescentar_com(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    linha: impl FnOnce(&Historico, u64) -> Result<Linha, ErroAndamentos>,
) -> Result<(), ErroAndamentos> {
    // Serializa escritores antes da leitura, evitando atualizações perdidas.
    let tx = rusqlite::Transaction::new_unchecked(banco, rusqlite::TransactionBehavior::Immediate)?;
    let Some(mut historico) = ler(&tx, instalacao, cenario, id)? else {
        return Err(ErroAndamentos::DadoInvalido);
    };
    let total = historico
        .total_declarado
        .checked_add(1)
        .ok_or(ErroAndamentos::DadoInvalido)?;
    let nova = linha(&historico, total)?;
    historico.total_declarado = total;
    historico.linhas.insert(0, nova);
    guardar_no_banco(&tx, instalacao, cenario, id, &historico)?;
    tx.commit()?;
    Ok(())
}

/// Reconstrói somente a observação presente e validada.
///
/// # Errors
/// Preserva o erro SQLite e recusa linhas corrompidas.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<Option<Historico>, ErroAndamentos> {
    let origem = instalacao.url_base();
    let total: Option<i64> = banco
        .query_row(
            "SELECT total_declarado FROM andamento_historico
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
            params![origem, cenario, id],
            |linha| linha.get(0),
        )
        .optional()?;
    let Some(total) = total else {
        return Ok(None);
    };
    let mut stmt = banco.prepare(
        "SELECT ocorrido_em, unidade, usuario, descricao FROM andamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3
         ORDER BY posicao",
    )?;
    let linhas = stmt
        .query_map(params![origem, cenario, id], |linha| {
            Ok(Linha {
                ocorrido_em: linha.get(0)?,
                unidade: linha.get(1)?,
                usuario: linha.get(2)?,
                descricao: linha.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let total_declarado = u64::try_from(total).map_err(|_| ErroAndamentos::DadoInvalido)?;
    let historico = Historico {
        total_declarado,
        linhas,
    };
    if !valido(id, &historico) {
        return Err(ErroAndamentos::DadoInvalido);
    }
    Ok(Some(historico))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes;

    #[test]
    fn nao_confunde_ausencia_com_historico_observado_e_regrava_idempotente() {
        let banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        assert!(ler(&banco, &origem, "cena", "10").unwrap().is_none());
        let historico = Historico {
            total_declarado: 1,
            linhas: vec![Linha {
                ocorrido_em: "09/11/2026 10:00".into(),
                unidade: "TESTE".into(),
                usuario: "aluno".into(),
                descricao: "Anterior".into(),
            }],
        };
        guardar(&banco, &origem, "cena", "10", &historico).unwrap();
        guardar(&banco, &origem, "cena", "10", &historico).unwrap();
        assert_eq!(ler(&banco, &origem, "cena", "10").unwrap(), Some(historico));
        assert!(ler(&banco, &origem, "outra", "10").unwrap().is_none());
        assert!(ler(&banco, &origem, "cena", "11").unwrap().is_none());
    }

    #[test]
    fn dados_parciais_ou_inconsistentes_nao_viram_historico_completo() {
        let banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let incompleto = Historico {
            total_declarado: 0,
            linhas: vec![],
        };
        assert!(matches!(
            guardar(&banco, &origem, "cena", "10", &incompleto),
            Err(ErroAndamentos::DadoInvalido)
        ));
        assert!(ler(&banco, &origem, "cena", "10").unwrap().is_none());
    }
}
