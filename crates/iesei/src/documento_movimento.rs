//! Movimentação documental sintética: PDF externo e vínculo de saída.
use crate::{documentos_simulados, instalacao::Instalacao};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

#[derive(Debug, PartialEq, Eq)]
pub struct Movido {
    pub relacao: i64,
    pub documento: String,
    pub numero: String,
    pub tipo: String,
    pub destino: String,
    pub nup_destino: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum Erro {
    Sqlite(#[from] rusqlite::Error),
    Invalido,
}

fn id_externo(doc: &str) -> Option<i64> {
    let id = doc.strip_prefix('8')?.parse::<i64>().ok()?;
    (id > 0 && format!("8{id:012}") == doc).then_some(id)
}

/// Oferta sintética restrita ao PDF externo efetivamente cadastrado.
/// Não cria oferta para uma revisão ou documento interno, nem quando todos
/// os destinos são inelegíveis segundo as restrições da bancada.
///
/// # Errors
/// Propaga erros SQLite.
pub fn oferecido(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    doc: &str,
    processo: &str,
) -> rusqlite::Result<bool> {
    let Some(id) = id_externo(doc) else {
        return Ok(false);
    };
    banco.query_row(
        "SELECT EXISTS(
           SELECT 1 FROM externo_documento d JOIN sim_processo p
             ON p.origem=d.origem AND p.cenario=d.cenario AND p.id_procedimento=d.id_procedimento
           JOIN externo_tipo a ON a.origem=d.origem AND a.cenario=d.cenario
             AND a.id_procedimento=d.id_procedimento AND a.id_serie=d.id_serie
           WHERE d.origem=?1 AND d.cenario=?2 AND d.id=?3 AND d.id_procedimento=?4
           AND EXISTS(
               SELECT 1 FROM sim_processo q JOIN externo_tipo b
                 ON b.origem=q.origem AND b.cenario=q.cenario
                 AND b.id_procedimento=q.id_procedimento AND b.id_serie=a.id_serie AND b.nome=a.nome
               WHERE q.origem=p.origem AND q.cenario=p.cenario
                 AND q.id_procedimento<>p.id_procedimento AND q.unidade=p.unidade AND q.nup<>p.nup
                 AND NOT EXISTS(SELECT 1 FROM sim_documento_externo_movido m
                     WHERE m.origem=d.origem AND m.cenario=d.cenario
                       AND m.id_documento=d.id AND m.id_origem=q.id_procedimento)
                 AND (NOT EXISTS(SELECT 1 FROM processo_simulado t
                     WHERE t.origem=q.origem AND t.cenario=q.cenario
                       AND t.id_procedimento=q.id_procedimento)
                   OR EXISTS(SELECT 1 FROM processo_abertura t
                     WHERE t.origem=q.origem AND t.cenario=q.cenario
                       AND t.id_procedimento=q.id_procedimento AND t.unidade=q.unidade)))
           AND (NOT EXISTS(SELECT 1 FROM processo_simulado t
                  WHERE t.origem=p.origem AND t.cenario=p.cenario
                    AND t.id_procedimento=p.id_procedimento)
                OR EXISTS(SELECT 1 FROM processo_abertura t
                  WHERE t.origem=p.origem AND t.cenario=p.cenario
                    AND t.id_procedimento=p.id_procedimento AND t.unidade=p.unidade))
           AND NOT EXISTS(SELECT 1 FROM sim_bloco_item t
                WHERE t.origem=d.origem AND t.cenario=d.cenario
                  AND t.documento=d.numero_sei AND t.processo=p.nup)
           AND NOT EXISTS(SELECT 1 FROM documento_cancelamento c WHERE c.origem=d.origem
                          AND c.cenario=d.cenario AND c.id_documento=?5)
           AND NOT EXISTS(SELECT 1 FROM sim_documento_externo_movido m
                          WHERE m.origem=d.origem AND m.cenario=d.cenario
                          AND m.id_documento=d.id AND m.id_origem=d.id_procedimento)
        )",
        params![origem.url_base(), cenario, id, processo, doc],
        |r| r.get(0),
    )
}

#[derive(Clone, Copy)]
pub struct Pedido<'a> {
    pub doc: &'a str,
    pub de: &'a str,
    pub para: &'a str,
    pub nup: &'a str,
    pub motivo: &'a str,
}

/// Uma transação altera somente o pai do PDF e registra o vínculo de saída.
/// O recibo do upload permanece no processo onde o arquivo foi recebido.
///
/// # Errors
/// Recusa identidade divergente, estado não suportado ou falha SQLite.
pub fn mover(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    pedido: Pedido<'_>,
) -> Result<i64, Erro> {
    let Pedido {
        doc,
        de,
        para,
        nup,
        motivo,
    } = pedido;
    let id = id_externo(doc).ok_or(Erro::Invalido)?;
    if de == para || motivo.trim().is_empty() {
        return Err(Erro::Invalido);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let a = documentos_simulados::ler_processo(&tx, origem, cenario, de)?.ok_or(Erro::Invalido)?;
    let b =
        documentos_simulados::ler_processo(&tx, origem, cenario, para)?.ok_or(Erro::Invalido)?;
    if a.unidade != b.unidade
        || b.nup != nup
        || a.nup == b.nup
        || !oferecido(&tx, origem, cenario, doc, de)?
        || documentos_simulados::conferir_abertura(&tx, origem, cenario, de).is_err()
        || documentos_simulados::conferir_abertura(&tx, origem, cenario, para).is_err()
    {
        return Err(Erro::Invalido);
    }
    let escopo = origem.url_base();
    // Compatibilidade do catálogo é uma limitação da bancada: o JOIN da
    // releitura não pode perder o documento nem alterar seu rótulo.
    let dados: Option<(String, String)> = tx
        .query_row(
            "SELECT d.numero_sei, a.nome
             FROM externo_documento d JOIN externo_tipo a
               ON a.origem=d.origem AND a.cenario=d.cenario
               AND a.id_procedimento=d.id_procedimento AND a.id_serie=d.id_serie
             JOIN externo_tipo b ON b.origem=a.origem AND b.cenario=a.cenario
               AND b.id_serie=a.id_serie AND b.nome=a.nome
             WHERE d.origem=?1 AND d.cenario=?2 AND d.id=?3
               AND d.id_procedimento=?4 AND b.id_procedimento=?5",
            params![escopo, cenario, id, de, para],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let (numero, tipo) = dados.ok_or(Erro::Invalido)?;
    let impedido: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_item WHERE origem=?1 AND cenario=?2
                       AND documento=?3 AND processo=?4)
             OR EXISTS(SELECT 1 FROM sim_documento_externo_movido WHERE origem=?1 AND cenario=?2
                       AND id_documento=?5 AND id_origem=?6)",
        params![escopo, cenario, numero, a.nup, id, para],
        |r| r.get(0),
    )?;
    if impedido {
        return Err(Erro::Invalido);
    }
    let alterados = tx.execute(
        "UPDATE externo_documento SET id_procedimento=?5
         WHERE origem=?1 AND cenario=?2 AND id=?3 AND id_procedimento=?4",
        params![escopo, cenario, id, de, para],
    )?;
    if alterados != 1 {
        return Err(Erro::Invalido);
    }
    tx.execute(
        "INSERT INTO sim_documento_externo_movido
         (origem,cenario,id_documento,id_origem,id_destino,tipo,motivo)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![escopo, cenario, id, de, para, tipo, motivo.trim()],
    )?;
    let relacao = tx.last_insert_rowid();
    tx.commit()?;
    Ok(relacao)
}

/// Releitura independente das relações de saída da árvore.
/// Mantém leitura de vínculos sintéticos anteriores sem criar novos internos.
///
/// # Errors
/// Propaga erros SQLite.
pub fn saidas(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
) -> rusqlite::Result<Vec<Movido>> {
    let mut stmt = banco.prepare(
        "SELECT m.id_relacao, m.id_documento, d.numero, d.tipo, m.id_destino, p.nup
         FROM sim_documento_movido m JOIN documento_simulado d
           USING(origem,cenario,id_documento)
         JOIN sim_processo p ON p.origem=m.origem AND p.cenario=m.cenario
           AND p.id_procedimento=m.id_destino
         WHERE m.origem=?1 AND m.cenario=?2 AND m.id_origem=?3
         UNION ALL
         SELECT m.id_relacao, printf('8%012d', d.id), d.numero_sei, m.tipo, m.id_destino, p.nup
         FROM sim_documento_externo_movido m JOIN externo_documento d
           ON d.origem=m.origem AND d.cenario=m.cenario AND d.id=m.id_documento
         JOIN sim_processo p ON p.origem=m.origem AND p.cenario=m.cenario
           AND p.id_procedimento=m.id_destino
         WHERE m.origem=?1 AND m.cenario=?2 AND m.id_origem=?3
         ORDER BY 1, 2",
    )?;
    stmt.query_map(params![origem.url_base(), cenario, processo], |r| {
        Ok(Movido {
            relacao: r.get(0)?,
            documento: r.get(1)?,
            numero: r.get(2)?,
            tipo: r.get(3)?,
            destino: r.get(4)?,
            nup_destino: r.get(5)?,
        })
    })?
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_externo;

    #[test]
    fn move_pdf_preserva_upload_e_reverte_em_falha() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        for (id, nup) in [
            ("10", "00001.000001/2026-01"),
            ("20", "00001.000002/2026-02"),
        ] {
            pdf_externo::semear(
                &banco,
                &origem,
                "cena",
                &documentos_simulados::Processo {
                    id: id.into(),
                    nup: nup.into(),
                    unidade: "U".into(),
                },
                &pdf_externo::TipoExterno {
                    id: "3".into(),
                    nome: "Anexo".into(),
                    limite_bytes: 100,
                },
            )
            .unwrap();
        }
        documentos_simulados::registrar_tipo(
            &banco,
            &origem,
            "cena",
            "10",
            &documentos_simulados::Tipo {
                id: "3".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let interno = documentos_simulados::criar(&banco, &origem, "cena", "10", "3", "X").unwrap();
        let bytes = b"%PDF-1.4 teste";
        let upload =
            pdf_externo::receber_conteudo(&banco, &origem, "cena", "10", "a.pdf", bytes).unwrap();
        let doc = pdf_externo::cadastrar(&banco, &origem, "cena", "10", "3", upload.id).unwrap();
        let id = doc.id_publico();
        let pedido = Pedido {
            doc: &id,
            de: "10",
            para: "20",
            nup: "00001.000002/2026-02",
            motivo: "motivo",
        };
        assert!(!oferecido(&banco, &origem, "cena", &interno.id.to_string(), "10").unwrap());
        assert!(oferecido(&banco, &origem, "cena", &id, "10").unwrap());
        assert!(
            mover(
                &banco,
                &origem,
                "cena",
                Pedido {
                    nup: "errado",
                    ..pedido
                }
            )
            .is_err()
        );
        banco
            .execute(
                "UPDATE externo_tipo SET nome='Outro' WHERE id_procedimento='20'",
                [],
            )
            .unwrap();
        assert!(!oferecido(&banco, &origem, "cena", &id, "10").unwrap());
        assert!(mover(&banco, &origem, "cena", pedido).is_err());
        banco
            .execute(
                "UPDATE externo_tipo SET nome='Anexo' WHERE id_procedimento='20'",
                [],
            )
            .unwrap();
        banco
            .execute_batch(
                "CREATE TEMP TRIGGER falha_movimento BEFORE INSERT ON sim_documento_externo_movido
             BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
            )
            .unwrap();
        assert!(matches!(
            mover(&banco, &origem, "cena", pedido),
            Err(Erro::Sqlite(_))
        ));
        assert_eq!(
            pdf_externo::documentos(&banco, &origem, "cena", "10").unwrap(),
            vec![doc.clone()]
        );
        assert!(
            pdf_externo::documentos(&banco, &origem, "cena", "20")
                .unwrap()
                .is_empty()
        );
        assert!(saidas(&banco, &origem, "cena", "10").unwrap().is_empty());
        banco
            .execute_batch("DROP TRIGGER falha_movimento;")
            .unwrap();
        let rel = mover(&banco, &origem, "cena", pedido).unwrap();
        assert!(
            pdf_externo::documentos(&banco, &origem, "cena", "10")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            pdf_externo::documentos(&banco, &origem, "cena", "20").unwrap(),
            vec![doc.clone()]
        );
        assert_eq!(
            pdf_externo::conteudo_do_anexo(&banco, &origem, "cena", &doc.id.to_string()).unwrap(),
            Some(bytes.to_vec())
        );
        assert_eq!(
            documentos_simulados::documentos(&banco, &origem, "cena", "10").unwrap(),
            vec![interno]
        );
        let saida = saidas(&banco, &origem, "cena", "10").unwrap();
        assert_eq!(saida.len(), 1);
        assert_eq!(saida[0].relacao, rel);
        assert_eq!(saida[0].documento, id);
        assert_eq!(saida[0].destino, "20");
        assert_eq!(saida[0].numero, doc.numero_sei);
        assert_eq!(saida[0].tipo, "Anexo");
        // O único outro processo é a origem anterior, inelegível na bancada.
        assert!(!oferecido(&banco, &origem, "cena", &id, "20").unwrap());
        pdf_externo::semear(
            &banco,
            &origem,
            "cena",
            &documentos_simulados::Processo {
                id: "30".into(),
                nup: "00001.000003/2026-03".into(),
                unidade: "U".into(),
            },
            &pdf_externo::TipoExterno {
                id: "3".into(),
                nome: "Anexo".into(),
                limite_bytes: 100,
            },
        )
        .unwrap();
        assert!(oferecido(&banco, &origem, "cena", &id, "20").unwrap());
        assert!(mover(&banco, &origem, "cena", pedido).is_err());
        assert!(saidas(&banco, &origem, "outra", "10").unwrap().is_empty());
    }
}
