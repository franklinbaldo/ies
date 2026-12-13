//! Retirada de associação documental em bloco de assinatura na bancada sintética.
use super::ler;
use crate::blocos::Tipo;
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// Retira a associação, não o documento. Bancada Gerado, detalhe integral.
/// A posição é interna, nunca a identidade publicada no formulário.
///
/// # Errors
/// Recusa alvo ausente/ambíguo, estado inadequado, detalhe parcial ou
/// posições não canônicas. Qualquer falha reverte a transação.
pub fn retirar_documento(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    documento: &str,
) -> rusqlite::Result<()> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    retirar_documento_na_transacao(&tx, instalacao, cenario, numero, documento)?;
    tx.commit()
}

/// Retira a associação na transação que validou a autoridade do bloco.
///
/// # Errors
/// Recusa identidade ambígua, estado inadequado, detalhe parcial ou erro SQLite.
/// O chamador deve reverter a transação em caso de erro.
pub fn retirar_documento_na_transacao(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    documento: &str,
) -> rusqlite::Result<()> {
    if documento.is_empty() || !documento.bytes().all(|b| b.is_ascii_digit()) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let tipo = Tipo::Assinatura;
    let (linhas, gerados): (i64, i64) = tx.query_row(
        "SELECT count(*), count(CASE WHEN tipo='assinatura' AND estado='Gerado' THEN 1 END)
         FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND numero=?3",
        params![origem, cenario, numero],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if (linhas, gerados) != (1, 1) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let detalhe =
        ler(tx, instalacao, cenario, tipo, numero)?.ok_or(rusqlite::Error::InvalidQuery)?;
    if detalhe.total != detalhe.itens.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let alvos: Vec<_> = detalhe
        .itens
        .iter()
        .enumerate()
        .filter(|(_, item)| item.documento.as_deref() == Some(documento))
        .map(|(pos, _)| pos)
        .collect();
    let [posicao] = alvos.as_slice() else {
        return Err(rusqlite::Error::InvalidQuery);
    };
    let total = i64::try_from(detalhe.total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let posicao = i64::try_from(*posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
    // A inclusão existente acrescenta em total; garantir posições densas.
    let posicoes = {
        let mut stmt = tx.prepare(
            "SELECT posicao FROM sim_bloco_item
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 ORDER BY posicao",
        )?;
        let rows = stmt.query_map(params![origem, cenario, tipo.nome(), numero], |r| {
            r.get::<_, i64>(0)
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    if !posicoes.iter().copied().eq(0..total) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if tx.execute(
        "DELETE FROM sim_bloco_item WHERE origem=?1 AND cenario=?2 AND tipo=?3
         AND numero=?4 AND posicao=?5 AND documento=?6",
        params![origem, cenario, tipo.nome(), numero, posicao, documento],
    )? != 1
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // Ordem crescente: cada destino foi liberado pelo DELETE/UPDATE anterior.
    for antiga in (posicao + 1)..total {
        if tx.execute(
            "UPDATE sim_bloco_item SET posicao=?6
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 AND posicao=?5",
            params![origem, cenario, tipo.nome(), numero, antiga, antiga - 1],
        )? != 1
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
    }
    let novo = total - 1;
    let inicio = (novo > 0).then_some(1_i64);
    let fim = (novo > 0).then_some(novo);
    if tx.execute(
        "UPDATE sim_bloco_detalhe SET total=?5,inicio=?6,fim=?7
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![origem, cenario, tipo.nome(), numero, novo, inicio, fim],
    )? != 1
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
}

/// Retira a associação do processo em bloco interno ou de reunião.
///
/// # Errors
/// Recusa tipo inadequado, alvo ausente/ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn retirar_processo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    processo: &str,
) -> rusqlite::Result<()> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    retirar_processo_na_transacao(&tx, instalacao, cenario, tipo, numero, processo)?;
    tx.commit()
}

/// Retira a associação processual na transação do chamador.
///
/// # Errors
/// Recusa tipo inadequado, alvo ausente/ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn retirar_processo_na_transacao(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    processo: &str,
) -> rusqlite::Result<()> {
    if !matches!(tipo, Tipo::Interno | Tipo::Reuniao) || processo.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let (linhas, gerados): (i64, i64) = tx.query_row(
        "SELECT count(*), count(CASE WHEN tipo=?4 AND estado='Gerado' THEN 1 END)
         FROM sim_bloco_linha WHERE origem=?1 AND cenario=?2 AND numero=?3",
        params![origem, cenario, numero, tipo.nome()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if (linhas, gerados) != (1, 1) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let detalhe =
        ler(tx, instalacao, cenario, tipo, numero)?.ok_or(rusqlite::Error::InvalidQuery)?;
    if detalhe.total != detalhe.itens.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let alvos: Vec<_> = detalhe
        .itens
        .iter()
        .enumerate()
        .filter(|(_, item)| item.processo == processo)
        .map(|(pos, _)| pos)
        .collect();
    let [posicao] = alvos.as_slice() else {
        return Err(rusqlite::Error::InvalidQuery);
    };
    let total = i64::try_from(detalhe.total).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let posicao = i64::try_from(*posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let posicoes = {
        let mut stmt = tx.prepare(
            "SELECT posicao FROM sim_bloco_item
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 ORDER BY posicao",
        )?;
        let rows = stmt.query_map(params![origem, cenario, tipo.nome(), numero], |r| {
            r.get::<_, i64>(0)
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    if !posicoes.iter().copied().eq(0..total) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if tx.execute(
        "DELETE FROM sim_bloco_item WHERE origem=?1 AND cenario=?2 AND tipo=?3
         AND numero=?4 AND posicao=?5 AND processo=?6",
        params![origem, cenario, tipo.nome(), numero, posicao, processo],
    )? != 1
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    for antiga in (posicao + 1)..total {
        if tx.execute(
            "UPDATE sim_bloco_item SET posicao=?6
             WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4 AND posicao=?5",
            params![origem, cenario, tipo.nome(), numero, antiga, antiga - 1],
        )? != 1
        {
            return Err(rusqlite::Error::InvalidQuery);
        }
    }
    let novo = total - 1;
    let inicio = (novo > 0).then_some(1_i64);
    let fim = (novo > 0).then_some(novo);
    if tx.execute(
        "UPDATE sim_bloco_detalhe SET total=?5,inicio=?6,fim=?7
         WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4",
        params![origem, cenario, tipo.nome(), numero, novo, inicio, fim],
    )? != 1
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bloco_detalhe::{Detalhe, Item, anotar_documento, guardar, incluir_documento};
    use crate::blocos::{self, Linha, Pagina};

    fn banco() -> (Connection, Instalacao) {
        let mut db = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&db).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        for cenario in ["a", "b"] {
            blocos::guardar(
                &mut db,
                &origem,
                cenario,
                &Pagina {
                    tipo: Tipo::Assinatura,
                    total: 2,
                    faixa: Some((1, 2)),
                    linhas: ["1", "2"]
                        .map(|numero| Linha {
                            numero: numero.into(),
                            estado: "Gerado".into(),
                            descricao: String::new(),
                        })
                        .to_vec(),
                },
            )
            .unwrap();
            for numero in ["1", "2"] {
                guardar(
                    &mut db,
                    &origem,
                    cenario,
                    &Detalhe {
                        numero: numero.into(),
                        tipo: Tipo::Assinatura,
                        total: 3,
                        faixa: Some((1, 3)),
                        itens: ["007", "7", "8"]
                            .map(|documento| Item {
                                processo: "p".into(),
                                documento: Some(documento.into()),
                                tipo: Some("Ofício".into()),
                                anotacoes: "antes".into(),
                            })
                            .to_vec(),
                    },
                )
                .unwrap();
            }
        }
        (db, origem)
    }

    #[test]
    fn retirada_compacta_preserva_anotacao_e_permite_reinclusao() {
        for posicao in 0..3 {
            let (db, origem) = banco();
            let detalhe = |c, n| ler(&db, &origem, c, Tipo::Assinatura, n).unwrap().unwrap();
            let vizinho = detalhe("a", "2");
            let outro = detalhe("b", "1");
            assert!(anotar_documento(&db, &origem, "a", "1", "7", "revisado").unwrap());
            let mut esperado = detalhe("a", "1");
            let item = esperado.itens.remove(posicao);
            let documento = item.documento.as_deref().unwrap();
            retirar_documento(&db, &origem, "a", "1", documento).unwrap();
            esperado.total = 2;
            esperado.faixa = Some((1, 2));
            assert_eq!(detalhe("a", "1"), esperado);
            assert!(retirar_documento(&db, &origem, "a", "1", documento).is_err());
            assert!(incluir_documento(&db, &origem, "a", "1", &item).unwrap());
            esperado.itens.push(item);
            esperado.total = 3;
            esperado.faixa = Some((1, 3));
            assert_eq!(detalhe("a", "1"), esperado);
            assert_eq!(detalhe("a", "2"), vizinho);
            assert_eq!(detalhe("b", "1"), outro);
        }
    }

    #[test]
    fn retirada_ate_vazio_e_reinclusao() {
        let (db, origem) = banco();
        let detalhe = || {
            ler(&db, &origem, "a", Tipo::Assinatura, "1")
                .unwrap()
                .unwrap()
        };
        let item = detalhe().itens[0].clone();
        for id in ["007", "7", "8"] {
            retirar_documento(&db, &origem, "a", "1", id).unwrap();
        }
        assert_eq!(detalhe().total, 0);
        assert_eq!(detalhe().faixa, None);
        assert!(detalhe().itens.is_empty());
        assert!(incluir_documento(&db, &origem, "a", "1", &item).unwrap());
        assert_eq!(detalhe().itens, vec![item]);
    }

    #[test]
    fn retirada_recusa_numero_ambiguo_entre_tipos() {
        let (mut db, origem) = banco();
        blocos::guardar(
            &mut db,
            &origem,
            "a",
            &Pagina {
                tipo: Tipo::Interno,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![Linha {
                    numero: "1".into(),
                    estado: "Gerado".into(),
                    descricao: String::new(),
                }],
            },
        )
        .unwrap();
        let antes = ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap();
        assert!(retirar_documento(&db, &origem, "a", "1", "007").is_err());
        assert_eq!(
            ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap(),
            antes
        );
    }

    #[test]
    fn retirada_recusa_estado_e_reverte_compactacao_incompleta() {
        let (db, origem) = banco();
        let detalhe = || ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap();
        for (preparar, restaurar) in [
            (
                "UPDATE sim_bloco_linha SET estado='Retornado' WHERE cenario='a' AND numero='1'",
                "UPDATE sim_bloco_linha SET estado='Gerado' WHERE cenario='a' AND numero='1'",
            ),
            (
                "UPDATE sim_bloco_detalhe SET total=4 WHERE cenario='a' AND numero='1'",
                "UPDATE sim_bloco_detalhe SET total=3 WHERE cenario='a' AND numero='1'",
            ),
            (
                "CREATE TRIGGER ignora_posicao BEFORE UPDATE OF posicao ON sim_bloco_item BEGIN SELECT RAISE(IGNORE); END",
                "DROP TRIGGER ignora_posicao",
            ),
            (
                "CREATE TRIGGER ignora_meta BEFORE UPDATE OF total ON sim_bloco_detalhe BEGIN SELECT RAISE(IGNORE); END",
                "DROP TRIGGER ignora_meta",
            ),
        ] {
            db.execute_batch(preparar).unwrap();
            let antes = detalhe();
            assert!(retirar_documento(&db, &origem, "a", "1", "007").is_err());
            assert_eq!(detalhe(), antes);
            db.execute_batch(restaurar).unwrap();
        }
        assert!(retirar_documento(&db, &origem, "a", "1", "0007").is_err());
    }

    #[test]
    fn retirada_recusa_documento_duplicado_e_posicao_esparsa() {
        for sql in [
            "UPDATE sim_bloco_item SET documento='007' WHERE cenario='a' AND numero='1' AND posicao=1",
            "UPDATE sim_bloco_item SET posicao=9 WHERE cenario='a' AND numero='1' AND posicao=2",
        ] {
            let (db, origem) = banco();
            db.execute_batch(sql).unwrap();
            let detalhe = || ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap();
            let posicoes = || {
                db.query_row(
                    "SELECT group_concat(posicao, ',') FROM (
                       SELECT posicao FROM sim_bloco_item
                       WHERE cenario='a' AND numero='1' ORDER BY posicao
                     )",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .unwrap()
            };
            let antes = detalhe();
            let posicoes_antes = posicoes();
            assert!(retirar_documento(&db, &origem, "a", "1", "007").is_err());
            assert_eq!(detalhe(), antes);
            assert_eq!(posicoes(), posicoes_antes);
        }
    }

    #[test]
    fn retirada_e_anotacao_compartilham_rollback_do_chamador() {
        let (db, origem) = banco();
        let detalhe = || {
            ler(&db, &origem, "a", Tipo::Assinatura, "1")
                .unwrap()
                .unwrap()
        };
        let antes = detalhe();
        for confirmar in [false, true] {
            let tx = Transaction::new_unchecked(&db, TransactionBehavior::Immediate).unwrap();
            retirar_documento_na_transacao(&tx, &origem, "a", "1", "007").unwrap();
            assert!(
                crate::bloco_detalhe::anotar_documento_na_transacao(
                    &tx, &origem, "a", "1", "7", "novo",
                )
                .unwrap()
            );
            assert_eq!(detalhe().total, 2);
            assert_eq!(detalhe().itens[0].anotacoes, "novo");
            if confirmar {
                tx.commit().unwrap();
            } else {
                tx.rollback().unwrap();
                assert_eq!(detalhe(), antes);
            }
        }
        let mut esperado = antes;
        esperado.itens.remove(0);
        esperado.itens[0].anotacoes = "novo".into();
        esperado.total = 2;
        esperado.faixa = Some((1, 2));
        assert_eq!(detalhe(), esperado);
    }

    #[test]
    fn retirar_processo_em_interno_e_reuniao() {
        let (mut db, origem) = banco();
        for (tipo, numero) in [(Tipo::Interno, "20"), (Tipo::Reuniao, "21")] {
            blocos::guardar(
                &mut db,
                &origem,
                "a",
                &Pagina {
                    tipo,
                    total: 1,
                    faixa: Some((1, 1)),
                    linhas: vec![Linha {
                        numero: numero.into(),
                        estado: "Gerado".into(),
                        descricao: String::new(),
                    }],
                },
            )
            .unwrap();
            guardar(
                &mut db,
                &origem,
                "a",
                &Detalhe {
                    numero: numero.into(),
                    tipo,
                    total: 2,
                    faixa: Some((1, 2)),
                    itens: ["99999.000001/2026-01", "99999.000002/2026-01"]
                        .map(|processo| Item {
                            processo: processo.into(),
                            documento: None,
                            tipo: None,
                            anotacoes: String::new(),
                        })
                        .to_vec(),
                },
            )
            .unwrap();
            retirar_processo(&db, &origem, "a", tipo, numero, "99999.000001/2026-01").unwrap();
            let lido = ler(&db, &origem, "a", tipo, numero).unwrap().unwrap();
            assert_eq!(lido.total, 1);
            assert_eq!(lido.itens.len(), 1);
            assert_eq!(lido.itens[0].processo, "99999.000002/2026-01");
        }
        assert!(retirar_processo(&db, &origem, "a", Tipo::Assinatura, "1", "p").is_err());
    }
}
