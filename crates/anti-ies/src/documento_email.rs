//! Bancada de correspondência eletrônica. O único efeito é o histórico local.
use crate::{Estado, Resposta, documentos::campo_formulario_unico, escapar, parametro_unico};
use iesei::{
    andamentos, cancelamento_documento::Situacao, documento_versoes, instalacao::Instalacao,
};
use rusqlite::Connection;

const REMETENTE: &str = "unidade@example.test";

pub(crate) fn botao() -> &'static str {
    "<a href=\"#\" onclick=\"enviarEmailDocumento();\">Enviar Documento por Correio Eletrônico</a>"
}

pub(crate) fn botao_processo() -> &'static str {
    "<a href=\"#\" onclick=\"enviarEmailProcedimento();\">Enviar correspondência eletrônica</a>"
}

fn url(processo: &str, documento: Option<&str>, origem: &str) -> String {
    let (acao, doc) = match documento {
        Some(doc) => (
            "documento_enviar_email",
            format!("&id_documento={doc}&infra_sistema=100000100&infra_unidade_atual=110000001"),
        ),
        None => ("procedimento_enviar_email", String::new()),
    };
    format!(
        "controlador.php?acao={acao}&acao_origem={origem}&id_procedimento={processo}{doc}&arvore=1&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )
}

fn identidade(alvo: &str) -> Option<(&str, &str)> {
    let decimal = |id: &&str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    Some((
        parametro_unico(alvo, "id_procedimento").filter(decimal)?,
        parametro_unico(alvo, "id_documento").filter(decimal)?,
    ))
}

fn documento(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    (processo, doc): (&str, &str),
) -> Result<documento_versoes::DocumentoSimulado, Estado> {
    if !matches!(
        crate::documento_cancelar::estado(banco, origem, cenario, doc, processo)?,
        Some(Situacao::Disponivel)
    ) {
        return Err(Estado::NaoEncontrado);
    }
    historico_completo(banco, origem, cenario, processo)?;
    documento_versoes::ler(banco, origem, cenario, doc)
        .map_err(|_| Estado::DadosInsuficientes)?
        .filter(|d| d.id_procedimento == processo)
        .ok_or(Estado::NaoEncontrado)
}

fn historico_completo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
) -> Result<(), Estado> {
    iesei::documentos_simulados::conferir_abertura(banco, origem, cenario, processo)
        .map_err(|e| crate::documentos::erros_de_modelo(&e).estado)?;
    andamentos::ler(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .filter(|h| h.total_declarado == h.linhas.len() as u64)
        .ok_or(Estado::DadosInsuficientes)?;
    Ok(())
}

pub(crate) fn complementar_no(
    mut resposta: Resposta,
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && metodo == "GET"
        && let Some((processo, doc)) = identidade(alvo)
        && documento(banco, origem, cenario, (processo, doc)).is_ok()
    {
        let link = url(processo, Some(doc), "arvore_visualizar");
        let script = format!(
            "<script>\nfunction enviarEmailDocumento(){{\nabrirJanela('documentoEmail','{link}');\n}}\n</script></body>"
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &script, 1);
    } else if resposta.estado == Estado::Ok
        && metodo == "GET"
        && matches!(
            crate::documento_versoes::parametro(alvo, "id_documento"),
            Ok(None)
        )
        && let Some(processo) = parametro_unico(alvo, "id_procedimento")
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        && historico_completo(banco, origem, cenario, processo).is_ok()
    {
        let link = url(processo, None, "arvore_visualizar");
        let script =
            format!("<script>\nvar linkProcedimentoEnviarEmail = '{link}';\n</script></body>");
        resposta.corpo = resposta.corpo.replacen("</body>", &script, 1);
    }
    resposta
}

pub(crate) fn aceita_acao(acao: &str) -> bool {
    matches!(
        acao,
        "documento_enviar_email" | "procedimento_enviar_email" | "documento_selecionar"
    )
}

fn url_selecionar_documentos(processo: &str) -> String {
    format!(
        "controlador.php?acao=documento_selecionar&tipo_selecao=2&id_object=objLupaDocumentos&id_procedimento={processo}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )
}

fn formulario(processo: &str, documento: Option<(&str, &str)>) -> Resposta {
    let doc = documento.map(|(doc, _)| doc);
    let origem = if doc.is_some() {
        "documento_enviar_email"
    } else {
        "procedimento_enviar_email"
    };
    let action = escapar(&url(processo, doc, origem));
    let anexos = documento.map_or_else(String::new, |(doc, rotulo)| {
        let rotulo = escapar(rotulo);
        format!("<option value='{doc}'>{rotulo}</option>")
    });
    let lupa = if doc.is_none() {
        format!(
            "<script>objLupaDocumentos = new infraLupaSelect('selDocumentos','hdnDocumentos','{}');</script>",
            url_selecionar_documentos(processo)
        )
    } else {
        String::new()
    };
    Resposta::html(format!(
        r#"<html><body>{lupa}<form id="frmEmail" method="post" action="{action}">
<button name="btnEnviar" type="button" onclick="submeterFormulario();">Enviar</button>
<select name="selDe" id="selDe"><option value="null">Selecione</option><option value="{REMETENTE}">Unidade de teste</option></select>
<input type="hidden" name="hdnDestinatario" value="">
<input type="checkbox" id="chkSinCCO" name="chkSinCCO">
<input type="text" name="txtAssunto" maxlength="200">
<textarea name="txaMensagem"></textarea>
<input type="hidden" name="hdnFlagEmail" value="1">
<input type="hidden" name="hdnDocumentos" value="">
<select name="selDocumentos" id="selDocumentos" multiple>{anexos}</select>
</form></body></html>"#
    ))
}

fn destinatarios_validos(valor: &str) -> bool {
    let mut qtd = 0usize;
    for parte in valor.split(';') {
        qtd += 1;
        let ok = parte.strip_suffix("@example.test").is_some_and(|local| {
            !local.is_empty()
                && local
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b))
        });
        if !ok {
            return false;
        }
    }
    qtd > 0
}

fn anexos_validos(
    valor: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    processo: &str,
) -> Result<bool, Estado> {
    if valor.is_empty() {
        return Ok(true);
    }
    let disponiveis = iesei::processo_acessos_externos::liberacao::protocolos_selecionaveis(
        banco, origem, cenario, processo,
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    let mut vistos = std::collections::HashSet::new();
    for item in valor.split('¥') {
        let Some((id, rotulo)) = item.split_once('±') else {
            return Ok(false);
        };
        if id.is_empty()
            || rotulo.is_empty()
            || !vistos.insert(id)
            || !disponiveis.iter().any(|p| p.id_documento == id)
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn responder_selecionar(
    metodo: &str,
    alvo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Result<Resposta, Estado> {
    if metodo != "GET" {
        return Err(Estado::MetodoNaoPermitido);
    }
    let processo = parametro_unico(alvo, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Estado::RequisicaoInvalida)?;
    historico_completo(banco, origem, cenario, processo)?;
    let docs = iesei::processo_acessos_externos::liberacao::protocolos_selecionaveis(
        banco, origem, cenario, processo,
    )
    .map_err(|_| Estado::DadosInsuficientes)?;
    let n = docs.len();
    let reg = if n == 1 { "registro" } else { "registros" };
    let mut linhas = String::new();
    for (idx, doc) in docs.iter().enumerate() {
        let id = escapar(&doc.id_documento);
        let num = escapar(&doc.numero_sei);
        let tipo = escapar(&doc.tipo);
        let titulo = escapar(&format!("{} - {}", doc.numero_sei, doc.tipo));
        linhas.push_str(&format!(
            "<tr class='infraTrClara'><td><input class='infraCheckbox' id='chkInfraItem{idx}' name='chkInfraItem{idx}' title='{titulo}' type='checkbox' value='{id}'></td><td data-label='Nº SEI'><a href='#'>{num}</a></td><td data-label='Documento'>{tipo}</td></tr>"
        ));
    }
    Ok(Resposta::html(format!(
        "<html><head><meta charset='utf-8'></head><body><table class='infraTable'><caption class='infraCaption'>Lista de Documentos ({n} {reg}):</caption><tr><th></th><th>Nº SEI</th><th>Documento</th></tr>{linhas}</table></body></html>"
    )))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let resposta = (|| {
        if parametro_unico(alvo, "acao") == Some("documento_selecionar") {
            return responder_selecionar(metodo, alvo, banco, origem, cenario);
        }
        let processo = parametro_unico(alvo, "id_procedimento")
            .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
            .ok_or(Estado::RequisicaoInvalida)?;
        let doc_e_rotulo = match parametro_unico(alvo, "acao") {
            Some("documento_enviar_email") => {
                let (_, doc) = identidade(alvo).ok_or(Estado::RequisicaoInvalida)?;
                let d = documento(banco, origem, cenario, (processo, doc))?;
                Some((doc, format!("{} ({})", d.tipo, d.numero)))
            }
            Some("procedimento_enviar_email")
                if matches!(
                    crate::documento_versoes::parametro(alvo, "id_documento"),
                    Ok(None)
                ) =>
            {
                historico_completo(banco, origem, cenario, processo)?;
                None
            }
            _ => return Err(Estado::RequisicaoInvalida),
        };
        if metodo == "GET" {
            return Ok(formulario(
                processo,
                doc_e_rotulo.as_ref().map(|(doc, r)| (*doc, r.as_str())),
            ));
        }
        if metodo != "POST" {
            return Err(Estado::MetodoNaoPermitido);
        }
        let campo = |nome| campo_formulario_unico(corpo, nome);
        let cco_ok = matches!(campo("chkSinCCO").as_deref(), None | Some("on"));
        let hdn_documentos = campo("hdnDocumentos").unwrap_or_default();
        let docs_ok = match &doc_e_rotulo {
            Some((doc, rotulo)) => hdn_documentos == format!("{doc}±{rotulo}"),
            None => anexos_validos(&hdn_documentos, banco, origem, cenario, processo)?,
        };
        if campo("selDe").as_deref() != Some(REMETENTE)
            || !cco_ok
            || !campo("hdnDestinatario").is_some_and(|p| destinatarios_validos(&p))
            || campo("hdnFlagEmail").as_deref() != Some("1")
            || !docs_ok
            || !campo("txtAssunto")
                .is_some_and(|a| !a.trim().is_empty() && a.encode_utf16().count() <= 200)
            || !campo("txaMensagem").is_some_and(|m| !m.trim().is_empty())
        {
            return Err(Estado::RequisicaoInvalida);
        }
        andamentos::acrescentar_correspondencia(banco, origem, cenario, processo)
            .map_err(|_| Estado::DadosInsuficientes)?;
        Ok(Resposta::html(String::from(
            r"<html><head><script>
alert('E-mail enviado.\n\nVerifique posteriormente a caixa postal da unidade.');
</script></head><body></body></html>",
        )))
    })();
    resposta.unwrap_or_else(Resposta::nova)
}
