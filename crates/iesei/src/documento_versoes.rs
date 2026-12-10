//! Versões de documentos simulados no SQLite efêmero, independentes do IES operacional.
use crate::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::HashSet;
use std::num::NonZeroU32;

/// Conteúdo de uma versão, sem links assinados ou cookies persistidos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revisao {
    pub versao: NonZeroU32,
    pub usuario: String,
    pub unidade: String,
    pub modificacao: String,
    pub html_corpo: String,
}

/// Identidade compartilhada pelas versões no mesmo cenário.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentoSimulado {
    pub instalacao: Instalacao,
    pub id_documento: String,
    pub id_procedimento: String,
    pub numero_processo: String,
    pub numero: String,
    pub tipo: String,
    pub revisoes: Vec<Revisao>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub enum ErroDocumentoVersoes {
    Sqlite(#[from] rusqlite::Error),
    DadoInvalido,
}

fn validar(
    cenario: &str,
    documento: &DocumentoSimulado,
) -> Result<HashSet<i64>, ErroDocumentoVersoes> {
    let valido = |texto: &str| !texto.trim().is_empty();
    if !valido(cenario)
        || !valido(&documento.id_procedimento)
        || !documento
            .id_procedimento
            .bytes()
            .all(|b| b.is_ascii_digit())
        || !valido(&documento.numero_processo)
        || !valido(&documento.numero)
        || !documento.numero.bytes().all(|b| b.is_ascii_digit())
        || !valido(&documento.id_documento)
        || !documento.id_documento.bytes().all(|b| b.is_ascii_digit())
        || !valido(&documento.tipo)
        || documento.revisoes.is_empty()
    {
        return Err(ErroDocumentoVersoes::DadoInvalido);
    }
    let mut vistas = HashSet::new();
    for revisao in &documento.revisoes {
        if !vistas.insert(i64::from(revisao.versao.get()))
            || !valido(&revisao.usuario)
            || !valido(&revisao.unidade)
            || !valido(&revisao.modificacao)
            || !valido(&revisao.html_corpo)
            || revisao.html_corpo.contains("infra_hash")
        {
            return Err(ErroDocumentoVersoes::DadoInvalido);
        }
    }
    Ok(vistas)
}

/// Reconstrói as versões de forma atômica, preservando as linhas idênticas.
///
/// # Errors
/// Recusa identidade, revisão repetida ou dados incompletos e preserva
/// a causa SQLite original.
pub fn guardar(
    banco: &mut Connection,
    cenario: &str,
    documento: &DocumentoSimulado,
) -> Result<(), ErroDocumentoVersoes> {
    let tx = banco.transaction()?;
    guardar_no_banco(&tx, cenario, documento)?;
    tx.commit()?;
    Ok(())
}

pub(crate) fn guardar_no_banco(
    banco: &Connection,
    cenario: &str,
    documento: &DocumentoSimulado,
) -> Result<(), ErroDocumentoVersoes> {
    let vistas = validar(cenario, documento)?;
    let origem = documento.instalacao.url_base();
    banco.execute(
        "INSERT INTO documento_simulado
         (origem, cenario, id_documento, id_procedimento, numero_processo, numero, tipo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(origem, cenario, id_documento) DO UPDATE SET
         id_procedimento=excluded.id_procedimento,
         numero_processo=excluded.numero_processo,
         numero=excluded.numero, tipo=excluded.tipo",
        params![
            origem,
            cenario,
            documento.id_documento,
            documento.id_procedimento,
            documento.numero_processo,
            documento.numero,
            documento.tipo
        ],
    )?;
    // Preserve a identidade das revisões literalmente iguais: a futura
    // estrutura de seções pertence à revisão, não ao ato de importar.
    let existentes = {
        let mut consulta = banco.prepare(
            "SELECT versao FROM documento_revisao
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
        )?;
        let linhas = consulta.query_map(params![origem, cenario, documento.id_documento], |r| {
            r.get::<_, i64>(0)
        })?;
        linhas.collect::<rusqlite::Result<Vec<_>>>()?
    };
    for versao in existentes {
        if !vistas.contains(&versao) {
            banco.execute(
                "DELETE FROM documento_revisao
                 WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND versao=?4",
                params![origem, cenario, documento.id_documento, versao],
            )?;
        }
    }
    for r in &documento.revisoes {
        banco.execute(
            "DELETE FROM documento_revisao
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3 AND versao=?4
               AND (usuario<>?5 OR unidade<>?6 OR modificacao<>?7 OR html_corpo<>?8)",
            params![
                origem,
                cenario,
                documento.id_documento,
                i64::from(r.versao.get()),
                r.usuario,
                r.unidade,
                r.modificacao,
                r.html_corpo
            ],
        )?;
        banco.execute(
            "INSERT INTO documento_revisao
             (origem, cenario, id_documento, versao, usuario, unidade, modificacao, html_corpo)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(origem, cenario, id_documento, versao) DO NOTHING",
            params![
                origem,
                cenario,
                documento.id_documento,
                i64::from(r.versao.get()),
                r.usuario,
                r.unidade,
                r.modificacao,
                r.html_corpo
            ],
        )?;
    }
    Ok(())
}

/// Recupera as revisões da identidade no cenário indicado, sem inventar
/// a versão atual nem confundir documentos de outras instalações.
///
/// # Errors
/// Preserva erro SQLite e recusa revisão persistida que não caiba no tipo.
pub fn ler(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_documento: &str,
) -> Result<Option<DocumentoSimulado>, ErroDocumentoVersoes> {
    let origem = instalacao.url_base();
    let cabecalho: Option<(String, String, String, String)> = banco
        .query_row(
            "SELECT id_procedimento, numero_processo, numero, tipo FROM documento_simulado
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
            params![origem, cenario, id_documento],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((id_procedimento, numero_processo, numero, tipo)) = cabecalho else {
        return Ok(None);
    };
    let mut stmt = banco.prepare(
        "SELECT versao, usuario, unidade, modificacao, html_corpo
         FROM documento_revisao WHERE origem=?1 AND cenario=?2 AND id_documento=?3
         ORDER BY versao",
    )?;
    let linhas = stmt.query_map(params![origem, cenario, id_documento], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
        ))
    })?;
    let mut revisoes = Vec::new();
    for linha in linhas {
        let (versao, usuario, unidade, modificacao, html_corpo) = linha?;
        let numero_versao =
            u32::try_from(versao).map_err(|_| ErroDocumentoVersoes::DadoInvalido)?;
        let versao = NonZeroU32::new(numero_versao).ok_or(ErroDocumentoVersoes::DadoInvalido)?;
        revisoes.push(Revisao {
            versao,
            usuario,
            unidade,
            modificacao,
            html_corpo,
        });
    }
    if revisoes.is_empty() {
        return Err(ErroDocumentoVersoes::DadoInvalido);
    }
    Ok(Some(DocumentoSimulado {
        instalacao: instalacao.clone(),
        id_documento: id_documento.to_owned(),
        id_procedimento,
        numero_processo,
        numero,
        tipo,
        revisoes,
    }))
}

/// Consulta o processo proprietário a partir da identidade do documento.
///
/// # Errors
/// Propaga falhas de SQLite.
pub fn processo_do_documento(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    documento: &str,
) -> rusqlite::Result<Option<String>> {
    banco
        .query_row(
            "SELECT id_procedimento FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
            params![origem.url_base(), cenario, documento],
            |row| row.get(0),
        )
        .optional()
}

/// Pesquisa pelo numero SEI no mesmo estado das revisoes, sem inferir
/// versoes ou escolher silenciosamente entre documentos ambiguos.
///
/// # Errors
/// Preserva a falha de SQLite.
pub fn ids_por_numero(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> Result<Vec<String>, ErroDocumentoVersoes> {
    let mut consulta = banco.prepare(
        "SELECT id_documento FROM documento_simulado
         WHERE origem=?1 AND cenario=?2 AND numero=?3
         ORDER BY id_documento",
    )?;
    let linhas = consulta.query_map(params![instalacao.url_base(), cenario, numero], |linha| {
        linha.get::<_, String>(0)
    })?;
    let mut encontrados = Vec::new();
    for linha in linhas {
        encontrados.push(linha?);
    }
    Ok(encontrados)
}

/// A pesquisa rapida pode localizar o mesmo numero SEI sem os zeros iniciais.
/// Isso e somente resolucao da busca: o numero publicado na arvore permanece
/// opaco e precisa ser conferido literalmente pela CLI. Na `UnB`: `11505` -> `0011505`.
/// Nao escolhe arbitrariamente entre duas identidades equivalentes.
///
/// # Errors
/// Preserva a falha original do SQLite.
pub fn ids_da_pesquisa_por_numero(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    numero: &str,
) -> Result<Vec<String>, ErroDocumentoVersoes> {
    let buscar = |numero: &str, exato: bool| -> rusqlite::Result<Vec<String>> {
        let mut consulta = banco.prepare(
            "SELECT id_documento FROM documento_simulado
             WHERE origem=?1 AND cenario=?2
               AND (CASE WHEN ?4 THEN numero ELSE ltrim(numero, '0') END)=?3
             UNION ALL
             SELECT printf('8%012d', id) FROM externo_documento
             WHERE origem=?1 AND cenario=?2
               AND (CASE WHEN ?4 THEN numero_sei ELSE ltrim(numero_sei, '0') END)=?3
             ORDER BY 1",
        )?;
        let linhas = consulta.query_map(
            params![instalacao.url_base(), cenario, numero, exato],
            |linha| linha.get(0),
        )?;
        linhas.collect()
    };
    let exatos = buscar(numero, true)?;
    if !exatos.is_empty() || !numero.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(exatos);
    }
    Ok(buscar(numero.trim_start_matches('0'), false)?)
}

/// Lista documentos com revisão existente no processo e cenário.
/// A identidade de um documento recém-criado não inventa versão nem corpo.
///
/// # Errors
/// Propaga a falha original do SQLite.
pub fn ids_do_processo(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    id_procedimento: &str,
) -> rusqlite::Result<Vec<String>> {
    let mut stmt = banco.prepare(
        "SELECT d.id_documento FROM documento_simulado d
         WHERE d.origem=?1 AND d.cenario=?2 AND d.id_procedimento=?3
         AND EXISTS(
             SELECT 1 FROM documento_revisao r
             WHERE r.origem=d.origem AND r.cenario=d.cenario
               AND r.id_documento=d.id_documento
         )
         ORDER BY d.id_documento",
    )?;
    let linhas = stmt.query_map(
        params![instalacao.url_base(), cenario, id_procedimento],
        |linha| linha.get::<_, String>(0),
    )?;
    linhas.collect()
}

#[cfg(test)]
mod testes_criacao {
    use super::*;
    use crate::banco_cassettes::iniciar;
    use crate::documentos_simulados::{self, Processo, Tipo};

    #[test]
    fn reimportacao_preserva_revisao_identica_sem_manter_revisoes_obsoletas() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let revisao = |numero, corpo: &str| Revisao {
            versao: NonZeroU32::new(numero).unwrap(),
            usuario: "TESTE".into(),
            unidade: "TESTE".into(),
            modificacao: "26/11/2026".into(),
            html_corpo: corpo.into(),
        };
        let mut documento = DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: "21".into(),
            id_procedimento: "10".into(),
            numero_processo: "00001.000001/2026-01".into(),
            numero: "0000101".into(),
            tipo: "Despacho".into(),
            revisoes: vec![
                revisao(1, "Antes"),
                revisao(2, "Igual"),
                revisao(3, "Retirar"),
            ],
        };
        let antigo = documento.clone();
        guardar(&mut banco, "ensaio", &documento).unwrap();
        guardar(&mut banco, "outro", &documento).unwrap();
        // Oráculo sintético de identidade: falha se a linha for removida,
        // mesmo quando a implementação tenta reinseri-la com os mesmos bytes.
        banco
            .execute_batch(
                "CREATE TRIGGER preservar_identica BEFORE DELETE ON documento_revisao
                 WHEN OLD.cenario='ensaio' AND OLD.versao=2
                 BEGIN SELECT RAISE(ABORT, 'revisao identica removida'); END;",
            )
            .unwrap();
        documento.revisoes = vec![
            revisao(1, "Depois"),
            revisao(2, "Igual"),
            revisao(4, "Nova"),
        ];
        guardar(&mut banco, "ensaio", &documento).unwrap();
        guardar(&mut banco, "ensaio", &documento).unwrap();
        assert_eq!(
            ler(&banco, &origem, "ensaio", "21").unwrap(),
            Some(documento.clone())
        );
        assert_eq!(ler(&banco, &origem, "outro", "21").unwrap(), Some(antigo));
        banco
            .execute_batch(
                "CREATE TRIGGER falha_publicacao BEFORE INSERT ON documento_revisao
                 WHEN NEW.versao=5
                 BEGIN SELECT RAISE(ABORT, 'falha sintetica'); END;",
            )
            .unwrap();
        let mut mutante = documento.clone();
        mutante.revisoes = vec![revisao(2, "Igual"), revisao(5, "Falha")];
        assert!(matches!(
            guardar(&mut banco, "ensaio", &mutante),
            Err(ErroDocumentoVersoes::Sqlite(_))
        ));
        assert_eq!(
            ler(&banco, &origem, "ensaio", "21").unwrap(),
            Some(documento)
        );
    }

    #[test]
    fn criado_nao_inventa_revisao_mas_passa_a_ser_versionado_apos_edicao() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://simulado.invalid/sei").unwrap();
        let cena = "criar-depois-editar";
        documentos_simulados::registrar_processo(
            &banco,
            &origem,
            cena,
            &Processo {
                id: "10".into(),
                nup: "00001.000001/2026-01".into(),
                unidade: "TESTE".into(),
            },
        )
        .unwrap();
        documentos_simulados::registrar_tipo(
            &banco,
            &origem,
            cena,
            "10",
            &Tipo {
                id: "291".into(),
                nome: "Despacho".into(),
            },
        )
        .unwrap();
        let criado = documentos_simulados::criar(&banco, &origem, cena, "10", "291", "").unwrap();
        let ids_versionados = ids_do_processo(&banco, &origem, cena, "10").unwrap();
        assert_eq!(ids_versionados, Vec::<String>::new());
        guardar(
            &mut banco,
            cena,
            &DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: criado.id.to_string(),
                id_procedimento: "10".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: criado.numero_sei,
                tipo: criado.tipo,
                revisoes: vec![Revisao {
                    versao: NonZeroU32::new(1).unwrap(),
                    usuario: "TESTE".into(),
                    unidade: "TESTE".into(),
                    modificacao: "09/11/2026".into(),
                    html_corpo: "<p>Conteúdo sintético</p>".into(),
                }],
            },
        )
        .unwrap();
        assert_eq!(
            ids_do_processo(&banco, &origem, cena, "10").unwrap(),
            vec![criado.id.to_string()]
        );
    }
}
