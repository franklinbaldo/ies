//! R500: candidato pós-#967 para concluir/reabrir sem reescrever lista ou detalhe.
//! Base #967@26f3f77d; hipótese sintética Gerado ↔ Concluído, não replay.
use super::{Tipo, ler, paginas_observadas};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// Conclui um bloco Gerado da página integral sintética, preservando o ID lexical.
/// A oferta da ação e a confirmação Web pertencem ao chamador.
/// # Errors
/// Propaga erros SQLite; false indica que nenhuma transição foi aplicada.
pub fn concluir_gerado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    transicao(banco, instalacao, cenario, numero, "Gerado", "Concluído")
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
    transicao(banco, instalacao, cenario, numero, "Concluído", "Gerado")
}

fn transicao(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
    antes: &str,
    depois: &str,
) -> rusqlite::Result<bool> {
    if instalacao.url_base() != "https://sei.test/sei" {
        return Ok(false);
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some(pagina) = ler(&tx, instalacao, cenario, Tipo::Assinatura)? else {
        return Ok(false);
    };
    if paginas_observadas(&tx, instalacao, cenario, Tipo::Assinatura)? != [1]
        || pagina.total == 0
        || pagina.total != pagina.linhas.len()
        || pagina.faixa != Some((1, pagina.total))
    {
        return Ok(false);
    }
    let afetadas = tx.execute(
        "UPDATE sim_bloco_linha SET estado=?5
             WHERE (origem,cenario,tipo,pagina,numero,estado)=(?1,?2,'assinatura',1,?3,?4)",
        params![instalacao.url_base(), cenario, numero, antes, depois],
    )?;
    if afetadas != 1 {
        return Ok(false);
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
