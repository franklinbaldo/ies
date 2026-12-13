//! Conclusão do processo na unidade da sessão, no banco do anti-IES.
//!
//! Observado nas cassettes (docs/como-o-sei-funciona/conclusao-do-processo.md):
//! concluir fecha o andamento só na unidade da sessão; as outras unidades
//! continuam abertas. O efeito é a linha de `processo_abertura` da unidade.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, params};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroConclusao {
    Sqlite(#[from] rusqlite::Error),
    /// O processo não está aberto na unidade: não há o que concluir.
    NaoAbertoNaUnidade,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReaberturaProgramada {
    Data(String),
    Dias { dias: u16, uteis: bool },
}

/// Registra ou substitui a reabertura programada para `(id, unidade)`.
///
/// # Errors
/// Propaga falha SQLite.
pub fn registrar_reabertura(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    origem_agendamento: &str,
    reabertura: &ReaberturaProgramada,
) -> rusqlite::Result<()> {
    let (tipo, data_programada, dias, dias_uteis) = match reabertura {
        ReaberturaProgramada::Data(data) => ("data", Some(data.as_str()), None, 0_i64),
        ReaberturaProgramada::Dias { dias, uteis } => {
            ("dias", None, Some(i64::from(*dias)), i64::from(*uteis))
        }
    };
    banco.execute(
        "INSERT OR REPLACE INTO sim_reabertura_programada
         (origem, cenario, id_procedimento, unidade, origem_agendamento, tipo, data_programada, dias, dias_uteis)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            instalacao.url_base(),
            cenario,
            id,
            unidade,
            origem_agendamento,
            tipo,
            data_programada,
            dias,
            dias_uteis,
        ],
    )?;
    Ok(())
}

/// Lê a reabertura programada registrada para `(id, unidade)`.
///
/// # Errors
/// Propaga falha SQLite.
pub fn ler_reabertura_programada(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> rusqlite::Result<Option<(String, ReaberturaProgramada)>> {
    use rusqlite::OptionalExtension as _;
    let row: Option<(String, String, Option<String>, Option<i64>, i64)> = banco
        .query_row(
            "SELECT origem_agendamento, tipo, data_programada, dias, dias_uteis
             FROM sim_reabertura_programada
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
            params![instalacao.url_base(), cenario, id, unidade],
            |linha| {
                Ok((
                    linha.get(0)?,
                    linha.get(1)?,
                    linha.get(2)?,
                    linha.get(3)?,
                    linha.get(4)?,
                ))
            },
        )
        .optional()?;
    let Some((origem_agendamento, tipo, data, dias, dias_uteis)) = row else {
        return Ok(None);
    };
    let reabertura = match tipo.as_str() {
        "data" => ReaberturaProgramada::Data(data.unwrap_or_default()),
        _ => ReaberturaProgramada::Dias {
            dias: u16::try_from(dias.unwrap_or_default()).unwrap_or_default(),
            uteis: dias_uteis != 0,
        },
    };
    Ok(Some((origem_agendamento, reabertura)))
}

/// Retira `unidade` de `aberto_em`, uma vez.
///
/// # Errors
/// `NaoAbertoNaUnidade` sem escrita, ou o erro SQLite.
pub fn concluir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> Result<(), ErroConclusao> {
    concluir_com_reabertura(banco, instalacao, cenario, id, unidade, None)
}

/// Retira `unidade` de `aberto_em` e opcionalmente agenda reabertura programada.
///
/// # Errors
/// `NaoAbertoNaUnidade` sem escrita, ou o erro SQLite.
pub fn concluir_com_reabertura(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
    reabertura: Option<&ReaberturaProgramada>,
) -> Result<(), ErroConclusao> {
    let tx = banco.unchecked_transaction()?;
    let removidas = tx.execute(
        "DELETE FROM processo_abertura
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![instalacao.url_base(), cenario, id, unidade],
    )?;
    if removidas == 0 {
        return Err(ErroConclusao::NaoAbertoNaUnidade);
    }
    if let Some(reabertura) = reabertura {
        registrar_reabertura(
            &tx, instalacao, cenario, id, unidade, "concluir", reabertura,
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// Hipótese sintética restrita à unidade de origem, com autor e menu observados.
/// Não oferece reabertura de unidade desconhecida, processo sobrestado,
/// anexado ou com validação de acesso pendente.
///
/// # Errors
/// Propaga falha SQLite.
pub fn pode_reabrir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM sim_processo p
            JOIN processo_simulado s USING(origem, cenario, id_procedimento)
            JOIN sessao_usuario u USING(origem, cenario)
            WHERE p.origem=?1 AND p.cenario=?2 AND p.id_procedimento=?3
              AND p.unidade=?4
              AND EXISTS(SELECT 1 FROM processo_atribuicao_observada o
                WHERE o.origem=p.origem AND o.cenario=p.cenario
                  AND o.id_procedimento=p.id_procedimento AND o.unidade=?4)
              AND (SELECT COUNT(*) FROM processo_atribuicao_opcao op
                WHERE op.origem=p.origem AND op.cenario=p.cenario
                  AND op.id_procedimento=p.id_procedimento AND op.unidade=?4
                  AND op.login=u.usuario)=1
              AND NOT EXISTS(SELECT 1 FROM processo_abertura a
                WHERE a.origem=p.origem AND a.cenario=p.cenario
                  AND a.id_procedimento=p.id_procedimento AND a.unidade=?4)
              AND NOT EXISTS(SELECT 1 FROM sim_sobrestamento t
                WHERE t.origem=p.origem AND t.cenario=p.cenario
                  AND t.id_procedimento=p.id_procedimento)
              AND NOT EXISTS(SELECT 1 FROM sim_anexacao n
                WHERE n.origem=p.origem AND n.cenario=p.cenario AND n.id_anexado=p.id_procedimento)
              AND NOT EXISTS(SELECT 1 FROM processo_validacao_acesso v
                WHERE v.origem=p.origem AND v.cenario=p.cenario
                  AND v.id_procedimento=p.id_procedimento AND v.situacao!='realizada')
        )",
        params![instalacao.url_base(), cenario, id, unidade],
        |linha| linha.get(0),
    )
}

/// Reabre uma vez, atribuindo ao usuário observado da sessão na mesma transação.
///
/// # Errors
/// Preserva o erro SQLite ou retorna false, sem escrita, se a oferta não existe.
pub fn reabrir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id: &str,
    unidade: &str,
) -> rusqlite::Result<bool> {
    let tx = banco.unchecked_transaction()?;
    if !pode_reabrir(&tx, instalacao, cenario, id, unidade)? {
        return Ok(false);
    }
    let origem = instalacao.url_base();
    tx.execute(
        "INSERT INTO processo_abertura (origem, cenario, id_procedimento, posicao, unidade)
         VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(posicao), -1)+1 FROM processo_abertura
           WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3), ?4)",
        params![origem, cenario, id, unidade],
    )?;
    tx.execute(
        "UPDATE processo_atribuicao_observada
         SET login_atual=(SELECT usuario FROM sessao_usuario WHERE origem=?1 AND cenario=?2)
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem, cenario, id, unidade],
    )?;
    tx.commit()?;
    Ok(true)
}
