//! Geração atômica de documentos internos em processos da mesma unidade.
use super::{
    Documento, ErroDocumentosSimulados, conferir_abertura, criar_no_banco, ler_processo, tipos,
};
use crate::{cancelamento_documento, documento_versoes, instalacao::Instalacao};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use std::collections::BTreeSet;
use std::num::NonZeroU32;

fn versoes(erro: documento_versoes::ErroDocumentoVersoes) -> ErroDocumentosSimulados {
    match erro {
        documento_versoes::ErroDocumentoVersoes::Sqlite(e) => ErroDocumentosSimulados::Sqlite(e),
        documento_versoes::ErroDocumentoVersoes::DadoInvalido => {
            ErroDocumentosSimulados::EntradaInvalida
        }
    }
}

/// Origem de conteúdo usada na geração em lote.
pub enum TextoInicialMultiplo<'a> {
    Modelo(&'a str),
    TextoPadrao { id: &'a str, nome: &'a str },
}

/// Cria um documento por processo e copia somente a revisão atual do modelo.
///
/// # Errors
/// Recusa modelo ambíguo ou indisponível, processo fora da unidade e série
/// divergente. Em erro, a transação reverte todos os documentos do lote.
pub fn criar_multiplo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    processos: &[&str],
    serie: &str,
    numero_modelo: &str,
) -> Result<Vec<Documento>, ErroDocumentosSimulados> {
    criar_multiplo_opcoes(
        banco,
        origem,
        cenario,
        unidade,
        processos,
        serie,
        TextoInicialMultiplo::Modelo(numero_modelo),
        0,
        None,
    )
}

/// Cria documentos em lote com modelo ou texto padrão e nível de acesso (público ou restrito).
///
/// # Errors
/// Recusa texto/modelo ausente, combinação inválida de nível/hipótese, processo fora da unidade
/// e série divergente. Em erro, a transação reverte todo o lote.
#[expect(
    clippy::too_many_arguments,
    reason = "parâmetros explícitos do lote simulado em uma única transação"
)]
pub fn criar_multiplo_opcoes(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    unidade: &str,
    processos: &[&str],
    serie: &str,
    texto_inicial: TextoInicialMultiplo<'_>,
    nivel: u8,
    hipotese: Option<(&str, &str)>,
) -> Result<Vec<Documento>, ErroDocumentosSimulados> {
    let ids: BTreeSet<_> = processos.iter().copied().collect();
    let invalido = ErroDocumentosSimulados::EntradaInvalida;
    if processos.len() < 2 || ids.len() != processos.len() {
        return Err(invalido);
    }
    match (nivel, hipotese) {
        (0, None) => {}
        (1, Some((h_id, h_nome))) if !h_id.is_empty() && !h_nome.is_empty() => {}
        _ => return Err(invalido),
    }
    let tx = Transaction::new_unchecked(banco, TransactionBehavior::Immediate)?;
    let (usuario, modificacao, html_corpo) = match texto_inicial {
        TextoInicialMultiplo::Modelo(numero_modelo) => {
            let modelos =
                documento_versoes::ids_por_numero(&tx, origem, cenario, numero_modelo)
                    .map_err(versoes)?;
            let [id_modelo] = modelos.as_slice() else {
                return Err(ErroDocumentosSimulados::EntradaInvalida);
            };
            let modelo = documento_versoes::ler(&tx, origem, cenario, id_modelo)
                .map_err(versoes)?
                .ok_or(ErroDocumentosSimulados::EntradaInvalida)?;
            let situacao = cancelamento_documento::consultar(
                &tx,
                origem,
                cenario,
                id_modelo,
                &modelo.id_procedimento,
            )?;
            if !matches!(situacao, Some(cancelamento_documento::Situacao::Disponivel)) {
                return Err(ErroDocumentosSimulados::EntradaInvalida);
            }
            let revisao = modelo
                .revisoes
                .iter()
                .max_by_key(|r| r.versao)
                .ok_or(ErroDocumentosSimulados::EntradaInvalida)?;
            (
                revisao.usuario.clone(),
                revisao.modificacao.clone(),
                revisao.html_corpo.clone(),
            )
        }
        TextoInicialMultiplo::TextoPadrao { id, nome } => {
            let html: Option<String> = tx
                .query_row(
                    "SELECT conteudo_html FROM sim_texto_padrao
                     WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_texto=?4 AND nome=?5",
                    rusqlite::params![origem.url_base(), cenario, unidade, id, nome],
                    |r| r.get(0),
                )
                .map(Some)
                .or_else(|e| match e {
                    rusqlite::Error::QueryReturnedNoRows => Ok(None),
                    outro => Err(outro),
                })?;
            let html = html.ok_or(ErroDocumentosSimulados::EntradaInvalida)?;
            (
                unidade.to_owned(),
                "12/12/2026".to_owned(),
                html,
            )
        }
    };
    let mut todos = Vec::new();
    let mut tipo_do_lote = None;
    for id in processos {
        let processo = ler_processo(&tx, origem, cenario, id)?
            .ok_or(ErroDocumentosSimulados::ProcessoIndisponivel)?;
        if processo.unidade != unidade {
            return Err(ErroDocumentosSimulados::ProcessoNaoAbertoNaUnidade);
        }
        conferir_abertura(&tx, origem, cenario, id)?;
        let tipo = tipos(&tx, origem, cenario, id)?
            .into_iter()
            .find(|t| t.id == serie)
            .ok_or(ErroDocumentosSimulados::TipoIndisponivel)?;
        if tipo_do_lote.as_ref().is_some_and(|n| n != &tipo.nome) {
            return Err(ErroDocumentosSimulados::TipoIndisponivel);
        }
        tipo_do_lote = Some(tipo.nome);
        let documento = criar_no_banco(&tx, origem, cenario, id, serie, "")?;
        crate::documento_nivel::gravar(
            &tx,
            origem,
            cenario,
            'I',
            documento.id,
            nivel,
            hipotese,
        )?;
        documento_versoes::guardar_no_banco(
            &tx,
            cenario,
            &documento_versoes::DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: documento.id.to_string(),
                id_procedimento: (*id).to_owned(),
                numero_processo: processo.nup,
                numero: documento.numero_sei.clone(),
                tipo: documento.tipo.clone(),
                revisoes: vec![documento_versoes::Revisao {
                    versao: NonZeroU32::MIN,
                    usuario: usuario.clone(),
                    unidade: unidade.to_owned(),
                    modificacao: modificacao.clone(),
                    html_corpo: html_corpo.clone(),
                }],
            },
        )
        .map_err(versoes)?;
        todos.push(documento);
    }
    tx.commit()?;
    Ok(todos)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::banco_cassettes::iniciar;
    use crate::documentos_simulados::{self as modelo, Processo, Tipo};

    #[test]
    fn lote_reverte_primeiro_documento_se_segundo_falhar() {
        let mut banco = Connection::open_in_memory().unwrap();
        iniciar(&banco).unwrap();
        let origem = Instalacao::interpretar("https://sei.test/sei").unwrap();
        for (id, nup) in [("7", "00001.000001/2026-01"), ("8", "00001.000002/2026-02")] {
            modelo::registrar_processo(
                &banco,
                &origem,
                "cena",
                &Processo {
                    id: id.into(),
                    nup: nup.into(),
                    unidade: "U".into(),
                },
            )
            .unwrap();
            modelo::registrar_tipo(
                &banco,
                &origem,
                "cena",
                id,
                &Tipo {
                    id: "291".into(),
                    nome: "Despacho".into(),
                },
            )
            .unwrap();
        }
        documento_versoes::guardar(
            &mut banco,
            "cena",
            &documento_versoes::DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: "42".into(),
                id_procedimento: "7".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: "0011519".into(),
                tipo: "Despacho".into(),
                revisoes: vec![
                    documento_versoes::Revisao {
                        versao: NonZeroU32::MIN,
                        usuario: "U".into(),
                        unidade: "U".into(),
                        modificacao: "09/11/2026".into(),
                        html_corpo: "<p>Modelo anterior</p>".into(),
                    },
                    documento_versoes::Revisao {
                        versao: NonZeroU32::new(2).unwrap(),
                        usuario: "U".into(),
                        unidade: "U".into(),
                        modificacao: "10/11/2026".into(),
                        html_corpo: "<p>Modelo atual</p>".into(),
                    },
                ],
            },
        )
        .unwrap();
        banco
            .execute_batch(
                "CREATE TRIGGER falha_segundo BEFORE INSERT ON sim_documento
             WHEN NEW.id_procedimento='8' BEGIN SELECT RAISE(ABORT, 'falha sintética'); END;",
            )
            .unwrap();
        assert!(matches!(
            criar_multiplo(&banco, &origem, "cena", "U", &["7", "8"], "291", "0011519"),
            Err(ErroDocumentosSimulados::Sqlite(erro)) if erro.to_string().contains("falha sintética")
        ));
        for id in ["7", "8"] {
            assert!(
                modelo::documentos(&banco, &origem, "cena", id)
                    .unwrap()
                    .is_empty()
            );
        }
        assert_eq!(
            documento_versoes::ids_do_processo(&banco, &origem, "cena", "7").unwrap(),
            ["42"]
        );
        assert!(
            documento_versoes::ids_do_processo(&banco, &origem, "cena", "8")
                .unwrap()
                .is_empty()
        );

        // Removida a falha, o mesmo lote deve criar duas identidades
        // independentes sem alterar a revisão do modelo.
        banco.execute_batch("DROP TRIGGER falha_segundo;").unwrap();
        let original = documento_versoes::ler(&banco, &origem, "cena", "42")
            .unwrap()
            .unwrap();
        let criados =
            criar_multiplo(&banco, &origem, "cena", "U", &["7", "8"], "291", "0011519").unwrap();
        assert_eq!(criados.len(), 2);
        assert_ne!(criados[0].id, criados[1].id);
        assert_ne!(criados[0].numero_sei, criados[1].numero_sei);
        for (criado, processo) in criados.iter().zip(["7", "8"]) {
            assert_eq!(
                modelo::documentos(&banco, &origem, "cena", processo).unwrap(),
                vec![criado.clone()]
            );
            let copia = documento_versoes::ler(&banco, &origem, "cena", &criado.id.to_string())
                .unwrap()
                .unwrap();
            assert_eq!(copia.id_procedimento, processo);
            assert_eq!(copia.numero, criado.numero_sei);
            assert_eq!(copia.revisoes.len(), 1);
            assert_eq!(copia.revisoes[0].versao, NonZeroU32::MIN);
            assert_eq!(copia.revisoes[0].html_corpo, "<p>Modelo atual</p>");
        }
        assert_eq!(
            documento_versoes::ler(&banco, &origem, "cena", "42")
                .unwrap()
                .unwrap(),
            original
        );
    }
}
