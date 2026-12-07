//! Formulário e vínculo de movimentação sintética, a partir do SQLite.
use crate::{Estado, Resposta, documentos::campo_formulario_unico, parametro_unico};
use iesei::{documento_movimento, instalacao::Instalacao};
use rusqlite::Connection;

pub(crate) fn link(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    doc: &str,
    processo: &str,
) -> Result<String, Estado> {
    if !documento_movimento::oferecido(banco, origem, cenario, doc, processo)
        .map_err(|_| Estado::DadosInsuficientes)?
    {
        return Ok(String::new());
    }
    Ok(format!(
        "<a href=\"controlador.php?acao=documento_mover&id_procedimento={processo}&id_documento={doc}&infra_hash={}\">Mover Documento</a>",
        crate::protocolo_sintetico::INFRA_HASH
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
    let decimal = |id: &&str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit());
    let (Some(doc), Some(de)) = (
        parametro_unico(alvo, "id_documento").filter(decimal),
        parametro_unico(alvo, "id_procedimento").filter(decimal),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match documento_movimento::oferecido(banco, origem, cenario, doc, de) {
        Ok(true) => {}
        Ok(false) => return Resposta::nova(Estado::NaoEncontrado),
        Err(_) => return Resposta::nova(Estado::DadosInsuficientes),
    }
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    if metodo == "GET" {
        return Resposta::html(format!(
            r#"<html><head><script>
objAjax = new infraAjaxComplementar('txtProcedimentoDestino','controlador_ajax.php?acao_ajax=protocolo_RI1023&infra_hash={hash}');
</script></head><body>
<form id="frmDocumentoMover" method="post" action="controlador.php?acao=documento_mover&amp;id_procedimento={de}&amp;id_documento={doc}&amp;infra_hash={hash}">
<input name="txtProcedimentoDestino" type="text" />
<input name="txtIdentificacaoProcedimentoDestino" type="text" />
<input name="hdnIdProcedimentoDestino" type="hidden" value="" />
<textarea name="txaMotivo"></textarea>
<input name="sbmMover" type="submit" value="Mover" />
</form></body></html>"#
        ));
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let campo = |nome| campo_formulario_unico(corpo, nome);
    let (Some(para), Some(nup), Some(motivo)) = (
        campo("hdnIdProcedimentoDestino"),
        campo("txtProcedimentoDestino"),
        campo("txaMotivo"),
    ) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    if campo("sbmMover").as_deref() != Some("Mover")
        || campo("txtIdentificacaoProcedimentoDestino").is_none()
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    let pedido = documento_movimento::Pedido {
        doc,
        de,
        para: &para,
        nup: &nup,
        motivo: &motivo,
    };
    match documento_movimento::mover(banco, origem, cenario, pedido) {
        Ok(rel) => Resposta::redirecionar(format!(
            "controlador.php?acao=documento_mover&resultado=1&id_procedimento={de}&id_documento={doc}-{rel}&infra_hash={hash}"
        )),
        Err(documento_movimento::Erro::Invalido) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(_) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

pub(crate) fn no(indice: usize, pai: &str, m: &documento_movimento::Movido) -> String {
    let doc = &m.documento;
    let rel = m.relacao;
    let numero = &m.numero;
    let destino = &m.destino;
    let nup = crate::escapar(&m.nup_destino).replace('\'', "&#39;");
    let tipo = m
        .tipo
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('<', "\\u003c");
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        r#"Nos[{indice}] = new infraArvoreNo("DOCUMENTO_MOVIDO","{doc}-{rel}","{pai}","controlador.php?acao=arvore_visualizar&id_procedimento={pai}&infra_hash={hash}","ifrConteudoVisualizacao","{tipo} ({numero})","Documento movido","svg/documento_movido.svg","svg/documento_movido.svg","svg/documento_movido.svg",true,true,null,null,"noVisitado","{numero}");
Nos[{indice}].acoes = '';
Nos[{indice}].src = '';
Nos[{indice}].html = 'Documento movido para o processo <a href="controlador.php?acao=procedimento_trabalhar&id_procedimento={destino}&id_documento={doc}&infra_hash={hash}">{nup}</a>.';
"#
    )
}
