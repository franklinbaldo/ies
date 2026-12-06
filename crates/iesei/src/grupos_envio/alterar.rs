//! Alteração de grupos na bancada sintética, com fotografia anterior.
use super::{Escopo, Grupo, Membro, obter};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};
use std::collections::HashSet;

/// Comparador sintético reversível, não assinatura nem campo SEI.
/// Campos UTF-8 em hex, delimitados por ponto; a sequência conserva ordem.
#[must_use]
pub fn foto<'a>(
    origem: &str,
    unidade: &str,
    id: &str,
    nome: &str,
    descricao: &str,
    membros: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> String {
    fn campo(saida: &mut String, valor: &str) {
        saida.push('.');
        for b in valor.bytes() {
            for n in [b >> 4, b & 0x0f] {
                let ascii = if n < 10 { b'0' + n } else { b'a' + (n - 10) };
                saida.push(char::from(ascii));
            }
        }
    }
    let mut saida = String::from("v1");
    for valor in [origem, unidade, id, nome, descricao] {
        campo(&mut saida, valor);
    }
    for (id, nome) in membros {
        campo(&mut saida, id);
        campo(&mut saida, nome);
    }
    saida
}

// Compartilhar com o GET de alteração, não com criação/consulta geral.
#[must_use]
pub fn texto_representavel(nome: &str, descricao: &str) -> bool {
    !nome.trim().is_empty()
        && !nome.contains(['\r', '\n', '\0'])
        && !descricao.contains(['\r', '\0'])
}

/// Substitui somente o grupo lexical e verifica fotografia anterior sob lock.
/// Não aloca ID nem altera catálogo/oferta; não regrava membros se iguais.
/// # Errors
/// Recusa fotografia obsoleta, grupo ausente, duplicata ou par novo não oferecido.
pub fn alterar(
    banco: &Connection,
    escopo: Escopo<'_>,
    antes: &Grupo,
    membros_antes: &[Membro],
    nome: &str,
    descricao: &str,
    membros: &[Membro],
) -> rusqlite::Result<bool> {
    let esperada = foto(
        &escopo.instalacao.url_base(),
        escopo.unidade,
        &antes.id,
        &antes.nome,
        &antes.descricao,
        membros_antes
            .iter()
            .map(|m| (m.id.as_str(), m.nome.as_str())),
    );
    alterar_com_foto(
        banco, escopo, &antes.id, &esperada, nome, descricao, membros,
    )
}

/// Compara a foto servida com o estado bruto sob a mesma transação da escrita.
/// # Errors
/// Recusa fotografia obsoleta, estado não representável ou destino inválido.
pub fn alterar_com_foto(
    banco: &Connection,
    escopo: Escopo<'_>,
    id: &str,
    esperada: &str,
    nome: &str,
    descricao: &str,
    membros: &[Membro],
) -> rusqlite::Result<bool> {
    let origem = escopo.instalacao.url_base();
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let Some((atual, atuais)) = obter(&tx, escopo, id)? else {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    };
    if foto(
        &origem,
        escopo.unidade,
        &atual.id,
        &atual.nome,
        &atual.descricao,
        atuais.iter().map(|m| (m.id.as_str(), m.nome.as_str())),
    ) != esperada
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // A admissão é anterior inclusive ao no-op transacional.
    if !texto_representavel(&atual.nome, &atual.descricao) || !texto_representavel(nome, descricao)
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    if atual.nome == nome && atual.descricao == descricao && atuais.as_slice() == membros {
        tx.commit()?;
        return Ok(false);
    }
    let mut ids = HashSet::new();
    for membro in membros {
        if !ids.insert(membro.id.as_str()) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        if let Some(retido) = atuais.iter().find(|a| a.id == membro.id) {
            if retido != membro {
                return Err(rusqlite::Error::InvalidQuery);
            }
        } else {
            let oferecido: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM sim_grupo_envio_unidade
                 WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_unidade=?4 AND nome=?5)",
                params![
                    origem,
                    escopo.cenario,
                    escopo.unidade,
                    membro.id,
                    membro.nome
                ],
                |r| r.get(0),
            )?;
            if !oferecido {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
        }
    }
    if tx.execute(
        "UPDATE sim_grupo_envio SET nome=?5,descricao=?6
         WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
        params![origem, escopo.cenario, escopo.unidade, id, nome, descricao],
    )? != 1
    {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    if atuais.as_slice() != membros {
        tx.execute(
            "DELETE FROM sim_grupo_envio_membro
             WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_grupo=?4",
            params![origem, escopo.cenario, escopo.unidade, id],
        )?;
        for (posicao, membro) in membros.iter().enumerate() {
            let posicao = i64::try_from(posicao).map_err(|_| rusqlite::Error::InvalidQuery)?;
            tx.execute(
                "INSERT INTO sim_grupo_envio_membro VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![
                    origem,
                    escopo.cenario,
                    escopo.unidade,
                    id,
                    membro.id,
                    membro.nome,
                    posicao
                ],
            )?;
        }
    }
    tx.commit()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grupos_envio::{criar, semear};
    use crate::instalacao::Instalacao;

    fn membro(id: &str, nome: &str) -> Membro {
        Membro {
            id: id.into(),
            nome: nome.into(),
        }
    }

    #[test]
    fn alterar_preserva_retido_e_recusa_foto_obsoleta() {
        let banco = Connection::open_in_memory().unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.example.test").unwrap();
        let escopo = Escopo {
            instalacao: &instalacao,
            cenario: "grupo",
            unidade: "A",
        };
        let oferta = [membro("021", "X"), membro("21", "X"), membro("003", "Y")];
        semear(&banco, escopo, &oferta).unwrap();
        let id = criar(&banco, escopo, "Velho", "  A\nB  ", &oferta[..2]).unwrap();
        let (antes, retidos) = obter(&banco, escopo, &id).unwrap().unwrap();
        banco.execute(
            "DELETE FROM sim_grupo_envio_unidade WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_unidade='021'",
            params![instalacao.url_base(), escopo.cenario, escopo.unidade],
        ).unwrap();
        assert!(
            !alterar(
                &banco,
                escopo,
                &antes,
                &retidos,
                &antes.nome,
                &antes.descricao,
                &retidos
            )
            .unwrap()
        );
        let novos = [retidos[0].clone(), oferta[2].clone()];
        assert!(
            alterar(
                &banco,
                escopo,
                &antes,
                &retidos,
                "Novo",
                &antes.descricao,
                &novos
            )
            .unwrap()
        );
        let (depois, membros) = obter(&banco, escopo, &id).unwrap().unwrap();
        assert_eq!(depois.descricao, "  A\nB  ");
        assert_eq!(depois.nome, "Novo");
        assert_eq!(membros, novos);
        assert!(alterar(&banco, escopo, &antes, &retidos, "Obsoleto", "", &retidos).is_err());
        assert_eq!(obter(&banco, escopo, &id).unwrap(), Some((depois, membros)));
    }
}
