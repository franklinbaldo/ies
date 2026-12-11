//! Ciência documental do anti-IES, vinculada ao documento e ao processo no SQLite.
//! O identificador de atividade é local e sintético; não representa o SEI.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Estado {
    Pendente,
    Registrada { id_atividade: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resultado {
    Registrada { id_atividade: String },
    JaRegistrada,
    DocumentoNaoEncontrado,
}

/// Diferencia documento desconhecido de ciência ainda não registrada.
///
/// # Errors
/// Propaga falhas de SQLite sem classificações textuais.
pub fn consultar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    documento: &str,
    processo: &str,
) -> rusqlite::Result<Option<Estado>> {
    let existe: bool = banco.query_row(
        "SELECT EXISTS (SELECT 1 FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4)",
        params![origem.url_base(), cenario, documento, processo],
        |row| row.get(0),
    )?;
    if !existe {
        return Ok(None);
    }
    let atividade: Option<String> = banco
        .query_row(
            "SELECT id_atividade FROM ciencia_documental
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4",
            params![origem.url_base(), cenario, documento, processo],
            |row| row.get(0),
        )
        .optional()?;
    Ok(Some(atividade.map_or(Estado::Pendente, |id_atividade| {
        Estado::Registrada { id_atividade }
    })))
}

pub use crate::documento_versoes::processo_do_documento;

/// A autoria só é conhecida quando o cenário recebeu uma identidade de sessão
/// explícita. Nunca é deduzida da revisão do documento.
/// Ausência de atividade e atividade sem usuário conhecido têm o mesmo valor
/// de apresentação (None), sem inventar o responsável.
///
/// # Errors
/// Preserva falhas do SQLite.
pub fn usuario_da_ciencia(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    documento: &str,
    processo: &str,
) -> rusqlite::Result<Option<String>> {
    banco
        .query_row(
            "SELECT usuario FROM ciencia_documental
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4",
            params![origem.url_base(), cenario, documento, processo],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()
        .map(Option::flatten)
}

/// Indica que a lista sintética ainda não publicou a ciência persistida.
///
/// A observação é do banco efêmero, não da interface externa do SEI.
///
/// # Errors
/// Propaga falhas de SQLite.
pub fn lista_invisivel(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    documento: &str,
) -> rusqlite::Result<bool> {
    banco.query_row(
        "SELECT EXISTS (
            SELECT 1 FROM ciencia_documental_lista_invisivel
            WHERE origem=?1 AND cenario=?2 AND id_documento=?3
        )",
        params![origem.url_base(), cenario, documento],
        |linha| linha.get(0),
    )
}

/// Um GET potencialmente mutador registra no máximo uma atividade por documento.
/// A atividade deriva do banco efêmero e jamais de uma URL assinada.
///
/// # Errors
/// Mantém o erro SQLite original.
pub fn registrar(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    documento: &str,
    processo: &str,
) -> rusqlite::Result<Resultado> {
    let sql = format!(
        "INSERT INTO ciencia_documental
         (origem, cenario, id_documento, id_procedimento, id_atividade, usuario)
         SELECT origem, cenario, id_documento, id_procedimento,
            {},
            (SELECT usuario FROM sessao_usuario WHERE origem=?1 AND cenario=?2)
         FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND id_procedimento=?4
         ON CONFLICT(origem, cenario, id_documento) DO NOTHING",
        crate::ciencia_atividade::PROXIMA_IDENTIDADE,
    );
    let inseridos = banco.execute(
        &sql,
        params![origem.url_base(), cenario, documento, processo],
    )?;
    if inseridos == 1 {
        let Some(Estado::Registrada { id_atividade }) =
            consultar(banco, origem, cenario, documento, processo)?
        else {
            unreachable!("inserção comprovada deveria ser consultável");
        };
        return Ok(Resultado::Registrada { id_atividade });
    }
    match consultar(banco, origem, cenario, documento, processo)? {
        None => Ok(Resultado::DocumentoNaoEncontrado),
        Some(Estado::Registrada { .. }) => Ok(Resultado::JaRegistrada),
        Some(Estado::Pendente) => unreachable!("documento existente teria sido registrado"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes::iniciar;
    use crate::documento_versoes::{DocumentoSimulado, Revisao, guardar};
    use crate::processos::{ProcessoSimulado, guardar as guardar_processo};
    use std::num::NonZeroU32;

    #[test]
    fn ciencia_documental_preserva_identidade_e_recusa_segunda_gravacao() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        guardar(
            &mut banco,
            "ciencia",
            &DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: "42".into(),
                id_procedimento: "7".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: "0011519".into(),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "TESTE".into(),
                    unidade: "TESTE".into(),
                    modificacao: "09/11/2026".into(),
                    html_corpo: "<p>Sintético</p>".into(),
                }],
            },
        )
        .unwrap();
        assert_eq!(
            consultar(&banco, &origem, "ciencia", "42", "7").unwrap(),
            Some(Estado::Pendente)
        );
        assert_eq!(
            registrar(&banco, &origem, "ciencia", "42", "8").unwrap(),
            Resultado::DocumentoNaoEncontrado
        );
        let realizado = registrar(&banco, &origem, "ciencia", "42", "7").unwrap();
        assert_eq!(
            realizado,
            Resultado::Registrada {
                id_atividade: "42457".into()
            }
        );
        assert_eq!(
            registrar(&banco, &origem, "ciencia", "42", "7").unwrap(),
            Resultado::JaRegistrada
        );
        assert_eq!(
            usuario_da_ciencia(&banco, &origem, "ciencia", "42", "7").unwrap(),
            None,
            "sem identidade explícita de sessão não há autoria inventada"
        );
        assert_eq!(
            consultar(&banco, &origem, "outro", "42", "7").unwrap(),
            None
        );
    }

    #[test]
    fn ciencia_processual_e_documental_compartilham_identidades() {
        for (cenario, processo_primeiro) in
            [("processo-primeiro", true), ("documento-primeiro", false)]
        {
            let mut banco = Connection::open_in_memory().unwrap();
            iniciar(&banco).unwrap();
            let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
            guardar_processo(
                &mut banco,
                &origem,
                cenario,
                &ProcessoSimulado {
                    id: "7".into(),
                    numero: "00001.000001/2026-01".into(),
                    unidade_origem: "TESTE".into(),
                    aberto_em: vec!["TESTE".into()],
                    anotacao_origem: None,
                    destinos: vec![],
                },
            )
            .unwrap();
            guardar(
                &mut banco,
                cenario,
                &DocumentoSimulado {
                    instalacao: origem.clone(),
                    id_documento: "42".into(),
                    id_procedimento: "7".into(),
                    numero_processo: "00001.000001/2026-01".into(),
                    numero: "0011519".into(),
                    tipo: "Despacho".into(),
                    revisoes: vec![Revisao {
                        versao: NonZeroU32::new(1).unwrap(),
                        usuario: "TESTE".into(),
                        unidade: "TESTE".into(),
                        modificacao: "09/11/2026".into(),
                        html_corpo: "<p>Sintético</p>".into(),
                    }],
                },
            )
            .unwrap();

            if processo_primeiro {
                crate::ciencia_processo::registrar(&banco, &origem, cenario, "7").unwrap();
                registrar(&banco, &origem, cenario, "42", "7").unwrap();
            } else {
                registrar(&banco, &origem, cenario, "42", "7").unwrap();
                crate::ciencia_processo::registrar(&banco, &origem, cenario, "7").unwrap();
            }

            let Some(Estado::Registrada {
                id_atividade: documental,
            }) = consultar(&banco, &origem, cenario, "42", "7").unwrap()
            else {
                panic!("ciência documental deve ser relível");
            };
            let Some(crate::ciencia_processo::Estado::Registrada {
                id_atividade: processual,
            }) = crate::ciencia_processo::consultar(&banco, &origem, cenario, "7").unwrap()
            else {
                panic!("ciência processual deve ser relível");
            };
            assert_ne!(documental, processual, "IDs de atividade colidiram");
        }
    }
}
