//! Retirada da projeção receptora na transação de devolução sintética.
use super::{Tipo, ler, paginas_observadas, substituir_pagina};
use crate::instalacao::Instalacao;
use rusqlite::Transaction;

/// Retira uma linha Recebido da lista integral de uma única página.
/// A autoridade e o vínculo entre unidades são responsabilidade do chamador.
/// A transação externa deve ser revertida se a operação falhar.
///
/// # Errors
/// Propaga falhas SQLite ou uma fotografia de lista inválida.
pub fn retirar_recebido(
    tx: &Transaction<'_>,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> rusqlite::Result<bool> {
    let tipo = Tipo::Assinatura;
    let Some(mut pagina) = ler(tx, instalacao, cenario, tipo)? else {
        return Ok(false);
    };
    if paginas_observadas(tx, instalacao, cenario, tipo)? != [1]
        || pagina.total != pagina.linhas.len()
    {
        return Ok(false);
    }
    let Some(posicao) = pagina
        .linhas
        .iter()
        .position(|linha| linha.numero == numero && linha.estado == "Recebido")
    else {
        return Ok(false);
    };
    pagina.linhas.remove(posicao);
    pagina.total = pagina.linhas.len();
    pagina.faixa = (pagina.total != 0).then_some((1, pagina.total));
    substituir_pagina(tx, instalacao, cenario, 1, &pagina)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocos::{Linha, Pagina, acrescentar_assinatura, guardar};
    use rusqlite::{Connection, TransactionBehavior};

    fn banco() -> (Connection, Instalacao) {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        (banco, instalacao)
    }

    fn pagina(ids: &[&str]) -> Pagina {
        Pagina {
            tipo: Tipo::Assinatura,
            total: ids.len(),
            faixa: (!ids.is_empty()).then_some((1, ids.len())),
            linhas: ids
                .iter()
                .map(|id| Linha {
                    numero: (*id).into(),
                    estado: "Recebido".into(),
                    descricao: "Mesmo texto".into(),
                })
                .collect(),
        }
    }

    #[test]
    fn devolucao_intermediaria_preserva_ordem_e_permite_novo_cadastro() {
        let (mut banco, origem) = banco();
        let foto = pagina(&["007", "8", "7"]);
        guardar(&mut banco, &origem, "receptora", &foto).unwrap();
        guardar(&mut banco, &origem, "outra", &foto).unwrap();
        let tx = banco
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        assert!(retirar_recebido(&tx, &origem, "receptora", "8").unwrap());
        tx.commit().unwrap();
        assert_eq!(
            ler(&banco, &origem, "receptora", Tipo::Assinatura).unwrap(),
            Some(pagina(&["007", "7"]))
        );
        assert_eq!(
            acrescentar_assinatura(&banco, &origem, "receptora", "Novo").unwrap(),
            "8"
        );
        assert_eq!(
            ler(&banco, &origem, "outra", Tipo::Assinatura).unwrap(),
            Some(foto)
        );
    }

    #[test]
    fn ultimo_recebido_deixa_lista_vazia_observada_e_permite_cadastro() {
        let (mut banco, origem) = banco();
        guardar(&mut banco, &origem, "receptora", &pagina(&["7"])).unwrap();
        let tx = banco.transaction().unwrap();
        assert!(retirar_recebido(&tx, &origem, "receptora", "7").unwrap());
        tx.commit().unwrap();
        assert_eq!(
            ler(&banco, &origem, "receptora", Tipo::Assinatura).unwrap(),
            Some(pagina(&[]))
        );
        assert_eq!(
            acrescentar_assinatura(&banco, &origem, "receptora", "Novo").unwrap(),
            "1"
        );
    }

    #[test]
    fn recusa_pagina_parcial_e_reverte_falha_durante_reescrita() {
        let (mut banco, origem) = banco();
        let mut parcial = pagina(&["7"]);
        parcial.total = 2;
        guardar(&mut banco, &origem, "parcial", &parcial).unwrap();
        let foto = pagina(&["7", "8"]);
        guardar(&mut banco, &origem, "receptora", &foto).unwrap();
        banco
            .execute_batch(
                "CREATE TRIGGER falhar_reescrita BEFORE INSERT ON sim_bloco_linha
                 BEGIN SELECT RAISE(ABORT, 'falha de teste'); END;",
            )
            .unwrap();
        {
            let tx = banco.transaction().unwrap();
            assert!(!retirar_recebido(&tx, &origem, "parcial", "7").unwrap());
            assert!(retirar_recebido(&tx, &origem, "receptora", "7").is_err());
        }
        assert_eq!(
            ler(&banco, &origem, "parcial", Tipo::Assinatura).unwrap(),
            Some(parcial)
        );
        assert_eq!(
            ler(&banco, &origem, "receptora", Tipo::Assinatura).unwrap(),
            Some(foto)
        );
    }
}
