use super::Escopo;
use rusqlite::{Connection, Result};

/// Registra o cancelamento de uma liberação ativa dentro do mesmo escopo.
pub fn cancelar(banco: &Connection, escopo: &Escopo<'_>, acesso: &str) -> Result<bool> {
    let (origem, cenario, processo, documento, unidade) = escopo.chaves();
    banco
        .execute(
            "UPDATE sim_assinatura_externa_liberacao
         SET cancelamento=strftime('%d/%m/%Y %H:%M','now')
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4 AND unidade=?5
               AND CAST(id AS TEXT)=?6 AND cancelamento=''",
            (origem, cenario, processo, documento, unidade, acesso),
        )
        .map(|afetadas| afetadas == 1)
}
