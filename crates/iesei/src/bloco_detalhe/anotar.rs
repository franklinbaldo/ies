//! Anotação documental em bloco de assinatura na bancada sintética.
use super::ler;
use crate::blocos::Tipo;
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

fn anotacao_documento(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    documento: &str,
) -> rusqlite::Result<String> {
    if documento.is_empty() || !documento.bytes().all(|b| b.is_ascii_digit()) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let (linhas, gerados): (i64, i64) = banco.query_row(
        "SELECT count(*), count(CASE WHEN tipo='assinatura' AND estado='Gerado' THEN 1 END)
         FROM sim_bloco_linha
         WHERE origem=?1 AND cenario=?2 AND numero=?3",
        params![origem, cenario, numero],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if (linhas, gerados) != (1, 1) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let detalhe = ler(banco, instalacao, cenario, Tipo::Assinatura, numero)?
        .ok_or(rusqlite::Error::InvalidQuery)?;
    if detalhe.total != detalhe.itens.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut alvos = detalhe
        .itens
        .iter()
        .filter(|i| i.documento.as_deref() == Some(documento));
    let alvo = alvos.next().ok_or(rusqlite::Error::InvalidQuery)?;
    if alvos.next().is_some() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(alvo.anotacoes.clone())
}

/// Altera somente a anotação do documento identificado lexicalmente.
/// Retorna false quando o texto já coincide, sem realizar UPDATE.
/// A bancada limita a primeira fatia a blocos Gerados com detalhe integral.
///
/// # Errors
/// Recusa alvo ausente/ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn anotar_documento(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    documento: &str,
    texto: &str,
) -> rusqlite::Result<bool> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let alterado =
        anotar_documento_na_transacao(&tx, instalacao, cenario, numero, documento, texto)?;
    tx.commit()?;
    Ok(alterado)
}

/// Aplica o mutador na transação de quem conferiu a autoridade sobre o bloco.
/// A confirmação da transação cabe ao chamador.
///
/// # Errors
/// Recusa alvo ausente ou ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn anotar_documento_na_transacao(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    documento: &str,
    texto: &str,
) -> rusqlite::Result<bool> {
    let origem = instalacao.url_base();
    let anterior = anotacao_documento(tx, instalacao, cenario, numero, documento)?;
    if anterior == texto {
        return Ok(false);
    }
    let alterados = tx.execute(
        "UPDATE sim_bloco_item SET anotacoes=?5
         WHERE origem=?1 AND cenario=?2 AND tipo='assinatura'
           AND numero=?3 AND documento=?4 AND anotacoes=?6",
        params![origem, cenario, numero, documento, texto, anterior],
    )?;
    if alterados != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(true)
}

fn anotacao_processo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    processo: &str,
) -> rusqlite::Result<String> {
    if !matches!(tipo, Tipo::Interno | Tipo::Reuniao) || processo.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let (linhas, gerados): (i64, i64) = banco.query_row(
        "SELECT count(*), count(CASE WHEN tipo=?4 AND estado='Gerado' THEN 1 END)
         FROM sim_bloco_linha
         WHERE origem=?1 AND cenario=?2 AND numero=?3",
        params![origem, cenario, numero, tipo.nome()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    if (linhas, gerados) != (1, 1) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let detalhe =
        ler(banco, instalacao, cenario, tipo, numero)?.ok_or(rusqlite::Error::InvalidQuery)?;
    if detalhe.total != detalhe.itens.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let mut alvos = detalhe.itens.iter().filter(|i| i.processo == processo);
    let alvo = alvos.next().ok_or(rusqlite::Error::InvalidQuery)?;
    if alvos.next().is_some() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(alvo.anotacoes.clone())
}

/// Altera somente a anotação do processo identificado em bloco interno ou de reunião.
/// Retorna false quando o texto já coincide, sem realizar UPDATE.
///
/// # Errors
/// Recusa tipo inadequado, alvo ausente/ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn anotar_processo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    processo: &str,
    texto: &str,
) -> rusqlite::Result<bool> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let alterado =
        anotar_processo_na_transacao(&tx, instalacao, cenario, tipo, numero, processo, texto)?;
    tx.commit()?;
    Ok(alterado)
}

/// Aplica a anotação processual na transação do chamador.
///
/// # Errors
/// Recusa tipo inadequado, alvo ausente/ambíguo, estado diferente, detalhe parcial ou falha SQLite.
pub fn anotar_processo_na_transacao(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    processo: &str,
    texto: &str,
) -> rusqlite::Result<bool> {
    let origem = instalacao.url_base();
    let anterior = anotacao_processo(tx, instalacao, cenario, tipo, numero, processo)?;
    if anterior == texto {
        return Ok(false);
    }
    let alterados = tx.execute(
        "UPDATE sim_bloco_item SET anotacoes=?6
         WHERE origem=?1 AND cenario=?2 AND tipo=?3
           AND numero=?4 AND processo=?5 AND anotacoes=?7",
        params![
            origem,
            cenario,
            tipo.nome(),
            numero,
            processo,
            texto,
            anterior
        ],
    )?;
    if alterados != 1 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bloco_detalhe::{Detalhe, Item, guardar};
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
                        total: 2,
                        faixa: Some((1, 2)),
                        itens: ["007", "7"]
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
    fn anotar_e_limpar_preservando_identidade_e_vizinhos() {
        let (db, origem) = banco();
        let detalhe = |c, n| ler(&db, &origem, c, Tipo::Assinatura, n).unwrap().unwrap();
        let mut esperado = detalhe("a", "1");
        let vizinho = detalhe("a", "2");
        let outro_cenario = detalhe("b", "1");
        for texto in ["  revisão & café  ", "", "   "] {
            assert!(anotar_documento(&db, &origem, "a", "1", "007", texto).unwrap());
            esperado.itens[0].anotacoes = texto.into();
            assert_eq!(detalhe("a", "1"), esperado);
            assert!(!anotar_documento(&db, &origem, "a", "1", "007", texto).unwrap());
            assert_eq!(detalhe("a", "2"), vizinho);
            assert_eq!(detalhe("b", "1"), outro_cenario);
        }
    }

    #[test]
    fn anotar_recusa_estado_parcial_ambiguidade_e_update_ignorado() {
        let (db, origem) = banco();
        let escrever = || anotar_documento(&db, &origem, "a", "1", "007", "novo");
        for (preparar, restaurar) in [
            (
                "UPDATE sim_bloco_linha SET estado='Retornado' WHERE cenario='a' AND numero='1'",
                "UPDATE sim_bloco_linha SET estado='Gerado' WHERE cenario='a' AND numero='1'",
            ),
            (
                "UPDATE sim_bloco_detalhe SET total=3 WHERE cenario='a' AND numero='1'",
                "UPDATE sim_bloco_detalhe SET total=2 WHERE cenario='a' AND numero='1'",
            ),
            (
                "UPDATE sim_bloco_item SET documento='007' WHERE cenario='a' AND numero='1' AND posicao=1",
                "UPDATE sim_bloco_item SET documento='7' WHERE cenario='a' AND numero='1' AND posicao=1",
            ),
            (
                "CREATE TRIGGER ignora_anotacao BEFORE UPDATE OF anotacoes ON sim_bloco_item BEGIN SELECT RAISE(IGNORE); END",
                "DROP TRIGGER ignora_anotacao",
            ),
        ] {
            db.execute_batch(preparar).unwrap();
            let antes = ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap();
            assert!(escrever().is_err());
            assert_eq!(
                ler(&db, &origem, "a", Tipo::Assinatura, "1").unwrap(),
                antes
            );
            db.execute_batch(restaurar).unwrap();
        }
        assert!(anotar_documento(&db, &origem, "a", "1", "0007", "novo").is_err());
        assert!(escrever().unwrap());
    }

    #[test]
    fn anotar_processo_em_interno_e_reuniao() {
        let (mut db, origem) = banco();
        for (tipo, numero) in [(Tipo::Interno, "10"), (Tipo::Reuniao, "11")] {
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
                    total: 1,
                    faixa: Some((1, 1)),
                    itens: vec![Item {
                        processo: "99999.000001/2026-01".into(),
                        documento: None,
                        tipo: None,
                        anotacoes: String::new(),
                    }],
                },
            )
            .unwrap();
            assert!(
                anotar_processo(
                    &db,
                    &origem,
                    "a",
                    tipo,
                    numero,
                    "99999.000001/2026-01",
                    "pauta"
                )
                .unwrap()
            );
            assert!(
                !anotar_processo(
                    &db,
                    &origem,
                    "a",
                    tipo,
                    numero,
                    "99999.000001/2026-01",
                    "pauta"
                )
                .unwrap()
            );
            let lido = ler(&db, &origem, "a", tipo, numero).unwrap().unwrap();
            assert_eq!(lido.itens[0].anotacoes, "pauta");
        }
        assert!(anotar_processo(&db, &origem, "a", Tipo::Assinatura, "1", "p", "novo").is_err());
    }
}
