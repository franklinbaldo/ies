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
               AND CAST(id AS TEXT)=?6 AND cancelamento='' AND utilizacao=''",
            (origem, cenario, processo, documento, unidade, acesso),
        )
        .map(|afetadas| afetadas == 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assinaturas_externas::{Oferta, Usuario, liberar, listar, semear};
    use crate::banco_cassettes::iniciar;
    use crate::instalacao::Instalacao;

    #[test]
    fn cancelar_recusa_liberacao_ja_utilizada() {
        let banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "teste",
            processo: "10",
            documento: "20",
            unidade: "UNIDADE",
        };
        semear(
            &banco,
            &escopo,
            &Oferta {
                remetente: "rem@sei.test".into(),
                usuarios: vec![Usuario {
                    id: "1".into(),
                    nome: "Pessoa".into(),
                    email: "p@sei.test".into(),
                }],
            },
        )
        .unwrap();
        let utilizada = liberar(&banco, &escopo, "1", 10).unwrap().unwrap();
        let ativa = liberar(&banco, &escopo, "1", 10).unwrap().unwrap();
        banco
            .execute(
                "UPDATE sim_assinatura_externa_liberacao SET utilizacao='01/01/2026 10:00' WHERE CAST(id AS TEXT)=?1",
                [&utilizada],
            )
            .unwrap();

        assert_eq!(cancelar(&banco, &escopo, &utilizada), Ok(false));
        assert_eq!(cancelar(&banco, &escopo, &ativa), Ok(true));

        let linhas = listar(&banco, &escopo).unwrap();
        let l_util = linhas.iter().find(|l| l.id == utilizada).unwrap();
        let l_ativa = linhas.iter().find(|l| l.id == ativa).unwrap();
        assert_eq!(l_util.cancelamento, "");
        assert!(!l_ativa.cancelamento.is_empty());
    }
}
