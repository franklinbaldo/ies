//! Série destinada à publicação relacionada e vínculo com o documento criado.
use crate::cancelamento_documento::{Situacao, consultar};
use crate::documentos_simulados::{Documento, ErroDocumentosSimulados, criar_na_transacao};
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

/// Registra uma publicação concluída que oferece criação relacionada.
///
/// # Errors
/// Propaga erro SQLite. Retorna falso quando a publicação ou série não existe.
pub fn registrar_oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    origem: &str,
    serie: &str,
) -> rusqlite::Result<bool> {
    let alterados = banco.execute(
        "UPDATE sim_publicacao_documento SET id_serie_relacionada=?5
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
           AND agendamento IS NULL AND id_serie_relacionada IS NULL
           AND EXISTS(SELECT 1 FROM sim_tipo
                      WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_serie=?5)
           AND EXISTS(SELECT 1 FROM documento_simulado
                      WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4)",
        params![instalacao.url_base(), cenario, processo, origem, serie],
    )?;
    Ok(alterados == 1)
}

/// Consulta a série publicada para este documento no processo.
///
/// # Errors
/// Propaga a falha SQLite.
pub fn serie_oferecida(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    origem: &str,
) -> rusqlite::Result<Option<String>> {
    banco
        .query_row(
            "SELECT id_serie_relacionada FROM sim_publicacao_documento
         WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento=?4
           AND id_serie_relacionada IS NOT NULL",
            params![instalacao.url_base(), cenario, processo, origem],
            |linha| linha.get(0),
        )
        .optional()
}

pub struct Cadastro<'a> {
    pub origem: &'a str,
    pub serie: &'a str,
    pub descricao: &'a str,
}

/// Cria o documento interno e persiste o vínculo na mesma transação.
///
/// # Errors
/// Propaga as falhas da criação, da validação ou da escrita SQLite.
pub fn criar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    cadastro: Cadastro<'_>,
) -> Result<Option<Documento>, ErroDocumentosSimulados> {
    let transacao = banco.unchecked_transaction()?;
    if serie_oferecida(&transacao, instalacao, cenario, processo, cadastro.origem)?.as_deref()
        != Some(cadastro.serie)
        || consultar(&transacao, instalacao, cenario, cadastro.origem, processo)?
            != Some(Situacao::Disponivel)
    {
        return Ok(None);
    }
    let documento = criar_na_transacao(
        &transacao,
        instalacao,
        cenario,
        processo,
        cadastro.serie,
        cadastro.descricao,
    )?;
    transacao.execute(
        "INSERT INTO sim_publicacao_relacionada (origem, cenario, processo, documento_origem, documento_novo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![instalacao.url_base(), cenario, processo, cadastro.origem, documento.id],
    )?;
    transacao.commit()?;
    Ok(Some(documento))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentos_simulados::{self, Processo, Tipo};
    use crate::publicacao_documento::{Publicacao, registrar};

    #[test]
    fn vinculo_e_criacao_tem_o_mesmo_commit() {
        let banco = Connection::open_in_memory().unwrap();
        banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
        crate::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let (cenario, processo) = ("relacionada", "10");
        documentos_simulados::registrar_processo(
            &banco,
            &instalacao,
            cenario,
            &Processo {
                id: processo.into(),
                nup: "00001.000001/2026-01".into(),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
        documentos_simulados::registrar_tipo(
            &banco,
            &instalacao,
            cenario,
            processo,
            &Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let fonte =
            documentos_simulados::criar(&banco, &instalacao, cenario, processo, "291", "").unwrap();
        let origem = fonte.id.to_string();
        registrar(
            &banco,
            &instalacao,
            cenario,
            processo,
            &origem,
            &Publicacao {
                numero: fonte.numero_sei,
                agendamento: None,
                tipo: fonte.tipo,
                veiculo: "Boletim".into(),
                data: "30/11/2026".into(),
                motivo: "Publicação".into(),
                resumo: String::new(),
            },
        )
        .unwrap();
        assert!(registrar_oferta(&banco, &instalacao, cenario, processo, &origem, "291").unwrap());
        let gerar = || {
            criar(
                &banco,
                &instalacao,
                cenario,
                processo,
                Cadastro {
                    origem: &origem,
                    serie: "291",
                    descricao: "Relacionada",
                },
            )
        };
        banco
            .execute_batch(
                "CREATE TRIGGER falhar_vinculo BEFORE INSERT ON sim_publicacao_relacionada
             BEGIN SELECT RAISE(ABORT, 'falha simulada'); END;",
            )
            .unwrap();
        assert!(gerar().is_err());
        assert_eq!(
            documentos_simulados::documentos(&banco, &instalacao, cenario, processo)
                .unwrap()
                .len(),
            1,
        );
        banco.execute_batch("DROP TRIGGER falhar_vinculo").unwrap();
        let criada = gerar().unwrap().unwrap();
        let nova = banco
            .query_row(
                "SELECT documento_novo FROM sim_publicacao_relacionada
             WHERE origem=?1 AND cenario=?2 AND processo=?3 AND documento_origem=?4",
                params![instalacao.url_base(), cenario, processo, origem],
                |linha| linha.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(nova, criada.id);
        assert!(
            !documentos_simulados::exclusao::aplicar(
                &banco,
                &instalacao,
                cenario,
                processo,
                &origem
            )
            .unwrap()
        );
        assert!(
            documentos_simulados::exclusao::aplicar(
                &banco,
                &instalacao,
                cenario,
                processo,
                &criada.id.to_string(),
            )
            .unwrap()
        );
        let vinculos: i64 = banco
            .query_row(
                "SELECT COUNT(*) FROM sim_publicacao_relacionada",
                [],
                |linha| linha.get(0),
            )
            .unwrap();
        assert_eq!(vinculos, 0);
        assert!(
            serie_oferecida(&banco, &instalacao, cenario, processo, &origem)
                .unwrap()
                .is_some()
        );
    }
}
