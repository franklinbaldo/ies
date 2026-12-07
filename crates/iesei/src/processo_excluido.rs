//! Exclusão de processo sem documentos no estado sintético do anti-IES.
use crate::{instalacao::Instalacao, processos};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// O cenário observado abre o processo apenas em sua unidade de origem.
///
/// # Errors
/// Propaga erro de leitura do SQLite.
pub fn oferecido(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<bool, processos::ErroProcessos> {
    let Some(processo) = processos::ler(banco, instalacao, cenario, id)? else {
        return Ok(false);
    };
    if processo.unidade_origem != unidade || processo.aberto_em.as_slice() != [unidade] {
        return Ok(false);
    }
    let parametros = params![instalacao.url_base(), cenario, id];
    Ok(banco.query_row(
        "SELECT (SELECT COUNT(*) FROM sim_processo
              WHERE origem=?1 AND cenario=?2 AND nup=(
                  SELECT nup FROM sim_processo
                  WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3
              ))=1
           AND NOT EXISTS(SELECT 1 FROM sim_documento
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)
           AND NOT EXISTS(SELECT 1 FROM documento_simulado
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)
           AND NOT EXISTS(SELECT 1 FROM externo_documento
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)
           AND NOT EXISTS(SELECT 1 FROM sim_pasta_pendente
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)",
        parametros,
        |linha| linha.get(0),
    )?)
}

/// Confere a oferta novamente dentro da transação e guarda a ausência
/// observada. Vínculos que impedem a remoção revertem a transação inteira.
///
/// # Errors
/// Propaga falhas SQLite, inclusive violação de vínculo.
pub fn excluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<bool, processos::ErroProcessos> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    if !oferecido(&tx, instalacao, cenario, id, unidade)? {
        return Ok(false);
    }
    let origem = instalacao.url_base();
    tx.execute(
        "INSERT INTO processo_excluido (origem, cenario, id_procedimento, nup, unidade)
         SELECT origem, cenario, id_procedimento, nup, unidade FROM sim_processo
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3",
        params![origem, cenario, id],
    )?;
    for tabela in [
        "processo_abertura",
        "processo_destino",
        "processo_simulado",
        "processo_criado",
        "sim_tipo",
        "externo_tipo",
        "externo_upload",
        "sim_processo",
    ] {
        tx.execute(
            &format!("DELETE FROM {tabela} WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3"),
            params![origem, cenario, id],
        )?;
    }
    tx.commit()?;
    Ok(true)
}

/// Indica que um endereço antigo aponta para um processo excluído.
///
/// # Errors
/// Propaga erro de leitura SQLite.
pub fn confirma_id(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_excluido
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3)",
        params![instalacao.url_base(), cenario, id],
        |linha| linha.get(0),
    )
}

/// Só a exclusão gravada permite responder com zero à pesquisa rápida.
///
/// # Errors
/// Propaga erro de leitura SQLite.
pub fn confirma_nup(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    nup: &str,
    unidade: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM processo_excluido
         WHERE origem=?1 AND cenario=?2 AND nup=?3 AND unidade=?4)",
        params![instalacao.url_base(), cenario, nup, unidade],
        |linha| linha.get(0),
    )
}
