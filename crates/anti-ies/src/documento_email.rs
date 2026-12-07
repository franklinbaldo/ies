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

fn url(processo: &str, documento: &str, origem: &str) -> String {
    format!(
        "controlador.php?acao=documento_enviar_email&acao_origem={origem}&id_procedimento={processo}&id_documento={documento}&arvore=1&infra_hash={}",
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
    andamentos::ler(banco, origem, cenario, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
        .filter(|h| h.total_declarado == h.linhas.len() as u64)
        .ok_or(Estado::DadosInsuficientes)?;
    documento_versoes::ler(banco, origem, cenario, doc)
        .map_err(|_| Estado::DadosInsuficientes)?
        .filter(|d| d.id_procedimento == processo)
        .ok_or(Estado::NaoEncontrado)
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
        let link = url(processo, doc, "arvore_visualizar");
        let script = format!(
            "<script>\nfunction enviarEmailDocumento(){{\nabrirJanela('documentoEmail','{link}');\n}}\n</script></body>"
        );
        resposta.corpo = resposta.corpo.replacen("</body>", &script, 1);
    }
    resposta
}

fn formulario(processo: &str, doc: &str, rotulo: &str) -> Resposta {
    let action = escapar(&url(processo, doc, "documento_enviar_email"));
    let rotulo = escapar(rotulo);
    Resposta::html(format!(
        r#"<html><body><form id="frmEmail" method="post" action="{action}">
<button name="btnEnviar" type="button" onclick="submeterFormulario();">Enviar</button>
<select name="selDe" id="selDe"><option value="null">Selecione</option><option value="{REMETENTE}">Unidade de teste</option></select>
<input type="hidden" name="hdnDestinatario" value="">
<input type="text" name="txtAssunto" maxlength="200">
<textarea name="txaMensagem"></textarea>
<input type="hidden" name="hdnFlagEmail" value="1">
<input type="hidden" name="hdnDocumentos" value="">
<select name="selDocumentos" id="selDocumentos" multiple><option value="{doc}">{rotulo}</option></select>
</form></body></html>"#
    ))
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
        let (processo, doc) = identidade(alvo).ok_or(Estado::RequisicaoInvalida)?;
        let d = documento(banco, origem, cenario, (processo, doc))?;
        let rotulo = format!("{} ({})", d.tipo, d.numero);
        if metodo == "GET" {
            return Ok(formulario(processo, doc, &rotulo));
        }
        if metodo != "POST" {
            return Err(Estado::MetodoNaoPermitido);
        }
        let campo = |nome| campo_formulario_unico(corpo, nome);
        let anexo = format!("{doc}±{rotulo}");
        if campo("selDe").as_deref() != Some(REMETENTE)
            || !campo("hdnDestinatario").is_some_and(|p| {
                p.strip_suffix("@example.test").is_some_and(|local| {
                    !local.is_empty()
                        && local
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b))
                })
            })
            || campo("hdnFlagEmail").as_deref() != Some("1")
            || campo("hdnDocumentos").as_deref() != Some(anexo.as_str())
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
