//! Candidato R501: exclusão focal na bancada sintética, sem wire externo.
use super::{Pagina, Tipo, ler, paginas_observadas, substituir_pagina};
use crate::{bloco_detalhe, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

const ORIGEM: &str = "https://sei.test/sei";
const TIPO: Tipo = Tipo::Assinatura;

fn candidato(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<Option<(Pagina, usize)>> {
    if instalacao.url_base() != ORIGEM
        || numero.is_empty()
        || !numero.bytes().all(|b| b.is_ascii_digit())
    {
        return Ok(None);
    }
    let fk: i64 = banco.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
    if fk != 1 {
        return Ok(None);
    }
    let Some(pagina) = ler(banco, instalacao, cenario, TIPO)? else {
        return Ok(None);
    };
    if paginas_observadas(banco, instalacao, cenario, TIPO)? != [1]
        || pagina.total != pagina.linhas.len()
        || (pagina.total != 0 && pagina.faixa != Some((1, pagina.total)))
    {
        return Ok(None);
    }
    let Some(posicao) = pagina
        .linhas
        .iter()
        .position(|linha| linha.numero == numero && linha.estado == "Gerado")
    else {
        return Ok(None);
    };
    let Some(detalhe) = bloco_detalhe::ler(banco, instalacao, cenario, TIPO, numero)? else {
        return Ok(None);
    };
    if detalhe.total != 0 || detalhe.faixa.is_some() || !detalhe.itens.is_empty() {
        return Ok(None);
    }
    let vinculado: bool = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM sim_bloco_vinculo_sintetico
         WHERE origem=?1 AND (gerador=?2 OR receptor=?2) AND tipo=?3 AND numero=?4)",
        params![ORIGEM, cenario, TIPO.nome(), numero],
        |r| r.get(0),
    )?;
    if vinculado {
        return Ok(None);
    }
    Ok(Some((pagina, posicao)))
}

/// Indica elegibilidade sem escrita; a mutação repete a verificação em transação.
/// # Errors
/// Propaga erros SQLite ou representação inconsistente.
pub fn exclusao_vazia_oferecida(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    Ok(candidato(banco, instalacao, cenario, numero)?.is_some())
}

/// Exclui exclusivamente bloco Gerado, vazio observado e sem vínculos.
/// Não infere vazio de ausência de detalhe, nem exclui projeção receptora.
///
/// # Errors
/// Propaga erros SQLite e inconsistências de estado; nenhuma escrita parcial.
pub fn excluir_vazio(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some((mut pagina, posicao)) = candidato(&tx, instalacao, cenario, numero)? else {
        return Ok(false);
    };
    // Reserva lexical para o alocador existente (maior_reservado, parse u64).
    tx.execute(
        "INSERT INTO sim_bloco_numero_retirado(origem,cenario,tipo,numero)
         VALUES(?1,?2,?3,?4) ON CONFLICT(origem,cenario,tipo,numero) DO NOTHING",
        params![ORIGEM, cenario, TIPO.nome(), numero],
    )?;
    for tabela in [
        "sim_bloco_destino_sintetico",
        "sim_bloco_geradora_sintetica",
        "sim_bloco_cadastro_sintetico",
        "sim_bloco_detalhe",
    ] {
        tx.execute(
            &format!(
                "DELETE FROM {tabela} WHERE origem=?1 AND cenario=?2 AND tipo=?3 AND numero=?4"
            ),
            params![ORIGEM, cenario, TIPO.nome(), numero],
        )?;
    }
    pagina.linhas.remove(posicao);
    pagina.total = pagina.linhas.len();
    pagina.faixa = (pagina.total != 0).then_some((1, pagina.total));
    substituir_pagina(&tx, instalacao, cenario, 1, &pagina)?;
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocos::{Pagina, acrescentar_assinatura, guardar};

    fn banco() -> (Connection, Instalacao) {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        crate::banco_cassettes::iniciar(&db).unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        for cenario in ["a", "b"] {
            guardar(
                &mut db,
                &origem,
                cenario,
                &Pagina {
                    tipo: TIPO,
                    total: 0,
                    faixa: None,
                    linhas: vec![],
                },
            )
            .unwrap();
            for descricao in ["Vizinho", "Alvo"] {
                acrescentar_assinatura(&db, &origem, cenario, descricao).unwrap();
            }
        }
        (db, origem)
    }

    #[test]
    fn exclui_vazio_sem_reusar_identidade_nem_alterar_homonimo() {
        let (db, origem) = banco();
        let outro = ler(&db, &origem, "b", TIPO).unwrap();
        let vizinho = bloco_detalhe::ler(&db, &origem, "a", TIPO, "1").unwrap();
        assert!(excluir_vazio(&db, &origem, "a", "2").unwrap());
        assert!(!excluir_vazio(&db, &origem, "a", "2").unwrap());
        let pagina = ler(&db, &origem, "a", TIPO).unwrap().unwrap();
        assert_eq!(pagina.total, 1);
        assert_eq!(pagina.faixa, Some((1, 1)));
        assert_eq!(pagina.linhas[0].numero, "1");
        assert!(
            bloco_detalhe::ler(&db, &origem, "a", TIPO, "2")
                .unwrap()
                .is_none()
        );
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, "a", TIPO, "1").unwrap(),
            vizinho
        );
        assert_eq!(ler(&db, &origem, "b", TIPO).unwrap(), outro);
        assert_eq!(
            acrescentar_assinatura(&db, &origem, "a", "Outro").unwrap(),
            "3"
        );
    }

    #[test]
    fn exclui_vazio_reverte_reserva_e_detalhe_se_lista_falhar() {
        let (db, origem) = banco();
        let antes = ler(&db, &origem, "a", TIPO).unwrap();
        let detalhe = bloco_detalhe::ler(&db, &origem, "a", TIPO, "2").unwrap();
        db.execute_batch(
            "CREATE TRIGGER falha BEFORE INSERT ON sim_bloco_linha
             BEGIN SELECT RAISE(ABORT,'teste'); END;",
        )
        .unwrap();
        assert!(excluir_vazio(&db, &origem, "a", "2").is_err());
        assert_eq!(ler(&db, &origem, "a", TIPO).unwrap(), antes);
        assert_eq!(
            bloco_detalhe::ler(&db, &origem, "a", TIPO, "2").unwrap(),
            detalhe
        );
        let reservas: i64 = db
            .query_row(
                "SELECT count(*) FROM sim_bloco_numero_retirado WHERE cenario='a'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(reservas, 0);
    }
}
