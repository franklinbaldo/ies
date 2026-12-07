//! Totais publicados no relatório de estatísticas da unidade ativa.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resumo {
    pub processos_gerados: u64,
    pub processos_com_tramitacao: u64,
    pub andamentos_fechados: u64,
    pub andamentos_abertos: u64,
    pub tempo_medio_de_tramitacao: String,
    pub documentos_gerados: Option<u64>,
    pub documentos_externos: Option<u64>,
}

use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

pub const GERADOS: &str = "Processos gerados no período";
pub const TRAMITADOS: &str = "Processos com tramitação no período";
pub const FECHADOS: &str = "Processos com andamento fechado na unidade ao final do período";
pub const ABERTOS: &str = "Processos com andamento aberto na unidade ao final do período";
pub const TEMPO: &str = "Tempos médios de tramitação no período";
pub const DOCUMENTOS: &str = "Documentos gerados no período";
pub const EXTERNOS: &str = "Documentos externos no período";

/// Guarda um relatório da bancada, limitado a unidade e datas observadas.
///
/// # Errors
/// Propaga erros de SQLite, inclusive restrições de dados e duplicação.
pub fn guardar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    (de, ate): (&str, &str),
    resumo: &Resumo,
) -> rusqlite::Result<()> {
    banco.execute(
        "INSERT INTO estatisticas_unidade
         (origem, cenario, unidade, de, ate, processos_gerados, processos_com_tramitacao,
          andamentos_fechados, andamentos_abertos, tempo_medio_de_tramitacao,
          documentos_gerados, documentos_externos)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            instalacao.url_base(),
            cenario,
            unidade,
            de,
            ate,
            resumo.processos_gerados,
            resumo.processos_com_tramitacao,
            resumo.andamentos_fechados,
            resumo.andamentos_abertos,
            resumo.tempo_medio_de_tramitacao,
            resumo.documentos_gerados,
            resumo.documentos_externos
        ],
    )?;
    Ok(())
}

/// # Errors
/// Propaga erros de SQLite em vez de confundir falha e ausência.
pub fn tem_observacao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM estatisticas_unidade
                       WHERE origem=?1 AND cenario=?2 AND unidade=?3)",
        params![instalacao.url_base(), cenario, unidade],
        |r| r.get(0),
    )
}

/// # Errors
/// Propaga erros de SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &str,
    (de, ate): (&str, &str),
) -> rusqlite::Result<Option<Resumo>> {
    banco
        .query_row(
            "SELECT processos_gerados, processos_com_tramitacao, andamentos_fechados,
                    andamentos_abertos, tempo_medio_de_tramitacao, documentos_gerados,
                    documentos_externos FROM estatisticas_unidade
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND de=?4 AND ate=?5",
            params![instalacao.url_base(), cenario, unidade, de, ate],
            |r| {
                Ok(Resumo {
                    processos_gerados: r.get(0)?,
                    processos_com_tramitacao: r.get(1)?,
                    andamentos_fechados: r.get(2)?,
                    andamentos_abertos: r.get(3)?,
                    tempo_medio_de_tramitacao: r.get(4)?,
                    documentos_gerados: r.get(5)?,
                    documentos_externos: r.get(6)?,
                })
            },
        )
        .optional()
}
