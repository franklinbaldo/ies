//! Oferta, contatos e confirmação da liberação na bancada.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Debug, PartialEq, Eq)]
pub struct Contato {
    pub id: String,
    pub nome: String,
    pub email: String,
    pub participante: String,
    pub externo: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Oferta {
    pub remetente: String,
    pub contatos: Vec<Contato>,
}

/// Grava a oferta no mesmo escopo de uma lista de acessos já observada.
///
/// # Errors
/// Propaga falhas SQLite, inclusive referências e contatos duplicados.
pub fn guardar(
    banco: &mut Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    oferta: &Oferta,
) -> rusqlite::Result<()> {
    let origem = instalacao.url_base();
    let tx = banco.transaction()?;
    tx.execute(
        "INSERT INTO sim_liberacao_acesso_externo
         (origem, cenario, id_procedimento, unidade, remetente) VALUES (?1,?2,?3,?4,?5)
         ON CONFLICT (origem, cenario, id_procedimento, unidade)
         DO UPDATE SET remetente=excluded.remetente",
        params![origem, cenario, processo, unidade, oferta.remetente],
    )?;
    tx.execute(
        "DELETE FROM sim_liberacao_acesso_externo_contato
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
        params![origem, cenario, processo, unidade],
    )?;
    for contato in &oferta.contatos {
        tx.execute(
            "INSERT INTO sim_liberacao_acesso_externo_contato
             (origem, cenario, id_procedimento, unidade, id_contato, nome, email,
              id_participante, id_usuario_externo)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                origem,
                cenario,
                processo,
                unidade,
                contato.id,
                contato.nome,
                contato.email,
                contato.participante,
                contato.externo,
            ],
        )?;
    }
    tx.commit()
}

/// Lê somente a oferta e os contatos do processo e unidade solicitados.
///
/// # Errors
/// Propaga falhas de leitura SQLite.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
) -> rusqlite::Result<Option<Oferta>> {
    let origem = instalacao.url_base();
    let escopo = params![origem, cenario, processo, unidade];
    let remetente = banco
        .query_row(
            "SELECT remetente FROM sim_liberacao_acesso_externo
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4",
            escopo,
            |linha| linha.get(0),
        )
        .optional()?;
    let Some(remetente) = remetente else {
        return Ok(None);
    };
    let contatos = banco
        .prepare(
            "SELECT id_contato, nome, email, id_participante, id_usuario_externo
             FROM sim_liberacao_acesso_externo_contato
             WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4
             ORDER BY id_contato",
        )?
        .query_map(escopo, |linha| {
            Ok(Contato {
                id: linha.get(0)?,
                nome: linha.get(1)?,
                email: linha.get(2)?,
                participante: linha.get(3)?,
                externo: linha.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(Oferta {
        remetente,
        contatos,
    }))
}

#[derive(Debug)]
pub struct Solicitacao<'a> {
    pub contato: &'a Contato,
    pub email: &'a str,
    pub dias: u32,
}

/// Insere uma entrada ativa se o contato e o escopo continuam ofertados.
///
/// # Errors
/// Propaga falhas SQLite. Uma oferta divergente retorna `None`.
pub fn liberar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    pedido: Solicitacao<'_>,
) -> rusqlite::Result<Option<String>> {
    let origem = instalacao.url_base();
    banco
        .query_row(
            "INSERT INTO sim_processo_acesso_externo_item
             (origem, cenario, id_procedimento, unidade, posicao, id_acesso,
              destinatario, email, unidade_que_liberou, liberada_em, validade, visualizacao, cancelada_em)
             SELECT c.origem, c.cenario, c.id_procedimento, c.unidade,
                    COALESCE(MAX(i.posicao), -1) + 1,
                    CAST(COALESCE(MAX(CAST(i.id_acesso AS INTEGER)), 0) + 1 AS TEXT),
                    c.nome, ?6, c.unidade, strftime('%d/%m/%Y %H:%M', 'now'),
                    strftime('%d/%m/%Y', 'now', '+' || ?7 || ' days'), '', ''
             FROM sim_liberacao_acesso_externo_contato c
             LEFT JOIN sim_processo_acesso_externo_item i
               ON i.origem=c.origem AND i.cenario=c.cenario
               AND i.id_procedimento=c.id_procedimento AND i.unidade=c.unidade
             WHERE c.origem=?1 AND c.cenario=?2 AND c.id_procedimento=?3 AND c.unidade=?4
               AND c.id_contato=?5 AND c.nome=?8 AND c.id_participante=?9 AND c.id_usuario_externo=?10
               AND (c.id_usuario_externo='' OR c.email=?6 COLLATE NOCASE)
               AND ?6 != '' AND ?7 > 0
             GROUP BY c.origem, c.cenario, c.id_procedimento, c.unidade, c.nome
             HAVING COALESCE(MAX(CAST(i.id_acesso AS INTEGER)), 0) < 9223372036854775807
             RETURNING id_acesso",
            params![
                origem, cenario, processo, unidade, pedido.contato.id, pedido.email, pedido.dias,
                pedido.contato.nome, pedido.contato.participante, pedido.contato.externo,
            ],
            |linha| linha.get(0),
        )
        .optional()
}

/// Documento disponível no processo para seleção parcial em acesso externo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocoloSelecionavel {
    pub id_documento: String,
    pub numero_sei: String,
    pub tipo: String,
}

fn nao_cancelado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_documento: &str,
    processo: &str,
) -> rusqlite::Result<bool> {
    let situacao = crate::cancelamento_documento::consultar(
        banco,
        instalacao,
        cenario,
        id_documento,
        processo,
    )?;
    Ok(!matches!(
        situacao,
        Some(crate::cancelamento_documento::Situacao::Cancelado { .. })
    ))
}

/// Lista todos os documentos disponíveis no processo (versionados, internos e externos).
///
/// # Errors
/// Propaga falhas SQLite.
pub fn protocolos_selecionaveis(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
) -> rusqlite::Result<Vec<ProtocoloSelecionavel>> {
    let mut saida = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for id in crate::documento_versoes::ids_do_processo(banco, instalacao, cenario, processo)? {
        if let Some(doc) =
            crate::documento_versoes::ler(banco, instalacao, cenario, &id).map_err(|e| match e {
                crate::documento_versoes::ErroDocumentoVersoes::Sqlite(err) => err,
                crate::documento_versoes::ErroDocumentoVersoes::DadoInvalido => {
                    rusqlite::Error::InvalidQuery
                }
            })?
            && nao_cancelado(banco, instalacao, cenario, &id, processo)?
            && vistos.insert(id.clone())
        {
            saida.push(ProtocoloSelecionavel {
                id_documento: id,
                numero_sei: doc.numero,
                tipo: doc.tipo,
            });
        }
    }
    for doc in crate::documentos_simulados::documentos(banco, instalacao, cenario, processo)? {
        let id = doc.id.to_string();
        if !vistos.contains(&id)
            && nao_cancelado(banco, instalacao, cenario, &id, processo)?
            && vistos.insert(id.clone())
        {
            saida.push(ProtocoloSelecionavel {
                id_documento: id,
                numero_sei: doc.numero_sei,
                tipo: doc.tipo,
            });
        }
    }
    for doc in crate::pdf_externo::documentos(banco, instalacao, cenario, processo).map_err(
        |e| match e {
            crate::pdf_externo::ErroPdfExterno::Sqlite(err) => err,
            _ => rusqlite::Error::InvalidQuery,
        },
    )? {
        let id = doc.id_publico();
        if !vistos.contains(&id)
            && nao_cancelado(banco, instalacao, cenario, &id, processo)?
            && vistos.insert(id.clone())
        {
            saida.push(ProtocoloSelecionavel {
                id_documento: id,
                numero_sei: doc.numero_sei,
                tipo: doc.tipo,
            });
        }
    }
    Ok(saida)
}

/// Grava os documentos autorizados para uma liberação parcial existente.
///
/// # Errors
/// Propaga falhas SQLite. Recusa lista vazia ou acesso ausente.
pub fn marcar_parcial(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    id_acesso: &str,
    documentos: &[&str],
) -> rusqlite::Result<()> {
    if documentos.is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let origem = instalacao.url_base();
    let tx = banco.unchecked_transaction()?;
    let existe: bool = tx.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM sim_processo_acesso_externo_item
            WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4 AND id_acesso=?5
        )",
        params![origem, cenario, processo, unidade, id_acesso],
        |linha| linha.get(0),
    )?;
    if !existe {
        return Err(rusqlite::Error::InvalidQuery);
    }
    for id_documento in documentos {
        tx.execute(
            "INSERT INTO sim_processo_acesso_externo_documento
             (origem, cenario, id_procedimento, unidade, id_acesso, id_documento)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![origem, cenario, processo, unidade, id_acesso, id_documento],
        )?;
    }
    tx.commit()
}

/// Lê os IDs de documentos autorizados em uma liberação parcial.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn documentos_liberados(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    unidade: &str,
    id_acesso: &str,
) -> rusqlite::Result<Vec<String>> {
    let mut consulta = banco.prepare(
        "SELECT id_documento FROM sim_processo_acesso_externo_documento
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND unidade=?4 AND id_acesso=?5
         ORDER BY rowid",
    )?;
    let linhas = consulta.query_map(
        params![instalacao.url_base(), cenario, processo, unidade, id_acesso],
        |linha| linha.get(0),
    )?;
    linhas.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes::{ControleResumido, Linha, iniciar};
    use crate::documentos_simulados::{self, Processo, Tipo};
    use crate::observacao::{FaixaObservada, TabelaObservada, UnidadeExibida};

    #[test]
    fn registra_e_rele_documentos_de_acesso_parcial() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let cenario = "parcial";
        crate::banco_cassettes::guardar(
            &mut banco,
            cenario,
            &ControleResumido {
                instalacao: origem.clone(),
                unidade: UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: TabelaObservada {
                    total_declarado: Some(0),
                    faixa_observada: None,
                    linhas: vec![],
                },
                gerados: TabelaObservada {
                    total_declarado: Some(1),
                    faixa_observada: Some(FaixaObservada::nova(1, 1).unwrap()),
                    linhas: vec![Linha {
                        id: "10".into(),
                        numero: "00001.000001/2026-01".into(),
                        visualizado: true,
                        sigiloso: false,
                    }],
                },
            },
        )
        .unwrap();
        documentos_simulados::registrar_processo(
            &banco,
            &origem,
            cenario,
            &Processo {
                id: "10".into(),
                nup: "00001.000001/2026-01".into(),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
        crate::processo_acessos_externos::guardar(&mut banco, &origem, cenario, "10", "TESTE", &[])
            .unwrap();
        let contato = || Contato {
            id: "7".into(),
            nome: "Pessoa".into(),
            email: "p@example.test".into(),
            participante: "1".into(),
            externo: "".into(),
        };
        guardar(
            &mut banco,
            &origem,
            cenario,
            "10",
            "TESTE",
            &Oferta {
                remetente: "u@example.test".into(),
                contatos: vec![contato()],
            },
        )
        .unwrap();
        documentos_simulados::registrar_tipo(
            &banco,
            &origem,
            cenario,
            "10",
            &Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let d1 = documentos_simulados::criar(&banco, &origem, cenario, "10", "291", "").unwrap();
        let d2 = documentos_simulados::criar(&banco, &origem, cenario, "10", "291", "").unwrap();
        let lista = protocolos_selecionaveis(&banco, &origem, cenario, "10").unwrap();
        assert_eq!(lista.len(), 2);
        let id_acesso = liberar(
            &banco,
            &origem,
            cenario,
            "10",
            "TESTE",
            Solicitacao {
                contato: &contato(),
                email: "p@example.test",
                dias: 5,
            },
        )
        .unwrap()
        .unwrap();
        let id1 = d1.id.to_string();
        let id2 = d2.id.to_string();
        marcar_parcial(&banco, &origem, cenario, "10", "TESTE", &id_acesso, &[&id1]).unwrap();
        assert_eq!(
            documentos_liberados(&banco, &origem, cenario, "10", "TESTE", &id_acesso).unwrap(),
            vec![id1]
        );
        assert_ne!(id2, "");
    }
}
