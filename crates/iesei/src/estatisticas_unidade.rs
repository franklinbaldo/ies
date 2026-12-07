//! Totais publicados no relatório de estatísticas da unidade ativa.

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Resumo {
    pub processos_gerados: u64,
    pub processos_com_tramitacao: u64,
    pub andamentos_fechados: u64,
    pub andamentos_abertos: u64,
    pub tempo_medio_de_tramitacao: String,
    pub documentos_gerados: Option<u64>,
    pub documentos_externos: Option<u64>,
}
