//! Oferta, contatos e confirmação da liberação na bancada.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Debug, PartialEq, Eq)]
pub struct Contato {
    pub id: String,
    pub nome: String,
    pub email: String,
    pub participante: String,
    pub externo: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Oferta {
    pub remetente: String,
    pub contatos: Vec<Contato>,
}

/// Grava a oferta no mesmo escopo de uma lista de acessos já observada.
///
/// # Errors
/// Propaga falhas SQLite, inclusive referências e contatos duplicados.
pub fn guardar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    oferta: &Oferta,
) -> rusqlite::Result<()> {
    let origem = instalacao.url_base();
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO sim_liberacao_acesso_externo
         (origem, cenario, id_procedimento, unidade, remetente) VALUES (?1,?2,?3,?4,?5)
         ON CONFLICT (origem, cenario, id_procedimento, unidade)
         DO UPDATE SET remetente=excluded.remetente",
        params![origem, cenario, processo, unidade, oferta.remetente],
    )?;
    tx.execute(
        "DELETE FROM sim_liberacao_acesso_externo_contato
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem, cenario, processo, unidade],
    )?;
    for contato in &oferta.contatos {
        tx.execute(
            "INSERT INTO sim_liberacao_acesso_externo_contato
             (origem, cenario, id_procedimento, unidade, id_contato, nome, email,
              id_participante, id_usuario_externo)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                origem,
                cenario,
                processo,
                unidade,
                contato.id,
                contato.nome,
                contato.email,
                contato.participante,
                contato.externo,
            ],
        )?;
    }
    tx.commit()
}

/// Lê somente a oferta e os contatos do processo e unidade solicitados.
///
/// # Errors
/// Propaga falhas de leitura SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
) -> rusqlite::Result<Option<Oferta>> {
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, processo, unidade];
    let remetente = banco
        .query_row(
            "SELECT remetente FROM sim_liberacao_acesso_externo
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
            escopo,
            |linha| linha.get(0),
        )
        .optional()?;
    let Some(remetente) = remetente else {
        return Ok(None);
    };
    let contatos = banco
        .prepare(
            "SELECT id_contato, nome, email, id_participante, id_usuario_externo
             FROM sim_liberacao_acesso_externo_contato
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
             ORDER BY id_contato",
        )?
        .query_map(escopo, |linha| {
            Ok(Contato {
                id: linha.get(0)?,
                nome: linha.get(1)?,
                email: linha.get(2)?,
                participante: linha.get(3)?,
                externo: linha.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(Oferta {
        remetente,
        contatos,
    }))
}

#[derive(Debug)]
pub struct Solicitacao<'a> {
    pub contato: &'a Contato,
    pub email: &'a str,
    pub dias: u32,
}

/// Insere uma entrada ativa se o contato e o escopo continuam ofertados.
///
/// # Errors
/// Propaga falhas SQLite. Uma oferta divergente retorna `None`.
pub fn liberar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    pedido: Solicitacao<'_>,
) -> rusqlite::Result<Option<String>> {
    let origem = instalacao.url_base();
    banco
        .query_row(
            "INSERT INTO sim_processo_acesso_externo_item
             (origem, cenario, id_procedimento, unidade, posicao, id_acesso,
              destinatario, email, unidade_que_liberou, liberada_em, validade, visualizacao, cancelada_em)
             SELECT c.origem, c.cenario, c.id_procedimento, c.unidade,
                    COALESCE(MAX(i.posicao), -1) + 1,
                    CAST(COALESCE(MAX(CAST(i.id_acesso AS INTEGER)), 0) + 1 AS TEXT),
                    c.nome, ?6, c.unidade, strftime('%d/%m/%Y %H:%M', 'now'),
                    strftime('%d/%m/%Y', 'now', '+' || ?7 || ' days'), '', ''
             FROM sim_liberacao_acesso_externo_contato c
             LEFT JOIN sim_processo_acesso_externo_item i
               ON i.origem=c.origem AND i.cenario=c.cenario
               AND i.id_procedimento=c.id_procedimento AND i.unidade=c.unidade
             WHERE c.origem=?1 AND c.cenario=?2 AND c.id_procedimento=?3 AND c.unidade=?4
               AND c.id_contato=?5 AND c.nome=?8 AND c.id_participante=?9 AND c.id_usuario_externo=?10
               AND (c.id_usuario_externo='' OR c.email=?6 COLLATE NOCASE)
               AND ?6 != '' AND ?7 > 0
             GROUP BY c.origem, c.cenario, c.id_procedimento, c.unidade, c.nome
             HAVING COALESCE(MAX(CAST(i.id_acesso AS INTEGER)), 0) < 9223372036854775807
             RETURNING id_acesso",
            params![
                origem, cenario, processo, unidade, pedido.contato.id, pedido.email, pedido.dias,
                pedido.contato.nome, pedido.contato.participante, pedido.contato.externo,
            ],
            |linha| linha.get(0),
        )
        .optional()
}
