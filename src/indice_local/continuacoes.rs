use super::IndiceLocal;
use rusqlite::{OptionalExtension as _, params};

const VALIDADE_EM_SEGUNDOS: f64 = 86_400.0;

impl IndiceLocal {
    pub(crate) fn guardar_continuacao(&self, escopo: &str, consulta: &str) -> Option<String> {
        self.executar(None, |banco, agora| {
            banco.execute(
                "DELETE FROM pesquisa_continuacao WHERE expira_em <= ?1",
                [agora],
            )?;
            let token = banco.query_row(
                "INSERT INTO pesquisa_continuacao (token, escopo, consulta, expira_em)
                 VALUES (lower(hex(randomblob(16))), ?1, ?2, ?3) RETURNING token",
                params![escopo, consulta, agora + VALIDADE_EM_SEGUNDOS],
                |linha| linha.get(0),
            )?;
            Ok(Some(token))
        })
    }

    pub(crate) fn ler_continuacao(&self, escopo: &str, token: &str) -> Option<String> {
        self.executar(None, |banco, agora| {
            banco
                .query_row(
                    "SELECT consulta FROM pesquisa_continuacao
                     WHERE token = ?1 AND escopo = ?2 AND expira_em > ?3",
                    params![token, escopo, agora],
                    |linha| linha.get(0),
                )
                .optional()
        })
    }
}
