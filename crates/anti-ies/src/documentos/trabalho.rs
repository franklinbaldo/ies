//! Tela de trabalho derivada do estado documental e da abertura da unidade.
use super::{erros_de_modelo, modelo};
use crate::{Estado, Resposta, escapar};
use iesei::documentos_simulados::ErroDocumentosSimulados;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

pub(super) fn pagina_do_processo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    id: &str,
) -> Resposta {
    let Ok(Some(processo)) = modelo::ler_processo(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::NaoEncontrado);
    };
    let Ok(documentos) = modelo::documentos(banco, origem, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    // A tela de trabalho e a árvore devem anunciar a mesma capacidade.
    // Depois de enviar sem manter aberto, o cadastro já recusa a escrita:
    // não se pode continuar oferecendo um link que não funcionará.
    let incluir = match modelo::conferir_abertura(banco, origem, cenario, id) {
        Ok(()) => format!(
            "<a id='incluirDocumento' href='controlador.php?acao=documento_escolher_tipo&amp;id_procedimento={id}&amp;infra_hash={}'>Incluir Documento</a>",
            crate::protocolo_sintetico::INFRA_HASH
        ),
        Err(ErroDocumentosSimulados::ProcessoNaoAbertoNaUnidade) => String::new(),
        Err(falha) => return erros_de_modelo(&falha),
    };
    let mut html = format!(
        "<html><body><a id='lnkInfraUnidade' href='#'>{}</a>\
         <iframe id='ifrArvore' name='ifrArvore' src='controlador.php?acao=procedimento_visualizar&amp;id_procedimento={id}&amp;infra_hash={}'></iframe>\
         <span id='numeroProcesso'>{}</span><span id='unidade'>{}</span>\
         {incluir}<ul id='documentos'>",
        escapar(&processo.unidade),
        crate::protocolo_sintetico::INFRA_HASH,
        escapar(&processo.nup),
        escapar(&processo.unidade),
    );
    for doc in documentos {
        write!(
            html,
            "<li data-id='{}' data-numero-sei='{}'>{} {}</li>",
            doc.id,
            doc.numero_sei,
            escapar(&doc.tipo),
            doc.numero_sei
        )
        .expect("formatação String");
    }
    html.push_str("</ul></body></html>");
    Resposta::html(html)
}

pub(super) fn validar_texto_inicial(
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Result<(), Estado> {
    match super::campo_formulario_unico(corpo, "rdoTextoInicial").as_deref() {
        Some("N") => Ok(()),
        None => {
            if corpo
                .split('&')
                .any(|campo| campo.split('=').next() == Some("rdoTextoInicial"))
            {
                Err(Estado::RequisicaoInvalida)
            } else {
                Ok(())
            }
        }
        Some("T") => {
            let Some(id) =
                super::campo_formulario_unico(corpo, "hdnIdTextoPadrao").filter(|v| !v.is_empty())
            else {
                return Err(Estado::RequisicaoInvalida);
            };
            let Some(nome) =
                super::campo_formulario_unico(corpo, "txtTextoPadrao").filter(|v| !v.is_empty())
            else {
                return Err(Estado::RequisicaoInvalida);
            };
            let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, origem, cenario) else {
                return Err(Estado::RequisicaoInvalida);
            };
            let Ok(textos) =
                modelo::textos_padrao(banco, origem, cenario, controle.unidade.as_str())
            else {
                return Err(Estado::DadosInsuficientes);
            };
            if textos.iter().any(|t| t.id == id && t.nome == nome) {
                Ok(())
            } else {
                Err(Estado::RequisicaoInvalida)
            }
        }
        Some("D") => {
            let Some(protocolo) =
                super::campo_formulario_unico(corpo, "txtProtocoloDocumentoTextoBase")
                    .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            else {
                return Err(Estado::RequisicaoInvalida);
            };
            let trimmed = protocolo.trim_start_matches('0');
            let normalizado = if trimmed.is_empty() { "0" } else { trimmed };
            let existe: bool = banco
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM documento_simulado WHERE origem=?1 AND cenario=?2 AND ltrim(numero, '0')=?3)",
                    rusqlite::params![origem.url_base(), cenario, normalizado],
                    |r| r.get(0),
                )
                .map_err(|_| Estado::DadosInsuficientes)?;
            if existe {
                Ok(())
            } else {
                Err(Estado::RequisicaoInvalida)
            }
        }
        _ => Err(Estado::RequisicaoInvalida),
    }
}
