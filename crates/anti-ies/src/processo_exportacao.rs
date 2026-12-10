//! Hipótese de exportação sobre PDFs externos cadastrados no SQLite (#889).
//! PDF de um anexo selecionado preserva bytes; ZIP admite seleção de anexos,
//! inclusive em árvore mista, sem oferecer exportação integral incompleta.
//! Não simula composição PDF, documentos internos nem geração assíncrona.
use crate::{Estado, Resposta, parametro_unico};
use iesei::instalacao::Instalacao;
use iesei::pdf_externo;
use rusqlite::Connection;
use std::fmt::Write as _;
use std::io::{Cursor, Write as _};

mod integral_observado;
pub(crate) use integral_observado::pdf_integral_oferecido;
pub use integral_observado::registrar_pdf_integral_observado;

fn url(acao: &str, id: &str) -> String {
    format!(
        "controlador.php?acao={acao}&id_procedimento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )
}

pub(crate) fn links_da_barra(id: &str, pdf_oferecido: bool) -> String {
    let zip = crate::escapar(&url("procedimento_gerar_zip", id));
    let mut links = format!(r#"<a href="{zip}">Gerar ZIP do processo</a>"#);
    if pdf_oferecido {
        links.push_str(&link_pdf(id));
    }
    links
}

pub(crate) fn link_pdf(id: &str) -> String {
    let pdf = crate::escapar(&url("procedimento_gerar_pdf", id));
    format!(r#"<a href="{pdf}">Gerar PDF do processo</a>"#)
}

fn documentos(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Result<(Vec<pdf_externo::Documento>, bool), Estado> {
    if pdf_externo::processo(banco, origem, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?
        .is_none()
    {
        return Err(Estado::NaoEncontrado);
    }
    // Não publicar arquivo parcial como integral: nós internos, anexados e
    // pastas pendentes não pertencem à hipótese desta fatia.
    let (_, proximo) = crate::processo_envio::nos_e_proximo_indice(banco, origem, cenario, id)?;
    let docs = pdf_externo::documentos(banco, origem, cenario, id)
        .map_err(|_| Estado::DadosInsuficientes)?;
    if docs.is_empty() {
        return Err(if proximo == 1 {
            Estado::DadosInsuficientes
        } else {
            Estado::NaoImplementado
        });
    }
    Ok((docs, proximo == 1))
}

fn zip_do_processo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    docs: &[pdf_externo::Documento],
) -> Result<Vec<u8>, Estado> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opcoes =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for doc in docs {
        let bytes = pdf_externo::conteudo_do_anexo(banco, origem, cenario, &doc.id.to_string())
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::DadosInsuficientes)?;
        zip.start_file(format!("{}.pdf", doc.numero_sei), opcoes)
            .map_err(|_| Estado::DadosInsuficientes)?;
        zip.write_all(&bytes)
            .map_err(|_| Estado::DadosInsuficientes)?;
    }
    Ok(zip
        .finish()
        .map_err(|_| Estado::DadosInsuficientes)?
        .into_inner())
}

fn gerar(
    corpo: &str,
    formato: &str,
    id: &str,
    docs: &[pdf_externo::Documento],
    integral: bool,
) -> Resposta {
    let Some(pares): Option<Vec<_>> = corpo.split('&').map(|p| p.split_once('=')).collect() else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let campo = |nome| crate::processo_envio::campo_unico(&pares, nome);
    if campo("hdnFlagGerar") != Some("1") {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let mut download = format!("{}&formato={formato}", url("exibir_arquivo", id));
    match campo("rdoTipo") {
        Some("T")
            if pares.len() == 2
                || (pares.len() == 3 && campo("hdnDocumentosApenas") == Some("")) =>
        {
            if !integral {
                return Resposta::nova(Estado::NaoImplementado);
            }
        }
        Some("A") if pares.len() == 3 => {
            let Some(valor) = campo("hdnDocumentosApenas")
                .and_then(crate::processo_envio::decodificar_formulario)
            else {
                return Resposta::nova(Estado::RequisicaoInvalida);
            };
            let mut ids = Vec::new();
            for item in valor.split('¥') {
                let Some((id, titulo)) = item.split_once('±') else {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                };
                if ids.contains(&id)
                    || !docs.iter().any(|doc| {
                        doc.id_publico() == id
                            && titulo == format!("{} - {} ", doc.numero_sei, doc.tipo)
                    })
                {
                    return Resposta::nova(Estado::RequisicaoInvalida);
                }
                ids.push(id);
            }
            if formato == "pdf" && ids.len() != 1 {
                return Resposta::nova(Estado::NaoImplementado);
            }
            let _ = write!(download, "&documentos={}", ids.join(","));
        }
        _ => return Resposta::nova(Estado::RequisicaoInvalida),
    }
    iframe(&download)
}

fn iframe(download: &str) -> Resposta {
    Resposta::html(format!(
        r#"<html><body><iframe id="ifrDownload"></iframe><script>
document.getElementById('ifrDownload').src = '{download}';
</script></body></html>"#
    ))
}

fn selecionar_documentos(
    alvo: &str,
    docs: Vec<pdf_externo::Documento>,
    integral: bool,
) -> Result<Vec<pdf_externo::Documento>, Estado> {
    let query = alvo.split_once('?').map_or("", |(_, query)| query);
    let mut campos = query
        .split('&')
        .filter(|parte| parte.split('=').next() == Some("documentos"));
    let Some(campo) = campos.next() else {
        return if integral {
            Ok(docs)
        } else {
            Err(Estado::NaoImplementado)
        };
    };
    if campos.next().is_some() {
        return Err(Estado::RequisicaoInvalida);
    }
    let (_, ids) = campo.split_once('=').ok_or(Estado::RequisicaoInvalida)?;
    let mut selecionados = Vec::new();
    for id in ids.split(',') {
        let doc = docs
            .iter()
            .find(|doc| doc.id_publico() == id)
            .ok_or(Estado::RequisicaoInvalida)?;
        if selecionados
            .iter()
            .any(|d: &pdf_externo::Documento| d.id == doc.id)
        {
            return Err(Estado::RequisicaoInvalida);
        }
        selecionados.push(doc.clone());
    }
    Ok(selecionados)
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let Some(id) = parametro_unico(alvo, "id_procedimento")
        .filter(|id| id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if let Some(resposta) =
        integral_observado::responder(metodo, alvo, corpo, banco, origem, cenario, id)
    {
        return resposta;
    }
    let (docs, integral) = match documentos(banco, origem, cenario, id) {
        Ok(docs) => docs,
        Err(estado) => return Resposta::nova(estado),
    };
    let acao = parametro_unico(alvo, "acao");
    let formato = match acao {
        Some("procedimento_gerar_pdf") => "pdf",
        Some("procedimento_gerar_zip") => "zip",
        Some("exibir_arquivo") => match parametro_unico(alvo, "formato") {
            Some("pdf") => "pdf",
            Some("zip") => "zip",
            _ => return Resposta::nova(Estado::RequisicaoInvalida),
        },
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    };
    if formato == "pdf" && !integral {
        return Resposta::nova(Estado::NaoImplementado);
    }
    let integral = integral && (formato != "pdf" || docs.len() == 1);
    match (acao, metodo) {
        (Some(gerar @ ("procedimento_gerar_zip" | "procedimento_gerar_pdf")), "GET") => {
            let action = crate::escapar(&url(gerar, id));
            let form = if formato == "pdf" {
                "frmProcedimentoPdf"
            } else {
                "frmProcedimentoZip"
            };
            let total = if integral {
                r#"<input type="radio" name="rdoTipo" value="T" checked>"#
            } else {
                ""
            };
            let selecao = r#"<input type="radio" name="rdoTipo" value="A">
<input type="hidden" name="hdnDocumentosApenas" value="">
<select name="selDocumentosApenas" multiple></select>"#;
            Resposta::html(format!(
                r#"<html><body><form id="{form}" method="post" action="{action}">
{total}
<input type="hidden" name="hdnFlagGerar" value="0">
{selecao}
</form></body></html>"#
            ))
        }
        (Some("procedimento_gerar_zip" | "procedimento_gerar_pdf"), "POST") => {
            gerar(corpo, formato, id, &docs, integral)
        }
        (Some("exibir_arquivo"), "GET") if formato == "pdf" => {
            let docs = match selecionar_documentos(alvo, docs, integral) {
                Ok(docs) => docs,
                Err(estado) => return Resposta::nova(estado),
            };
            let [doc] = docs.as_slice() else {
                return Resposta::nova(Estado::NaoImplementado);
            };
            match pdf_externo::conteudo_do_anexo(banco, origem, cenario, &doc.id.to_string()) {
                Ok(Some(bytes)) => Resposta {
                    estado: Estado::Ok,
                    tipo_conteudo: "application/pdf",
                    corpo: String::new(),
                    localizacao: None,
                    corpo_binario: Some(bytes),
                },
                _ => Resposta::nova(Estado::DadosInsuficientes),
            }
        }
        (Some("exibir_arquivo"), "GET") => {
            let docs = match selecionar_documentos(alvo, docs, integral) {
                Ok(docs) => docs,
                Err(estado) => return Resposta::nova(estado),
            };
            match zip_do_processo(banco, origem, cenario, &docs) {
                Ok(bytes) => Resposta {
                    estado: Estado::Ok,
                    tipo_conteudo: "application/zip",
                    corpo: String::new(),
                    localizacao: None,
                    corpo_binario: Some(bytes),
                },
                Err(estado) => Resposta::nova(estado),
            }
        }
        _ => Resposta::nova(Estado::MetodoNaoPermitido),
    }
}
