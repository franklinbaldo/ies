//! Tipos de processo oferecidos pelo cadastro simulado, com identidade no SQLite.
//! Observação real e hipóteses sintéticas devem permanecer identificadas pelo cenário.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipoDeProcesso {
    pub id: String,
    pub nome: String,
    pub id_assunto: String,
    pub assunto: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroCriacaoProcesso {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
}

fn validar(tipo: &TipoDeProcesso) -> bool {
    [&tipo.id, &tipo.id_assunto]
        .iter()
        .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        && [&tipo.nome, &tipo.assunto]
            .iter()
            .all(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
}

/// Registra uma escolha de tipo que a instalação ofereceu, sem criar processo.
///
/// # Errors
/// Recusa dados inválidos e preserva falhas SQLite.
pub fn registrar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: &TipoDeProcesso,
) -> Result<(), ErroCriacaoProcesso> {
    if cenario.is_empty() || !validar(tipo) {
        return Err(ErroCriacaoProcesso::DadoInvalido);
    }
    banco.execute(
        "INSERT INTO tipo_processo_simulado
         (origem, cenario, id_tipo, nome, id_assunto, assunto)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(origem, cenario, id_tipo) DO UPDATE SET
         nome=excluded.nome, id_assunto=excluded.id_assunto,
         assunto=excluded.assunto",
        params![
            instalacao.url_base(),
            cenario,
            tipo.id,
            tipo.nome,
            tipo.id_assunto,
            tipo.assunto
        ],
    )?;
    Ok(())
}

/// Nenhuma linha significa cenário de escolha não observado, não lista vazia.
///
/// # Errors
/// Propaga falhas de leitura do SQLite.
pub fn listar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> rusqlite::Result<Option<Vec<TipoDeProcesso>>> {
    let mut consulta = banco.prepare(
        "SELECT id_tipo, nome, id_assunto, assunto
         FROM tipo_processo_simulado WHERE origem=?1 AND cenario=?2
         ORDER BY id_tipo",
    )?;
    let tipos = consulta
        .query_map(params![instalacao.url_base(), cenario], |r| {
            Ok(TipoDeProcesso {
                id: r.get(0)?,
                nome: r.get(1)?,
                id_assunto: r.get(2)?,
                assunto: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((!tipos.is_empty()).then_some(tipos))
}

/// Identificador de tipo informado na URL não autoriza inventar uma escolha.
///
/// # Errors
/// Preserva erro SQLite.
pub fn consultar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<TipoDeProcesso>> {
    banco
        .query_row(
            "SELECT id_tipo, nome, id_assunto, assunto FROM tipo_processo_simulado
         WHERE origem=?1 AND cenario=?2 AND id_tipo=?3",
            params![instalacao.url_base(), cenario, id],
            |r| {
                Ok(TipoDeProcesso {
                    id: r.get(0)?,
                    nome: r.get(1)?,
                    id_assunto: r.get(2)?,
                    assunto: r.get(3)?,
                })
            },
        )
        .optional()
}

/// Associação cadastral, independente da sugestão do tipo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuntoDoProcesso {
    pub id: String,
    pub rotulo: String,
}

/// Interessado cadastral com identificador lexical e nome publicado.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InteressadoDoProcesso {
    pub id: String,
    pub nome: String,
}

/// Registro causal de uma criacao sintética. O ID/NUP nascem de UMA transacao.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Criado {
    pub id_procedimento: String,
    pub nup: String,
    pub id_tipo: String,
    pub tipo: String,
    pub assuntos: Vec<AssuntoDoProcesso>,
    pub interessados: Vec<InteressadoDoProcesso>,
    pub observacoes: String,
    pub especificacao: String,
    pub nivel: i64,
    pub hipotese_id: Option<String>,
    pub hipotese_nome: Option<String>,
    pub prioridade_id: Option<String>,
    pub prioridade_nome: Option<String>,
}

// A sequência da criação e o MAX+1 da duplicação compartilham o espaço de IDs.
fn reservar_identidade(
    banco: &Connection,
    origem: &str,
    cenario: &str,
    id_tipo: &str,
    especificacao: &str,
) -> Result<(i64, String, String), ErroCriacaoProcesso> {
    loop {
        banco.execute(
            "INSERT INTO processo_criado
             (origem, cenario, id_tipo, especificacao, nivel)
             VALUES (?1, ?2, ?3, ?4, 0)",
            params![origem, cenario, id_tipo, especificacao],
        )?;
        let sequencia = banco.last_insert_rowid();
        if sequencia > 999_999 {
            return Err(ErroCriacaoProcesso::DadoInvalido);
        }
        let id = format!("9{sequencia}");
        let nup = format!("00000.{sequencia:06}/2026-01");
        let ocupada: bool = banco.query_row(
            "SELECT EXISTS(SELECT 1 FROM sim_processo
                 WHERE origem=?1 AND cenario=?2 AND (id_procedimento=?3 OR nup=?4))
             OR EXISTS(SELECT 1 FROM processo_excluido
                 WHERE origem=?1 AND cenario=?2 AND (id_procedimento=?3 OR nup=?4))",
            params![origem, cenario, id, nup],
            |r| r.get(0),
        )?;
        if !ocupada {
            return Ok((sequencia, id, nup));
        }
        // Ainda não há associações nem identidade publicada para este cadastro.
        banco.execute("DELETE FROM processo_criado WHERE id=?1", [sequencia])?;
    }
}

/// Cria uma unica identidade na unidade ativa, com propriedades e abertura
/// compartilhadas com a arvore e o Controle. Esta hipotese aceita apenas
/// acesso publico, sem interessados: outras variantes seguem fechadas.
///
/// # Errors
/// Rejeita tipo ou entrada nao observada e propaga erros SQLite.
pub fn criar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_tipo: &str,
    especificacao: &str,
    unidade: &str,
) -> Result<Criado, ErroCriacaoProcesso> {
    criar_com_metadados(
        banco,
        instalacao,
        cenario,
        id_tipo,
        especificacao,
        unidade,
        &[],
        "",
    )
}

/// Como [`criar`], gravando também assuntos adicionais e observações iniciais.
///
/// # Errors
/// Rejeita tipo ou entrada nao observada e propaga erros SQLite.
#[allow(clippy::too_many_arguments)]
pub fn criar_com_metadados(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_tipo: &str,
    especificacao: &str,
    unidade: &str,
    assuntos_extras: &[(String, String)],
    observacoes: &str,
) -> Result<Criado, ErroCriacaoProcesso> {
    if cenario.is_empty()
        || unidade.trim().is_empty()
        || especificacao.trim().is_empty()
        || especificacao.chars().any(char::is_control)
        || especificacao.encode_utf16().count() > 250
        || observacoes.as_bytes().contains(&0)
        || observacoes.encode_utf16().count() > 1000
    {
        return Err(ErroCriacaoProcesso::DadoInvalido);
    }
    let tx = banco.unchecked_transaction()?;
    let tipo =
        consultar(&tx, instalacao, cenario, id_tipo)?.ok_or(ErroCriacaoProcesso::DadoInvalido)?;
    let origem = instalacao.url_base();
    let (sequencia, id_procedimento, nup) =
        reservar_identidade(&tx, &origem, cenario, id_tipo, especificacao)?;
    let mut assuntos = vec![AssuntoDoProcesso {
        id: tipo.id_assunto,
        rotulo: tipo.assunto,
    }];
    for (id_extra, rotulo_extra) in assuntos_extras {
        if !assuntos.iter().any(|a| a.id == *id_extra) {
            assuntos.push(AssuntoDoProcesso {
                id: id_extra.clone(),
                rotulo: rotulo_extra.clone(),
            });
        }
    }
    for (pos, assunto) in assuntos.iter().enumerate() {
        tx.execute(
            "INSERT INTO processo_criado_assunto
             (id_processo, posicao, id_assunto, assunto)
             VALUES (?1, ?2, ?3, ?4)",
            params![sequencia, pos as i64, assunto.id, assunto.rotulo],
        )?;
    }
    tx.execute(
        "UPDATE processo_criado SET id_procedimento=?1, observacoes=?2 WHERE id=?3",
        params![id_procedimento, observacoes, sequencia],
    )?;
    tx.execute(
        "INSERT INTO sim_processo
         (origem, cenario, id_procedimento, nup, unidade)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![origem, cenario, id_procedimento, nup, unidade],
    )?;
    tx.execute(
        "INSERT INTO processo_simulado
         (origem, cenario, id_procedimento, anotacao_origem)
         VALUES (?1, ?2, ?3, NULL)",
        params![origem, cenario, id_procedimento],
    )?;
    tx.execute(
        "INSERT INTO processo_abertura
         (origem, cenario, id_procedimento, posicao, unidade)
         VALUES (?1, ?2, ?3, 0, ?4)",
        params![origem, cenario, id_procedimento, unidade],
    )?;
    tx.commit()?;
    Ok(Criado {
        id_procedimento,
        nup,
        id_tipo: tipo.id,
        tipo: tipo.nome,
        assuntos,
        interessados: Vec::new(),
        observacoes: observacoes.to_owned(),
        especificacao: especificacao.to_owned(),
        nivel: 0,
        hipotese_id: None,
        hipotese_nome: None,
        prioridade_id: None,
        prioridade_nome: None,
    })
}

/// Relê a identidade e propriedades do processo criado a partir do SQLite.
/// Nenhuma correspondencia retorna None: ausencia nao cria documento ficticio.
///
/// # Errors
/// Preserva falhas de leitura SQLite.
pub fn ler_criado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<Option<Criado>> {
    let cadastro = banco
        .query_row(
            "SELECT c.id, c.id_procedimento, p.nup, t.id_tipo, t.nome,
                    c.especificacao, c.observacoes, c.nivel, c.hipotese_id, c.hipotese_nome,
                    c.prioridade_id, c.prioridade_nome
             FROM processo_criado c
             JOIN sim_processo p ON p.origem=c.origem AND p.cenario=c.cenario
               AND p.id_procedimento=c.id_procedimento
             JOIN tipo_processo_simulado t ON t.origem=c.origem AND t.cenario=c.cenario
               AND t.id_tipo=c.id_tipo
             WHERE c.origem=?1 AND c.cenario=?2 AND c.id_procedimento=?3",
            params![instalacao.url_base(), cenario, id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    Criado {
                        id_procedimento: r.get(1)?,
                        nup: r.get(2)?,
                        id_tipo: r.get(3)?,
                        tipo: r.get(4)?,
                        especificacao: r.get(5)?,
                        observacoes: r.get(6)?,
                        nivel: r.get(7)?,
                        hipotese_id: r.get(8)?,
                        hipotese_nome: r.get(9)?,
                        prioridade_id: r.get(10)?,
                        prioridade_nome: r.get(11)?,
                        assuntos: Vec::new(),
                        interessados: Vec::new(),
                    },
                ))
            },
        )
        .optional()?;
    let Some((id_cadastro, mut criado)) = cadastro else {
        return Ok(None);
    };
    let mut assuntos = banco.prepare(
        "SELECT id_assunto, assunto FROM processo_criado_assunto
         WHERE id_processo=?1 ORDER BY posicao",
    )?;
    criado.assuntos = assuntos
        .query_map([id_cadastro], |r| {
            Ok(AssuntoDoProcesso {
                id: r.get(0)?,
                rotulo: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut interessados = banco.prepare(
        "SELECT id_interessado, nome FROM processo_criado_interessado
         WHERE id_processo=?1 ORDER BY posicao",
    )?;
    criado.interessados = interessados
        .query_map([id_cadastro], |r| {
            Ok(InteressadoDoProcesso {
                id: r.get(0)?,
                nome: r.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(criado))
}

/// Atualiza a prioridade de processo sintético existente.
///
/// # Errors
/// Propaga falhas de escrita do SQLite.
pub fn definir_prioridade(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
    prioridade: Option<(&str, &str)>,
) -> rusqlite::Result<()> {
    let (id, nome) = match prioridade {
        Some((id, nome)) => (Some(id), Some(nome)),
        None => (None, None),
    };
    banco.execute(
        "UPDATE processo_criado SET prioridade_id=?1, prioridade_nome=?2
         WHERE origem=?3 AND cenario=?4 AND id_procedimento=?5",
        params![id, nome, instalacao.url_base(), cenario, id_procedimento],
    )?;
    Ok(())
}

#[cfg(test)]
#[path = "criacao_processo/tests.rs"]
mod tests;
