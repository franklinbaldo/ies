//! Replay de um PDF composto já obtido no SEI de treinamento.
use super::{iframe, url};
use crate::{Estado, Resposta, parametro_unico};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, OptionalExtension, params};

/// Registra um PDF integral para a árvore de um cenário reconstruído.
///
/// # Errors
/// Recusa conteúdo sem assinatura de PDF e propaga falhas da árvore ou do SQLite.
pub fn registrar_pdf_integral_observado(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
    pdf: &[u8],
) -> Result<(), Estado> {
    if !pdf.starts_with(b"%PDF-") {
        return Err(Estado::RequisicaoInvalida);
    }
    let (nos, _) = crate::processo_envio::nos_e_proximo_indice(banco, origem, cenario, id)?;
    banco
        .execute(
            "INSERT INTO sim_pdf_integral_observado (origem, cenario, id_procedimento, nos, pdf)
         VALUES (?1, ?2, ?3, ?4, ?5)",
            params![origem.url_base(), cenario, id, nos, pdf],
        )
        .map_err(|_| Estado::DadosInsuficientes)?;
    Ok(())
}

fn pdf_da_arvore(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<Option<Vec<u8>>, Estado> {
    let registro: Option<(String, Vec<u8>)> = banco
        .query_row(
            "SELECT nos, pdf FROM sim_pdf_integral_observado
             WHERE origem = ?1 AND cenario = ?2 AND id_procedimento = ?3",
            params![origem.url_base(), cenario, id],
            |linha| Ok((linha.get(0)?, linha.get(1)?)),
        )
        .optional()
        .map_err(|_| Estado::DadosInsuficientes)?;
    let Some((esperados, pdf)) = registro else {
        return Ok(None);
    };
    let (atuais, _) = crate::processo_envio::nos_e_proximo_indice(banco, origem, cenario, id)?;
    let externos = iesei::pdf_externo::documentos(banco, origem, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?;
    if atuais != esperados || !externos.is_empty() {
        return Err(Estado::DadosInsuficientes);
    }
    Ok(Some(pdf))
}

pub(crate) fn pdf_integral_oferecido(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> bool {
    matches!(pdf_da_arvore(banco, origem, cenario, id), Ok(Some(_)))
}

fn formulario(id: &str) -> Resposta {
    let action = crate::escapar(&url("procedimento_gerar_pdf", id));
    Resposta::html(format!(
        r#"<html><body><form id="frmProcedimentoPdf" method="post" action="{action}">
<input type="hidden" name="hdnInfraTipoPagina" value="2">
<input type="radio" name="rdoTipo" value="T" checked>
<input type="hidden" name="hdnDocumentosExceto" value="">
<input type="hidden" name="hdnDocumentosApenas" value="">
<input type="hidden" name="hdnFlagGerar" value="0">
</form></body></html>"#
    ))
}

fn post_integral(corpo: &str) -> bool {
    let Some(pares): Option<Vec<_>> = corpo.split('&').map(|p| p.split_once('=')).collect() else {
        return false;
    };
    pares.len() == 5
        && [
            ("hdnInfraTipoPagina", "2"),
            ("rdoTipo", "T"),
            ("hdnDocumentosExceto", ""),
            ("hdnDocumentosApenas", ""),
            ("hdnFlagGerar", "1"),
        ]
        .into_iter()
        .all(|(nome, valor)| crate::processo_envio::campo_unico(&pares, nome) == Some(valor))
}

pub(super) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Option<Resposta> {
    let acao = parametro_unico(alvo, "acao");
    if acao != Some("procedimento_gerar_pdf")
        && !(acao == Some("exibir_arquivo") && parametro_unico(alvo, "formato") == Some("pdf"))
    {
        return None;
    }
    let pdf = match pdf_da_arvore(banco, origem, cenario, id) {
        Ok(pdf) => pdf?,
        Err(estado) => return Some(Resposta::nova(estado)),
    };
    Some(match (acao, metodo) {
        (Some("procedimento_gerar_pdf"), "GET") => formulario(id),
        (Some("procedimento_gerar_pdf"), "POST") if post_integral(corpo) => {
            iframe(&format!("{}&formato=pdf", url("exibir_arquivo", id)))
        }
        (Some("exibir_arquivo"), "GET") if parametro_unico(alvo, "documentos").is_none() => {
            Resposta {
                estado: Estado::Ok,
                tipo_conteudo: "application/pdf",
                corpo: String::new(),
                localizacao: None,
                corpo_binario: Some(pdf),
            }
        }
        _ => Resposta::nova(Estado::RequisicaoInvalida),
    })
}
