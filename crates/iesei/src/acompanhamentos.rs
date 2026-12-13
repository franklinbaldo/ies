//! Acompanhamentos especiais observados por processo e unidade no SQLite de testes.
//! Hipótese estrutural (BDD-348-01/03 e inclusão #254); não é leitura de SEI ao vivo.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acompanhamento {
    pub id: String,
    pub grupo: String,
    pub observacao: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observacao {
    pub itens: Vec<Acompanhamento>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroAcompanhamentos {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
    ProcessoNaoObservado,
}

fn id_valido(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())
}

fn valida(observacao: &Observacao) -> bool {
    observacao.itens.iter().enumerate().all(|(i, atual)| {
        id_valido(&atual.id)
            && !observacao
                .itens
                .iter()
                .take(i)
                .any(|anterior| anterior.id == atual.id)
    })
}

fn registrar_maior_id(
    tx: &Transaction<'_>,
    origem: &str,
    cenario: &str,
    processo: &str,
    unidade: &str,
) -> rusqlite::Result<()> {
    tx.execute(
        "INSERT INTO processo_acompanhamento_sequencia (origem, cenario, ultimo_id)
         SELECT ?1, ?2, COALESCE(MAX(CAST(id_acompanhamento AS INTEGER)), 0)
         FROM processo_acompanhamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         ON CONFLICT(origem, cenario) DO UPDATE SET ultimo_id =
           MAX(processo_acompanhamento_sequencia.ultimo_id, excluded.ultimo_id)",
        params![origem, cenario, processo, unidade],
    )?;
    Ok(())
}

/// Registra a página observada, inclusive a lista explicitamente vazia.
/// A ausência dessa fotografia no banco não afirma nenhum acompanhamento.
///
/// # Errors
/// Recusa estado sem processo aberto ou preserva o erro SQLite original.
pub fn registrar(
    banco: &mut Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    observacao: &Observacao,
) -> Result<(), ErroAcompanhamentos> {
    if cenario.is_empty() || !id_valido(id) || unidade.is_empty() || !valida(observacao) {
        return Err(ErroAcompanhamentos::DadoInvalido);
    }
    let tx = banco.transaction()?;
    let aberto: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_abertura
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4)",
        params![origem.url_base(), cenario, id, unidade],
        |linha| linha.get(0),
    )?;
    if !aberto {
        return Err(ErroAcompanhamentos::ProcessoNaoObservado);
    }
    tx.execute(
        "INSERT INTO processo_acompanhamentos_observados
         (origem, cenario, id_procedimento, unidade) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (origem, cenario, id_procedimento, unidade) DO NOTHING",
        params![origem.url_base(), cenario, id, unidade],
    )?;
    tx.execute(
        "DELETE FROM processo_acompanhamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem.url_base(), cenario, id, unidade],
    )?;
    for (posicao, item) in observacao.itens.iter().enumerate() {
        let posicao = i64::try_from(posicao).map_err(|_| ErroAcompanhamentos::DadoInvalido)?;
        tx.execute(
            "INSERT INTO processo_acompanhamento_linha
             (origem, cenario, id_procedimento, unidade, posicao,
              id_acompanhamento, grupo, observacao)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                origem.url_base(),
                cenario,
                id,
                unidade,
                posicao,
                item.id,
                item.grupo,
                item.observacao
            ],
        )?;
    }
    registrar_maior_id(&tx, &origem.url_base(), cenario, id, unidade)?;
    tx.commit()?;
    Ok(())
}

/// Distingue observação ausente de lista observada vazia, sem inventar linhas.
///
/// # Errors
/// Propaga erros SQLite e recusa linhas armazenadas com identidade inválida.
pub fn ler(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<Option<Observacao>, ErroAcompanhamentos> {
    let existe: bool = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_acompanhamentos_observados
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4)",
        params![origem.url_base(), cenario, id, unidade],
        |linha| linha.get(0),
    )?;
    if !existe {
        return Ok(None);
    }
    let mut consulta = banco.prepare(
        "SELECT id_acompanhamento, grupo, observacao
         FROM processo_acompanhamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
         ORDER BY posicao",
    )?;
    let itens = consulta
        .query_map(params![origem.url_base(), cenario, id, unidade], |linha| {
            Ok(Acompanhamento {
                id: linha.get(0)?,
                grupo: linha.get(1)?,
                observacao: linha.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let observacao = Observacao { itens };
    if !valida(&observacao) {
        return Err(ErroAcompanhamentos::DadoInvalido);
    }
    Ok(Some(observacao))
}

/// Remove uma única identidade já observada sem apagar os demais grupos.
/// Retorna false quando a linha não existe, inclusive em segundo envio.
///
/// # Errors
/// Propaga falha SQLite; recusa identidades inválidas ou fotografia ausente.
pub fn retirar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    id_alvo: &str,
) -> Result<bool, ErroAcompanhamentos> {
    if cenario.is_empty() || unidade.is_empty() || !id_valido(id) || !id_valido(id_alvo) {
        return Err(ErroAcompanhamentos::DadoInvalido);
    }
    if ler(banco, origem, cenario, id, unidade)?.is_none() {
        return Err(ErroAcompanhamentos::ProcessoNaoObservado);
    }
    let removidos = banco.execute(
        "DELETE FROM processo_acompanhamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3
           AND unidade=?4 AND id_acompanhamento=?5",
        params![origem.url_base(), cenario, id, unidade, id_alvo],
    )?;
    Ok(removidos == 1)
}

/// Atualiza grupo e observação de uma linha existente na mesma unidade.
///
/// # Errors
/// Propaga falha SQLite; recusa identidades inválidas ou fotografia ausente.
#[allow(clippy::too_many_arguments)]
pub fn alterar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    id_alvo: &str,
    grupo: &str,
    observacao: &str,
) -> Result<bool, ErroAcompanhamentos> {
    if cenario.is_empty() || unidade.is_empty() || !id_valido(id) || !id_valido(id_alvo) {
        return Err(ErroAcompanhamentos::DadoInvalido);
    }
    if ler(banco, origem, cenario, id, unidade)?.is_none() {
        return Err(ErroAcompanhamentos::ProcessoNaoObservado);
    }
    let atualizados = banco.execute(
        "UPDATE processo_acompanhamento_linha
         SET grupo=?6, observacao=?7
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3
           AND unidade=?4 AND id_acompanhamento=?5",
        params![
            origem.url_base(),
            cenario,
            id,
            unidade,
            id_alvo,
            grupo,
            observacao
        ],
    )?;
    Ok(atualizados == 1)
}

/// Grupo publicado no `selGrupoAcompanhamento` do cadastro (hipótese sintética).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrupoDeAcompanhamento {
    pub id: String,
    pub nome: String,
}

/// Semeia os grupos que o cadastro da unidade oferece.
///
/// # Errors
/// Propaga a falha SQLite, inclusive identidade ou nome repetidos.
pub fn oferecer_grupos(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    grupos: &[GrupoDeAcompanhamento],
) -> Result<(), ErroAcompanhamentos> {
    for grupo in grupos {
        banco.execute(
            "INSERT INTO processo_acompanhamento_grupo
             (origem, cenario, unidade, id_grupo, nome) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![origem.url_base(), cenario, unidade, grupo.id, grupo.nome],
        )?;
    }
    Ok(())
}

/// Grupos oferecidos à unidade, na ordem numérica da identidade.
///
/// # Errors
/// Propaga a falha SQLite.
pub fn grupos(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Result<Vec<GrupoDeAcompanhamento>, ErroAcompanhamentos> {
    let mut consulta = banco.prepare(
        "SELECT id_grupo, nome FROM processo_acompanhamento_grupo
         WHERE origem=?1 AND cenario=?2 AND unidade=?3
         ORDER BY CAST(id_grupo AS INTEGER)",
    )?;
    let grupos = consulta
        .query_map(params![origem.url_base(), cenario, unidade], |linha| {
            Ok(GrupoDeAcompanhamento {
                id: linha.get(0)?,
                nome: linha.get(1)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(grupos)
}

/// Acrescenta uma linha ao fim da fotografia já observada e devolve a
/// identidade nova, única no cenário.
///
/// # Errors
/// Recusa fotografia ausente e propaga a falha SQLite.
pub fn incluir(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    grupo: &str,
    observacao: &str,
) -> Result<String, ErroAcompanhamentos> {
    if cenario.is_empty() || unidade.is_empty() || !id_valido(id) {
        return Err(ErroAcompanhamentos::DadoInvalido);
    }
    // Serializa alocações e preserva o contador mesmo quando linhas são removidas.
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    if ler(&tx, origem, cenario, id, unidade)?.is_none() {
        return Err(ErroAcompanhamentos::ProcessoNaoObservado);
    }
    let novo: Option<i64> = tx
        .query_row(
            "INSERT INTO processo_acompanhamento_sequencia (origem, cenario, ultimo_id)
             VALUES (?1, ?2, 1)
             ON CONFLICT(origem, cenario) DO UPDATE SET ultimo_id=ultimo_id+1
             WHERE ultimo_id < 9223372036854775807
             RETURNING ultimo_id",
            params![origem.url_base(), cenario],
            |linha| linha.get(0),
        )
        .optional()?;
    let novo = novo.ok_or(ErroAcompanhamentos::DadoInvalido)?;
    let posicao: i64 = tx.query_row(
        "SELECT COALESCE(MAX(posicao) + 1, 0) FROM processo_acompanhamento_linha
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem.url_base(), cenario, id, unidade],
        |linha| linha.get(0),
    )?;
    let novo = novo.to_string();
    tx.execute(
        "INSERT INTO processo_acompanhamento_linha
         (origem, cenario, id_procedimento, unidade, posicao,
          id_acompanhamento, grupo, observacao)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            origem.url_base(),
            cenario,
            id,
            unidade,
            posicao,
            novo,
            grupo,
            observacao
        ],
    )?;
    tx.commit()?;
    Ok(novo)
}

/// Linha da lista da unidade, vinculada ao número do processo sintético.
pub struct AcompanhamentoNaUnidade {
    pub processo: String,
    pub item: Acompanhamento,
}

/// Indica se o cenário contém alguma observação de acompanhamento da unidade.
///
/// # Errors
/// Propaga falha do SQLite.
pub fn unidade_observada(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Result<bool, ErroAcompanhamentos> {
    Ok(banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_acompanhamentos_observados
         WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![origem.url_base(), cenario, unidade],
        |linha| linha.get(0),
    )?)
}

/// Reúne as linhas observadas da unidade sem alterar o estado dos processos.
///
/// # Errors
/// Propaga falha do SQLite.
pub fn listar_unidade(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> Result<Vec<AcompanhamentoNaUnidade>, ErroAcompanhamentos> {
    let mut consulta = banco.prepare(
        "SELECT p.nup, a.id_acompanhamento, a.grupo, a.observacao
         FROM processo_acompanhamento_linha a
         JOIN sim_processo p USING (origem, cenario, id_procedimento)
         WHERE a.origem=?1 AND a.cenario=?2 AND a.unidade=?3
         ORDER BY a.id_procedimento, a.posicao",
    )?;
    Ok(consulta
        .query_map(params![origem.url_base(), cenario, unidade], |linha| {
            Ok(AcompanhamentoNaUnidade {
                processo: linha.get(0)?,
                item: Acompanhamento {
                    id: linha.get(1)?,
                    grupo: linha.get(2)?,
                    observacao: linha.get(3)?,
                },
            })
        })?
        .collect::<rusqlite::Result<_>>()?)
}

/// Cria um grupo da unidade por uma única instrução SQLite.
///
/// # Errors
/// Propaga a falha de alocação ou de escrita do SQLite.
/// Devolve `None` se o nome já existir na unidade.
pub fn criar_grupo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    nome: &str,
) -> Result<Option<String>, ErroAcompanhamentos> {
    use rusqlite::OptionalExtension as _;
    Ok(banco
        .query_row(
            "INSERT INTO processo_acompanhamento_grupo
         (origem, cenario, unidade, id_grupo, nome)
         SELECT ?1, ?2, ?3, CAST(COALESCE(MAX(CAST(id_grupo AS INTEGER)), 0) + 1 AS TEXT), ?4
         FROM processo_acompanhamento_grupo
         WHERE origem=?1 AND cenario=?2 AND unidade=?3
         ON CONFLICT(origem, cenario, unidade, nome) DO NOTHING
         RETURNING id_grupo",
            params![origem.url_base(), cenario, unidade, nome],
            |linha| linha.get(0),
        )
        .optional()?)
}

/// Renomeia o grupo por ID e atualiza a referência pelo nome na mesma unidade.
///
/// # Errors
/// Propaga falhas SQLite e desfaz toda a edição se uma escrita falhar.
pub fn renomear_grupo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
    nome: &str,
) -> Result<bool, ErroAcompanhamentos> {
    use rusqlite::OptionalExtension as _;
    let tx = banco.unchecked_transaction()?;
    let anterior: Option<String> = tx
        .query_row(
            "SELECT nome FROM processo_acompanhamento_grupo
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
            params![origem.url_base(), cenario, unidade, id],
            |linha| linha.get(0),
        )
        .optional()?;
    let Some(anterior) = anterior else {
        return Ok(false);
    };
    tx.execute(
        "UPDATE processo_acompanhamento_grupo SET nome=?5
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem.url_base(), cenario, unidade, id, nome],
    )?;
    tx.execute(
        "UPDATE processo_acompanhamento_linha SET grupo=?5
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND grupo=?4",
        params![origem.url_base(), cenario, unidade, anterior, nome],
    )?;
    tx.commit()?;
    Ok(true)
}

/// Exclui um grupo sem referências na unidade, preservando o catálogo relível.
///
/// # Errors
/// Propaga falhas do SQLite.
pub fn excluir_grupo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    id: &str,
) -> Result<bool, ErroAcompanhamentos> {
    let removidos = banco.execute(
        "DELETE FROM processo_acompanhamento_grupo AS g
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4
         AND ((SELECT COUNT(*) FROM processo_acompanhamento_grupo
               WHERE origem=?1 AND cenario=?2 AND unidade=?3) > 1
              OR EXISTS (SELECT 1 FROM processo_acompanhamentos_observados
                         WHERE origem=?1 AND cenario=?2 AND unidade=?3))
         AND NOT EXISTS (
             SELECT 1 FROM processo_acompanhamento_linha AS a
             WHERE a.origem=g.origem AND a.cenario=g.cenario AND a.unidade=g.unidade
               AND a.grupo=g.nome
         )",
        params![origem.url_base(), cenario, unidade, id],
    )?;
    Ok(removidos == 1)
}

#[cfg(test)]
#[path = "acompanhamentos/tests.rs"]
mod tests;
