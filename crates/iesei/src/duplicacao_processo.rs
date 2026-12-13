//! Duplicação seletiva no banco descartável do anti-IES.
mod multiplo;
pub use multiplo::{PedidoVarios, duplicar_varios};
use crate::{instalacao::Instalacao, processos};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Oferecido {
    pub id: String,
    pub numero: String,
    pub tipo: String,
}

/// Lista, em ordem estável, os documentos internos com revisão disponível.
///
/// # Errors
/// Propaga falhas SQLite.
pub fn oferta(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
) -> rusqlite::Result<Vec<Oferecido>> {
    let mut consulta = banco.prepare(
        "SELECT d.id_documento, d.numero, d.tipo FROM documento_simulado d
         WHERE d.origem=?1 AND d.cenario=?2 AND d.id_procedimento=?3
           AND EXISTS (SELECT 1 FROM documento_revisao r
                       WHERE r.origem=d.origem AND r.cenario=d.cenario
                         AND r.id_documento=d.id_documento)
           AND NOT EXISTS (SELECT 1 FROM documento_cancelamento c
                           WHERE c.origem=d.origem AND c.cenario=d.cenario
                             AND c.id_documento=d.id_documento)
         ORDER BY d.id_documento",
    )?;
    consulta
        .query_map(params![instalacao.url_base(), cenario, processo], |r| {
            Ok(Oferecido {
                id: r.get(0)?,
                numero: r.get(1)?,
                tipo: r.get(2)?,
            })
        })?
        .collect()
}

pub struct Pedido<'a> {
    pub origem: &'a str,
    pub unidade: &'a str,
    pub documento: &'a str,
    pub oferecidos: &'a [Oferecido],
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroDuplicacao {
    Sqlite(#[from] rusqlite::Error),
    EstadoDoProcesso(#[from] processos::ErroProcessos),
    OfertaAlterada,
    ProcessoNaoAberto,
}

fn seguinte(numero: i64) -> rusqlite::Result<i64> {
    numero.checked_add(1).ok_or(rusqlite::Error::InvalidQuery)
}

/// Cria o novo processo e uma revisão inicial do documento escolhido.
///
/// # Errors
/// Recusa uma oferta desatualizada e origem fechada na unidade ativa.
/// Qualquer falha desfaz os registros da cópia juntos.
pub fn duplicar(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    pedido: Pedido<'_>,
) -> Result<String, ErroDuplicacao> {
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let origem = instalacao.url_base();
    let processo = processos::ler(&tx, instalacao, cenario, pedido.origem)?
        .filter(|proc| proc.pode_incluir_documento(pedido.unidade))
        .ok_or(ErroDuplicacao::ProcessoNaoAberto)?;
    let atuais = oferta(&tx, instalacao, cenario, pedido.origem)?;
    if atuais != pedido.oferecidos || !atuais.iter().any(|doc| doc.id == pedido.documento) {
        return Err(ErroDuplicacao::OfertaAlterada);
    }

    let novo_processo = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(CAST(id_procedimento AS INTEGER)) AS limite
            FROM sim_processo WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(CAST(id_procedimento AS INTEGER))
            FROM processo_excluido WHERE origem=?1 AND cenario=?2
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?
    .to_string();
    let sequencia = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(CAST(substr(nup, 7, 6) AS INTEGER)) AS limite FROM sim_processo
            WHERE origem=?1 AND cenario=?2 AND nup LIKE '99999.______/%'
            UNION ALL
            SELECT MAX(CAST(substr(nup, 7, 6) AS INTEGER)) FROM processo_excluido
            WHERE origem=?1 AND cenario=?2 AND nup LIKE '99999.______/%'
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?;
    if sequencia > 999_999 {
        return Err(rusqlite::Error::InvalidQuery.into());
    }
    let nup = format!("99999.{sequencia:06}/2026-00");
    let id_documento = seguinte(tx.query_row(
        "SELECT COALESCE(MAX(limite), 0) FROM (
            SELECT MAX(MAX(CAST(id_documento AS INTEGER), CAST(numero AS INTEGER))) AS limite
            FROM documento_simulado WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(1000000 + id_documento) FROM sim_documento WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(8000000000000 + id) FROM externo_documento WHERE origem=?1 AND cenario=?2
            UNION ALL
            SELECT MAX(MAX(CAST(id_documento AS INTEGER), CAST(numero AS INTEGER)))
            FROM documento_excluido WHERE origem=?1 AND cenario=?2
         )",
        params![origem, cenario],
        |r| r.get(0),
    )?)?;
    let numero_documento = format!("{:07}", seguinte(id_documento)?);
    let id_documento = id_documento.to_string();

    tx.execute(
        "INSERT INTO sim_processo (origem, cenario, id_procedimento, nup, unidade)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![origem, cenario, novo_processo, nup, pedido.unidade],
    )?;
    tx.execute(
        "INSERT INTO processo_simulado (origem, cenario, id_procedimento)
         VALUES (?1, ?2, ?3)",
        params![origem, cenario, novo_processo],
    )?;
    tx.execute(
        "INSERT INTO processo_abertura (origem, cenario, id_procedimento, posicao, unidade)
         VALUES (?1, ?2, ?3, 0, ?4)",
        params![origem, cenario, novo_processo, pedido.unidade],
    )?;
    let inseridos = tx.execute(
        "INSERT INTO documento_simulado
         (origem, cenario, id_documento, id_procedimento, numero_processo, numero, tipo)
         SELECT origem, cenario, ?5, ?6, ?7, ?8, tipo FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_procedimento=?3 AND id_documento=?4",
        params![
            origem,
            cenario,
            processo.id,
            pedido.documento,
            id_documento,
            novo_processo,
            nup,
            numero_documento,
        ],
    )?;
    let revisoes = tx.execute(
        "INSERT INTO documento_revisao
         (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
         SELECT origem, cenario, ?4, 1, usuario, unidade, modificacao, html_corpo
         FROM documento_revisao WHERE origem=?1 AND cenario=?2 AND id_documento=?3
         ORDER BY versao DESC LIMIT 1",
        params![origem, cenario, pedido.documento, id_documento],
    )?;
    if inseridos != 1 || revisoes != 1 {
        return Err(ErroDuplicacao::OfertaAlterada);
    }
    tx.commit()?;
    Ok(novo_processo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes::iniciar;
    use crate::{documento_versoes as versoes, documentos_simulados as docs};
    use std::num::NonZeroU32;

    #[test]
    fn criar_duplicar_e_criar_preserva_numeros_documentais_unicos() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cena = "jornada-identidades";
        let nup = "00001.000001/2026-01";
        processos::guardar(
            &mut banco,
            &origem,
            cena,
            &processos::ProcessoSimulado {
                id: "10".into(),
                numero: nup.into(),
                unidade_origem: "U".into(),
                aberto_em: vec!["U".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        docs::registrar_tipo(
            &banco,
            &origem,
            cena,
            "10",
            &docs::Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let a = docs::criar(&banco, &origem, cena, "10", "291", "A").unwrap();
        let original = versoes::DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: a.id.to_string(),
            id_procedimento: "10".into(),
            numero_processo: nup.into(),
            numero: a.numero_sei.clone(),
            tipo: a.tipo.clone(),
            revisoes: vec![versoes::Revisao {
                versao: NonZeroU32::MIN,
                usuario: "U".into(),
                unidade: "U".into(),
                modificacao: "07/12/2026".into(),
                html_corpo: "<p>A</p>".into(),
            }],
        };
        versoes::guardar(&mut banco, cena, &original).unwrap();
        let oferecidos = oferta(&banco, &origem, cena, "10").unwrap();
        let novo = duplicar(
            &banco,
            &origem,
            cena,
            Pedido {
                origem: "10",
                unidade: "U",
                documento: &original.id_documento,
                oferecidos: &oferecidos,
            },
        )
        .unwrap();
        assert_ne!(novo, "10");
        let copias = oferta(&banco, &origem, cena, &novo).unwrap();
        let [copia] = copias.as_slice() else {
            panic!("esperava uma cópia");
        };
        let b = docs::criar(&banco, &origem, cena, "10", "291", "B").unwrap();
        let c = docs::criar(&banco, &origem, cena, "10", "291", "C").unwrap();

        for (numero, id) in [
            (a.numero_sei.as_str(), a.id.to_string()),
            (copia.numero.as_str(), copia.id.clone()),
            (b.numero_sei.as_str(), b.id.to_string()),
            (c.numero_sei.as_str(), c.id.to_string()),
        ] {
            let ids = versoes::ids_por_numero(&banco, &origem, cena, numero).unwrap();
            assert_eq!(ids.as_slice(), std::slice::from_ref(&id));
            assert_eq!(
                versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, numero).unwrap(),
                [id]
            );
        }
        assert_eq!(
            docs::documentos(&banco, &origem, cena, "10").unwrap(),
            vec![a, b, c]
        );
        assert_eq!(
            versoes::ler(&banco, &origem, cena, &original.id_documento).unwrap(),
            Some(original.clone())
        );
        let copiado = versoes::ler(&banco, &origem, cena, &copia.id)
            .unwrap()
            .unwrap();
        assert_eq!(copiado.id_procedimento, novo);
        assert_eq!(copiado.revisoes, original.revisoes);
    }

    #[test]
    fn duplicacao_entre_cadastros_pdf_preserva_identidades_publicas() {
        use crate::pdf_externo as pdf;

        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cena = "jornada-identidades-pdf";
        let nup = "00001.000001/2026-01";
        processos::guardar(
            &mut banco,
            &origem,
            cena,
            &processos::ProcessoSimulado {
                id: "10".into(),
                numero: nup.into(),
                unidade_origem: "U".into(),
                aberto_em: vec!["U".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        docs::registrar_tipo(
            &banco,
            &origem,
            cena,
            "10",
            &docs::Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let a = docs::criar(&banco, &origem, cena, "10", "291", "A").unwrap();
        let original = versoes::DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: a.id.to_string(),
            id_procedimento: "10".into(),
            numero_processo: nup.into(),
            numero: a.numero_sei.clone(),
            tipo: a.tipo.clone(),
            revisoes: vec![versoes::Revisao {
                versao: NonZeroU32::MIN,
                usuario: "U".into(),
                unidade: "U".into(),
                modificacao: "07/12/2026".into(),
                html_corpo: "<p>A</p>".into(),
            }],
        };
        versoes::guardar(&mut banco, cena, &original).unwrap();
        pdf::semear(
            &banco,
            &origem,
            cena,
            &docs::Processo {
                id: "10".into(),
                nup: nup.into(),
                unidade: "U".into(),
            },
            &pdf::TipoExterno {
                id: "292".into(),
                nome: "Anexo".into(),
                limite_bytes: 1024,
            },
        )
        .unwrap();
        let bytes_a = b"%PDF-1.4\nA";
        let bytes_b = b"%PDF-1.4\nB";
        let primeiro_upload =
            pdf::receber_conteudo(&banco, &origem, cena, "10", "a.pdf", bytes_a).unwrap();
        let primeiro =
            pdf::cadastrar(&banco, &origem, cena, "10", "292", primeiro_upload.id).unwrap();
        let oferecidos = oferta(&banco, &origem, cena, "10").unwrap();
        let novo = duplicar(
            &banco,
            &origem,
            cena,
            Pedido {
                origem: "10",
                unidade: "U",
                documento: &original.id_documento,
                oferecidos: &oferecidos,
            },
        )
        .unwrap();
        let copias = oferta(&banco, &origem, cena, &novo).unwrap();
        let [copia] = copias.as_slice() else {
            panic!("esperava uma cópia");
        };
        let segundo_upload =
            pdf::receber_conteudo(&banco, &origem, cena, "10", "b.pdf", bytes_b).unwrap();
        let segundo =
            pdf::cadastrar(&banco, &origem, cena, "10", "292", segundo_upload.id).unwrap();
        let identidades = [
            original.id_documento.clone(),
            primeiro.id_publico(),
            copia.id.clone(),
            segundo.id_publico(),
        ];
        assert_eq!(
            identidades
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            identidades.len()
        );
        assert_eq!(
            pdf::processo_do_documento_publico(&banco, &origem, cena, &copia.id).unwrap(),
            None
        );
        for (documento, bytes) in [(&primeiro, bytes_a), (&segundo, bytes_b)] {
            assert_eq!(
                versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, &documento.numero_sei)
                    .unwrap(),
                [documento.id_publico()]
            );
            assert_eq!(
                pdf::processo_do_documento_publico(&banco, &origem, cena, &documento.id_publico())
                    .unwrap()
                    .as_deref(),
                Some("10")
            );
            assert_eq!(
                pdf::conteudo_do_anexo(&banco, &origem, cena, &documento.id.to_string())
                    .unwrap()
                    .as_deref(),
                Some(bytes.as_slice())
            );
        }
        let ids =
            versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, &copia.numero).unwrap();
        assert_eq!(ids.as_slice(), std::slice::from_ref(&copia.id));
        let copiado = versoes::ler(&banco, &origem, cena, &copia.id)
            .unwrap()
            .unwrap();
        assert_eq!(copiado.id_procedimento, novo);
        assert_eq!(copiado.revisoes, original.revisoes);
        assert_eq!(
            versoes::ler(&banco, &origem, cena, &original.id_documento).unwrap(),
            Some(original)
        );
    }

    #[test]
    fn duplicacao_nao_reutiliza_numero_de_documento_excluido() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        banco.pragma_update(None, "foreign_keys", true).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let cena = "jornada-identidade-retirada";
        let nup = "00001.000001/2026-01";
        processos::guardar(
            &mut banco,
            &origem,
            cena,
            &processos::ProcessoSimulado {
                id: "10".into(),
                numero: nup.into(),
                unidade_origem: "U".into(),
                aberto_em: vec!["U".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
        docs::registrar_tipo(
            &banco,
            &origem,
            cena,
            "10",
            &docs::Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let a = docs::criar(&banco, &origem, cena, "10", "291", "A").unwrap();
        let original = versoes::DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: a.id.to_string(),
            id_procedimento: "10".into(),
            numero_processo: nup.into(),
            numero: a.numero_sei.clone(),
            tipo: a.tipo.clone(),
            revisoes: vec![versoes::Revisao {
                versao: NonZeroU32::MIN,
                usuario: "U".into(),
                unidade: "U".into(),
                modificacao: "07/12/2026".into(),
                html_corpo: "<p>A</p>".into(),
            }],
        };
        versoes::guardar(&mut banco, cena, &original).unwrap();
        let b = docs::criar(&banco, &origem, cena, "10", "291", "B").unwrap();
        let c = docs::criar(&banco, &origem, cena, "10", "291", "C").unwrap();

        // Falha depois da remoção da projeção pública: a reserva também reverte.
        banco
            .execute_batch(&format!(
                "CREATE TEMP TRIGGER falha_exclusao BEFORE DELETE ON sim_documento
                 WHEN OLD.id_documento={} BEGIN SELECT RAISE(ABORT, 'falha'); END;",
                c.id
            ))
            .unwrap();
        assert!(docs::exclusao::aplicar(&banco, &origem, cena, "10", &c.id.to_string()).is_err());
        let retirados: i64 = banco
            .query_row("SELECT COUNT(*) FROM documento_excluido", [], |r| r.get(0))
            .unwrap();
        assert_eq!(retirados, 0);
        assert_eq!(
            versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, &c.numero_sei).unwrap(),
            [c.id.to_string()]
        );
        banco.execute_batch("DROP TRIGGER falha_exclusao").unwrap();
        for d in [&b, &c] {
            assert!(
                docs::exclusao::aplicar(&banco, &origem, cena, "10", &d.id.to_string()).unwrap()
            );
        }

        let oferecidos = oferta(&banco, &origem, cena, "10").unwrap();
        let novo = duplicar(
            &banco,
            &origem,
            cena,
            Pedido {
                origem: "10",
                unidade: "U",
                documento: &original.id_documento,
                oferecidos: &oferecidos,
            },
        )
        .unwrap();
        let copias = oferta(&banco, &origem, cena, &novo).unwrap();
        assert_eq!(copias.len(), 1);
        assert_ne!(copias[0].numero, c.numero_sei);
        for d in [&b, &c] {
            assert!(
                versoes::ids_da_pesquisa_por_numero(&banco, &origem, cena, &d.numero_sei)
                    .unwrap()
                    .is_empty()
            );
        }

        let mut reimportado = original.clone();
        reimportado.id_documento = c.id.to_string();
        reimportado.numero = c.numero_sei.clone();
        assert!(versoes::guardar(&mut banco, cena, &reimportado).is_err());
        assert!(versoes::guardar(&mut banco, "vizinho", &reimportado).is_ok());
        assert_eq!(
            versoes::ler(&banco, &origem, cena, &original.id_documento).unwrap(),
            Some(original)
        );
    }
}
