//! Zero documental de Goiás observado para gerados, órgão restrito e data de geração.
use super::avancada::{Campos, ler_campos, pares_do_formulario, valor};
use super::{formulario_de_pesquisa, orgaos};
use crate::{Estado, Resposta, escapar};
use iesei::pesquisa_avancada::Escopo;
use iesei::pesquisa_avancada_documental::{self as observada, Criterios};
use iesei::pesquisa_processo;
use rusqlite::Connection;

pub(super) fn publicar(
    html: String,
    banco: &Connection,
    escopo: Escopo<'_>,
) -> rusqlite::Result<String> {
    if observada::oferece(banco, escopo)? {
        Ok(controles(html, None))
    } else {
        Ok(html)
    }
}

fn controles(html: String, filtros: Option<Criterios<'_>>) -> String {
    let (restricao, inclusao, geracao) = if filtros.is_some() {
        (" checked", "", " selected")
    } else {
        ("", " selected", "")
    };
    let mut html = html
        .replacen(
            r#"<input type="hidden" id="hdnIdUnidade""#,
            &format!(
                r#"<input type="checkbox" id="chkSinRestringirOrgao" name="chkSinRestringirOrgao" value="S"{restricao}/>
                   <input type="hidden" id="hdnIdUnidade""#
            ),
            1,
        )
        .replacen(
            r#"<div id="conteudo">"#,
            &format!(
                r#"<select name="selData" id="selData"><option value="I"{inclusao}>Inclusão</option>
                   <option value="G"{geracao}>Geração</option></select><div id="conteudo">"#
            ),
            1,
        );
    if let Some(filtros) = filtros {
        for (nome, data) in [("txtDataInicio", filtros.de), ("txtDataFim", filtros.ate)] {
            html = html.replacen(
                &format!(r#"name="{nome}" id="{nome}" value="""#),
                &format!(r#"name="{nome}" id="{nome}" value="{}""#, escapar(data)),
                1,
            );
        }
    }
    html
}

fn campo_compativel(nome: &str, valor: &str) -> bool {
    match nome {
        "rdoPesquisarEm" => valor == "D",
        "chkSinDocumentosGerados" | "chkSinRestringirOrgao" => valor == "S",
        "hdnInfraTipoPagina" => valor == "1",
        "sbmPesquisar" => valor == "Pesquisar",
        "selData" => valor == "G",
        "hdnInicio" => valor == "0",
        "q" | "txtDataInicio" | "txtDataFim" => {
            !valor.trim().is_empty() && !valor.chars().any(char::is_control)
        }
        "chkSinInteressado" | "chkSinRemetente" | "chkSinDestinatario" => {
            // Sem contato, as caixas vêm marcadas no navegador e são inertes.
            valor == "S"
        }
        "txtUnidade"
        | "hdnIdUnidade"
        | "txtAssunto"
        | "hdnIdAssunto"
        | "txtAssinante"
        | "hdnIdAssinante"
        | "txtContato"
        | "hdnIdContato"
        | "txtDescricaoPesquisa"
        | "txtObservacaoPesquisa"
        | "txtProtocoloPesquisa"
        | "selTipoProcedimentoPesquisa"
        | "selSeriePesquisa"
        | "txtNumeroDocumentoPesquisa"
        | "txtNomeArvoreDocumentoPesquisa"
        | "txtDinValorInicio"
        | "txtDinValorFim"
        | "txtUsuarioGerador1"
        | "hdnIdUsuarioGerador1"
        | "txtUsuarioGerador2"
        | "hdnIdUsuarioGerador2"
        | "txtUsuarioGerador3"
        | "hdnIdUsuarioGerador3" => valor.is_empty(),
        _ => false,
    }
}

pub(super) fn responder(corpo: &str, banco: &Connection, escopo: Escopo<'_>) -> Option<Resposta> {
    let em_documentos = pares_do_formulario(corpo).any(|par| par == ("rdoPesquisarEm", "D"));
    let tem_filtro_documental = pares_do_formulario(corpo).any(|(nome, valor)| {
        (nome == "selData" && valor == "G")
            || (nome == "chkSinRestringirOrgao" && !valor.is_empty())
    });
    if !em_documentos || !tem_filtro_documental {
        return None;
    }
    let campos = match ler_campos(corpo) {
        Ok(campos) => campos,
        Err(estado) => return Some(Resposta::nova(estado)),
    };
    let resultado = pesquisar(corpo, &campos, banco, escopo);
    Some(resultado.map_or_else(Resposta::nova, Resposta::html))
}

fn pesquisar(
    corpo: &str,
    campos: &Campos,
    banco: &Connection,
    escopo: Escopo<'_>,
) -> Result<String, Estado> {
    if ![
        "hdnInfraTipoPagina",
        "sbmPesquisar",
        "rdoPesquisarEm",
        "chkSinDocumentosGerados",
        "chkSinRestringirOrgao",
        "selData",
        "hdnInicio",
        "q",
        "txtDataInicio",
        "txtDataFim",
    ]
    .iter()
    .all(|nome| campos.contains_key(*nome))
        || !campos
            .iter()
            .all(|(nome, valor)| campo_compativel(nome, valor))
    {
        return Err(Estado::DadosInsuficientes);
    }
    let catalogo =
        pesquisa_processo::listar_orgaos(banco, escopo.instalacao, escopo.cenario, escopo.unidade)
            .map_err(|_| Estado::DadosInsuficientes)?;
    let ids = orgaos::selecionados(corpo, &catalogo)?;
    let ids: Vec<_> = ids.iter().map(String::as_str).collect();
    let filtros = Criterios {
        orgaos: &ids,
        q: valor(campos, "q"),
        de: valor(campos, "txtDataInicio"),
        ate: valor(campos, "txtDataFim"),
    };
    if !observada::tem_zero(banco, escopo, filtros).map_err(|_| Estado::DadosInsuficientes)? {
        return Err(Estado::DadosInsuficientes);
    }
    let tipos = pesquisa_processo::tipos(banco, escopo.instalacao, escopo.cenario, escopo.unidade)
        .map_err(|_| Estado::DadosInsuficientes)?;
    let html = formulario_de_pesquisa(
        escopo.unidade.as_str(),
        "",
        (filtros.q, "", "", "gerados", "", ""),
        "<div class='pesquisaSemResultado'>Nenhum resultado encontrado.</div>",
        None,
        &tipos,
        ("", ""),
    );
    Ok(controles(
        orgaos::renderizar(html, &catalogo, &ids),
        Some(filtros),
    ))
}
