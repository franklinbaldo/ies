//! Movimentação documental sintética: identidade única e vínculo de saída.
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

/// Oferta sintética limitada a documentos internos em processos conhecidos.
/// Não anuncia a operação para documentos cancelados ou já movidos desta origem.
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
    banco.query_row(
        "SELECT EXISTS(
           SELECT 1 FROM documento_simulado d JOIN sim_processo p
             ON p.origem=d.origem AND p.cenario=d.cenario AND p.id_procedimento=d.id_procedimento
           WHERE d.origem=?1 AND d.cenario=?2 AND d.id_documento=?3 AND d.id_procedimento=?4
           AND EXISTS(SELECT 1 FROM sim_processo q WHERE q.origem=p.origem AND q.cenario=p.cenario
                      AND q.id_procedimento<>p.id_procedimento AND q.unidade=p.unidade)
           AND NOT EXISTS(SELECT 1 FROM documento_cancelamento c WHERE c.origem=d.origem
                          AND c.cenario=d.cenario AND c.id_documento=d.id_documento)
           AND NOT EXISTS(SELECT 1 FROM sim_documento_movido m WHERE m.origem=d.origem
                          AND m.cenario=d.cenario AND m.id_documento=d.id_documento
                          AND m.id_origem=d.id_procedimento)
        )",
        params![origem.url_base(), cenario, doc, processo],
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

/// Uma única transação altera o pai canônico, sua projeção interna e o vínculo.
/// A primeira fatia não altera catálogos de tipos nem move itens em bloco.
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
    let numero: String = tx.query_row(
        "SELECT numero FROM documento_simulado WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
        params![escopo, cenario, doc],
        |r| r.get(0),
    )?;
    let em_bloco: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_item WHERE origem=?1 AND cenario=?2
                       AND documento=?3 AND processo=?4)",
        params![escopo, cenario, numero, a.nup],
        |r| r.get(0),
    )?;
    if em_bloco {
        return Err(Erro::Invalido);
    }
    let interno: Option<(String, String)> = tx
        .query_row(
            "SELECT id_procedimento, id_serie FROM sim_documento
         WHERE origem=?1 AND cenario=?2 AND CAST(id_documento AS TEXT)=?3",
            params![escopo, cenario, doc],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    if let Some((pai, serie)) = interno {
        if pai != de {
            return Err(Erro::Invalido);
        }
        let mesmo_tipo: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sim_tipo a JOIN sim_tipo b
               ON a.origem=b.origem AND a.cenario=b.cenario AND a.id_serie=b.id_serie AND a.nome=b.nome
             WHERE a.origem=?1 AND a.cenario=?2 AND a.id_procedimento=?3
               AND b.id_procedimento=?4 AND a.id_serie=?5)",
            params![escopo, cenario, de, para, serie],
            |r| r.get(0),
        )?;
        if !mesmo_tipo {
            return Err(Erro::Invalido);
        }
        tx.execute(
            "UPDATE sim_documento SET id_procedimento=?4 WHERE origem=?1 AND cenario=?2
             AND CAST(id_documento AS TEXT)=?3",
            params![escopo, cenario, doc, para],
        )?;
    }
    let alterados = tx.execute(
        "UPDATE documento_simulado SET id_procedimento=?5, numero_processo=?6
         WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4",
        params![escopo, cenario, doc, de, para, nup],
    )?;
    if alterados != 1 {
        return Err(Erro::Invalido);
    }
    tx.execute(
        "UPDATE ciencia_documental SET id_procedimento=?5
         WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4",
        params![escopo, cenario, doc, de, para],
    )?;
    tx.execute(
        "INSERT INTO sim_documento_movido(origem,cenario,id_documento,id_origem,id_destino,motivo)
         VALUES(?1,?2,?3,?4,?5,?6)",
        params![escopo, cenario, doc, de, para, motivo.trim()],
    )?;
    let relacao = tx.last_insert_rowid();
    tx.commit()?;
    Ok(relacao)
}

/// Releitura independente das relações de saída da árvore.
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
         WHERE m.origem=?1 AND m.cenario=?2 AND m.id_origem=?3 ORDER BY m.id_relacao",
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

    #[test]
    fn muda_pai_e_preserva_identidade_com_saida_persistente() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        for (id, nup) in [
            ("10", "00001.000001/2026-01"),
            ("20", "00001.000002/2026-02"),
        ] {
            documentos_simulados::registrar_processo(
                &banco,
                &origem,
                "cena",
                &documentos_simulados::Processo {
                    id: id.into(),
                    nup: nup.into(),
                    unidade: "U".into(),
                },
            )
            .unwrap();
            documentos_simulados::registrar_tipo(
                &banco,
                &origem,
                "cena",
                id,
                &documentos_simulados::Tipo {
                    id: "3".into(),
                    nome: "Despacho".into(),
                },
            )
            .unwrap();
        }
        let doc = documentos_simulados::criar(&banco, &origem, "cena", "10", "3", "X").unwrap();
        let id = doc.id.to_string();
        let pedido = Pedido {
            doc: &id,
            de: "10",
            para: "20",
            nup: "00001.000002/2026-02",
            motivo: "motivo",
        };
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
        assert!(saidas(&banco, &origem, "cena", "10").unwrap().is_empty());
        let ciencia = crate::ciencia_documental::registrar(&banco, &origem, "cena", &id, "10")
            .unwrap();
        assert!(matches!(
            ciencia,
            crate::ciencia_documental::Resultado::Registrada { .. }
        ));
        let estado = crate::ciencia_documental::consultar(&banco, &origem, "cena", &id, "10")
            .unwrap();

        // Falha na última escrita: as mudanças anteriores devem ser revertidas.
        banco
            .execute_batch(
                "CREATE TEMP TRIGGER falha_movimento BEFORE INSERT ON sim_documento_movido
                 BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
            )
            .unwrap();
        assert!(matches!(
            mover(&banco, &origem, "cena", pedido),
            Err(Erro::Sqlite(_))
        ));
        assert_eq!(
            documentos_simulados::documentos(&banco, &origem, "cena", "10").unwrap(),
            vec![doc.clone()]
        );
        assert!(
            documentos_simulados::documentos(&banco, &origem, "cena", "20")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            crate::ciencia_documental::processo_do_documento(&banco, &origem, "cena", &id)
                .unwrap()
                .as_deref(),
            Some("10")
        );
        assert_eq!(
            crate::ciencia_documental::consultar(&banco, &origem, "cena", &id, "10").unwrap(),
            estado
        );
        assert!(saidas(&banco, &origem, "cena", "10").unwrap().is_empty());
        banco
            .execute_batch("DROP TRIGGER falha_movimento;")
            .unwrap();

        let rel = mover(&banco, &origem, "cena", pedido).unwrap();
        assert_eq!(
            crate::ciencia_documental::consultar(&banco, &origem, "cena", &id, "20").unwrap(),
            estado
        );
        assert_eq!(
            crate::ciencia_documental::consultar(&banco, &origem, "cena", &id, "10").unwrap(),
            None
        );
        assert!(
            documentos_simulados::documentos(&banco, &origem, "cena", "10")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            documentos_simulados::documentos(&banco, &origem, "cena", "20").unwrap(),
            vec![doc]
        );
        let saida = saidas(&banco, &origem, "cena", "10").unwrap();
        assert_eq!(saida.len(), 1);
        assert_eq!(saida[0].relacao, rel);
        assert_eq!(saida[0].documento, id);
        assert_eq!(saida[0].destino, "20");
        assert!(
            mover(
                &banco,
                &origem,
                "cena",
                Pedido {
                    motivo: "repetido",
                    ..pedido
                }
            )
            .is_err()
        );
        assert!(saidas(&banco, &origem, "outra", "10").unwrap().is_empty());
    }
}
