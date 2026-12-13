//! R500: candidato pós-#967 para concluir/reabrir sem reescrever lista ou detalhe.
//! Base #967@26f3f77d; hipótese sintética Gerado ↔ Concluído, não replay.
use super::{Tipo, ler, paginas_observadas};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// Conclui um bloco Gerado ou integralmente Retornado da página sintética.
/// A oferta da ação e a confirmação Web pertencem ao chamador.
/// # Errors
/// Propaga erros SQLite; false indica que nenhuma transição foi aplicada.
pub fn concluir_gerado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    transicao(
        banco,
        instalacao,
        cenario,
        Tipo::Assinatura,
        numero,
        "Concluído",
    )
}

/// Reabre um bloco Concluído da página integral sintética.
/// O GET mutador e a confirmação positiva são responsabilidade da camada Web.
/// # Errors
/// Propaga erros SQLite; false indica que nenhuma transição foi aplicada.
pub fn reabrir_concluido(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    reabrir_concluido_tipo(banco, instalacao, cenario, Tipo::Assinatura, numero)
}

/// Reabre um bloco Concluído do tipo informado na página integral sintética.
/// # Errors
/// Propaga erros SQLite; false indica que nenhuma transição foi aplicada.
pub fn reabrir_concluido_tipo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
) -> rusqlite::Result<bool> {
    transicao(banco, instalacao, cenario, tipo, numero, "Gerado")
}

fn transicao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    tipo: Tipo,
    numero: &str,
    depois: &str,
) -> rusqlite::Result<bool> {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Ok(false);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(pagina) = ler(&tx, instalacao, cenario, tipo)? else {
        return Ok(false);
    };
    if paginas_observadas(&tx, instalacao, cenario, tipo)? != [1]
        || pagina.total == 0
        || pagina.total != pagina.linhas.len()
        || pagina.faixa != Some((1, pagina.total))
    {
        return Ok(false);
    }
    let Some(linha) = pagina.linhas.iter().find(|linha| linha.numero == numero) else {
        return Ok(false);
    };
    let antes = linha.estado.as_str();
    let (vinculos, retornados, destinos): (i64, i64, i64) = tx.query_row(
        "SELECT count(*), coalesce(sum(retornado),0),
          (SELECT count(*) FROM sim_bloco_destino_sintetico
           WHERE (origem,cenario,tipo,numero)=(?1,?2,?3,?4))
         FROM sim_bloco_vinculo_sintetico
         WHERE (origem,gerador,tipo,numero)=(?1,?2,?3,?4)",
        params![instalacao.url_base(), cenario, tipo.nome(), numero],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let retorno_integral = vinculos > 0 && retornados == vinculos && destinos == vinculos;
    let permitido = match (antes, depois) {
        ("Gerado", "Concluído") => retornados == 0,
        ("Retornado", "Concluído") => retorno_integral,
        ("Concluído", "Gerado") => retornados == 0 || retorno_integral,
        _ => false,
    };
    if !permitido {
        return Ok(false);
    }
    let afetadas = tx.execute(
        "UPDATE sim_bloco_linha SET estado=?6
             WHERE (origem,cenario,tipo,pagina,numero,estado)=(?1,?2,?3,1,?4,?5)",
        params![
            instalacao.url_base(),
            cenario,
            tipo.nome(),
            numero,
            antes,
            depois
        ],
    )?;
    if afetadas != 1 {
        return Ok(false);
    }
    if depois == "Gerado" && retorno_integral {
        let resetados = tx.execute(
            "UPDATE sim_bloco_vinculo_sintetico SET retornado=0
             WHERE (origem,gerador,tipo,numero,retornado)=(?1,?2,?3,?4,1)",
            params![instalacao.url_base(), cenario, tipo.nome(), numero],
        )?;
        if i64::try_from(resetados).ok() != Some(vinculos) {
            return Ok(false);
        }
    }
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocos::{Linha, Pagina, guardar};

    #[test]
    fn altera_so_estado_lexical_na_unidade() {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let original = Pagina {
            tipo: Tipo::Assinatura,
            total: 3,
            faixa: Some((1, 3)),
            linhas: [("007", "Gerado"), ("7", "Gerado"), ("8", "Recebido")]
                .into_iter()
                .map(|(numero, estado)| Linha {
                    numero: numero.into(),
                    estado: estado.into(),
                    descricao: format!("Bloco {numero}"),
                })
                .collect(),
        };
        guardar(&mut banco, &origem, "u", &original).unwrap();
        guardar(&mut banco, &origem, "v", &original).unwrap();
        assert!(concluir_gerado(&banco, &origem, "u", "007").unwrap());
        let mut esperado = original.clone();
        "Concluído".clone_into(&mut esperado.linhas[0].estado);
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado.clone())
        );
        assert_eq!(
            ler(&banco, &origem, "v", Tipo::Assinatura).unwrap(),
            Some(original)
        );
        assert!(!concluir_gerado(&banco, &origem, "u", "007").unwrap());
        assert!(!concluir_gerado(&banco, &origem, "u", "8").unwrap());
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(esperado)
        );
    }

    #[test]
    fn concluir_reabrir_preserva_identidade_e_recusa_repeticao() {
        let mut banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let original = Pagina {
            tipo: Tipo::Assinatura,
            total: 3,
            faixa: Some((1, 3)),
            linhas: [("007", "Gerado"), ("7", "Concluído"), ("8", "Recebido")]
                .into_iter()
                .map(|(numero, estado)| Linha {
                    numero: numero.into(),
                    estado: estado.into(),
                    descricao: format!("Bloco {numero}"),
                })
                .collect(),
        };
        guardar(&mut banco, &origem, "u", &original).unwrap();
        guardar(&mut banco, &origem, "v", &original).unwrap();
        assert!(!reabrir_concluido(&banco, &origem, "u", "007").unwrap());
        assert!(concluir_gerado(&banco, &origem, "u", "007").unwrap());
        assert!(reabrir_concluido(&banco, &origem, "u", "007").unwrap());
        assert!(!reabrir_concluido(&banco, &origem, "u", "007").unwrap());
        assert!(!reabrir_concluido(&banco, &origem, "u", "8").unwrap());
        assert_eq!(
            ler(&banco, &origem, "u", Tipo::Assinatura).unwrap(),
            Some(original.clone())
        );
        assert_eq!(
            ler(&banco, &origem, "v", Tipo::Assinatura).unwrap(),
            Some(original)
        );
    }
}
