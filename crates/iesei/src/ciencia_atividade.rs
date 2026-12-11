//! Alocação de identidades de atividade no cenário sintético.
//!
//! Ciências de processo e de documento compartilham o espaço de IDs exibido
//! na árvore. A expressão é usada dentro do `INSERT ... SELECT` de cada
//! escrita para manter a alocação atômica.
pub(crate) const PROXIMA_IDENTIDADE: &str = "CAST(1 + COALESCE((
    SELECT MAX(id) FROM (
        SELECT CAST(id_atividade AS INTEGER) AS id FROM ciencia_documental
        WHERE origem=?1 AND cenario=?2
        UNION ALL
        SELECT CAST(id_atividade AS INTEGER) AS id FROM ciencia_processo
        WHERE origem=?1 AND cenario=?2
    )
), 42456) AS TEXT)";
