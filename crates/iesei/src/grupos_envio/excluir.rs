//! Candidato R483 para crates/iesei/src/grupos_envio/excluir.rs.
//! Perfil sintético; não descreve formulário nem efeito SEI real.
//! A conexão deve manter foreign_keys=ON como a bancada.
use super::{Escopo, Grupo, Membro, foto, obter};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

/// Foto exclusiva de exclusão, vinculada também ao cenário sintético.
/// Não é credencial nem assinatura. O prefixo impede reuso da foto de alteração.
#[must_use]
pub fn foto_exclusao(escopo: Escopo<'_>, grupo: &Grupo, membros: &[Membro]) -> String {
    let origem = escopo.instalacao.url_base();
    format!(
        "excluir.{}",
        foto(
            &origem,
            escopo.cenario,
            escopo.unidade,
            &grupo.id,
            &grupo.nome,
            std::iter::once((grupo.descricao.as_str(), ""))
                .chain(membros.iter().map(|m| (m.id.as_str(), m.nome.as_str()))),
        )
    )
}

/// Exclui um único grupo lexical e seus membros; preserva catálogo, oferta e contador.
/// # Errors
/// Grupo ausente, fotografia obsoleta ou erro SQL revertem a transação.
pub fn excluir_com_foto(
    banco: &Connection,
    escopo: Escopo<'_>,
    id: &str,
    esperada: &str,
) -> rusqlite::Result<()> {
    let origem = escopo.instalacao.url_base();
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some((atual, membros)) = obter(&tx, escopo, id)? else {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    };
    if foto_exclusao(escopo, &atual, &membros) != esperada {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.execute(
        "DELETE FROM sim_grupo_envio_membro
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem, escopo.cenario, escopo.unidade, id],
    )?;
    if tx.execute(
        "DELETE FROM sim_grupo_envio
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem, escopo.cenario, escopo.unidade, id],
    )? != 1
    {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grupos_envio::{alterar, criar, listar, semear, unidades};
    use crate::instalacao::Instalacao;

    #[test]
    fn exclusao_escopada_sem_reuso_e_com_rollback() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let a = Instalacao::interpretar("https://a.example.test").unwrap();
        let b = Instalacao::interpretar("https://b.example.test").unwrap();
        let e = Escopo {
            instalacao: &a,
            cenario: "c",
            unidade: "U",
        };
        let outros = [
            Escopo {
                instalacao: &b,
                ..e
            },
            Escopo { cenario: "d", ..e },
            Escopo { unidade: "V", ..e },
        ];
        let oferta = vec![Membro {
            id: "01".into(),
            nome: "M".into(),
        }];
        for escopo in std::iter::once(e).chain(outros) {
            semear(&banco, escopo, &oferta).unwrap();
            assert_eq!(criar(&banco, escopo, "G", "D", &oferta).unwrap(), "1");
            assert_eq!(criar(&banco, escopo, "G", "D", &oferta).unwrap(), "2");
        }
        let (antes, membros) = obter(&banco, e, "1").unwrap().unwrap();
        let foto = foto_exclusao(e, &antes, &membros);
        for escopo in outros {
            assert!(excluir_com_foto(&banco, escopo, "1", &foto).is_err());
            assert_eq!(
                obter(&banco, escopo, "1").unwrap(),
                Some((
                    Grupo {
                        id: "1".into(),
                        nome: "G".into(),
                        descricao: "D".into()
                    },
                    oferta.clone()
                ))
            );
        }
        assert!(excluir_com_foto(&banco, e, "01", &foto).is_err());
        assert!(excluir_com_foto(&banco, e, "2", &foto).is_err());
        assert!(alterar(&banco, e, &antes, &membros, "Novo", "D", &membros).unwrap());
        assert!(excluir_com_foto(&banco, e, "1", &foto).is_err());
        let (atual, membros) = obter(&banco, e, "1").unwrap().unwrap();
        let foto = foto_exclusao(e, &atual, &membros);
        banco
            .execute_batch(
                "CREATE TRIGGER fail_delete BEFORE DELETE ON sim_grupo_envio
             BEGIN SELECT RAISE(ABORT,'fault'); END;",
            )
            .unwrap();
        assert!(excluir_com_foto(&banco, e, "1", &foto).is_err());
        assert_eq!(obter(&banco, e, "1").unwrap(), Some((atual, membros)));
        banco.execute_batch("DROP TRIGGER fail_delete;").unwrap();
        excluir_com_foto(&banco, e, "1", &foto).unwrap();
        assert_eq!(obter(&banco, e, "1").unwrap(), None);
        assert!(excluir_com_foto(&banco, e, "1", &foto).is_err());
        assert_eq!(listar(&banco, e).unwrap().unwrap().len(), 1);
        assert_eq!(unidades(&banco, e).unwrap(), Some(oferta.clone()));
        assert_eq!(criar(&banco, e, "Novo", "", &oferta).unwrap(), "3");
        for escopo in outros {
            assert_eq!(listar(&banco, escopo).unwrap().unwrap().len(), 2);
        }
    }
}
