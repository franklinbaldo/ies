//! Coorte sintética de autocomplete consultivo; não reproduz captura original.
use crate::{Estado, Resposta, escapar};
use iesei::{instalacao::Instalacao, observacao::UnidadeExibida};
use rusqlite::{Connection, params};
use std::fmt::Write as _;

pub(crate) fn autocompletar(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    let (caminho, query) = alvo.split_once('?').unwrap_or((alvo, ""));
    if !caminho.ends_with("/controlador_ajax.php") {
        return Resposta::nova(Estado::NaoEncontrado);
    }
    if query
        .split('&')
        .any(|p| p.split('=').next() == Some("acao"))
    {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if metodo != "POST" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(termo) = super::campo_opcional(corpo, "palavras_pesquisa", "")
        .filter(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(controle)) = iesei::banco_cassettes::ler(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let Ok(true) = banco.query_row(
        "SELECT EXISTS(SELECT 1 FROM pesquisa_contato_consulta WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4)",
        params![instalacao.url_base(), cenario, controle.unidade.as_str(), termo],
        |r| r.get::<_, bool>(0),
    ) else { return Resposta::nova(Estado::DadosInsuficientes); };
    let Ok(mut stmt) = banco.prepare(
        "SELECT id_contato, rotulo FROM pesquisa_contato_item WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND termo=?4 ORDER BY posicao",
    ) else { return Resposta::nova(Estado::DadosInsuficientes); };
    let Ok(itens) = stmt
        .query_map(
            params![
                instalacao.url_base(),
                cenario,
                controle.unidade.as_str(),
                termo
            ],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .and_then(|rows| rows.collect::<rusqlite::Result<Vec<_>>>())
    else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    if itens.iter().any(|(id, rotulo)| {
        id.trim().is_empty()
            || rotulo.trim().is_empty()
            || id.chars().any(char::is_control)
            || rotulo.chars().any(char::is_control)
    }) {
        return Resposta::nova(Estado::DadosInsuficientes);
    }
    let mut xml = String::from("<itens>");
    for (id, rotulo) in itens {
        let _ = write!(
            xml,
            "<item id='{}' descricao='{}'/>",
            escapar(&id),
            escapar(&rotulo)
        );
    }
    xml.push_str("</itens>");
    Resposta {
        estado: Estado::Ok,
        tipo_conteudo: "text/xml; charset=utf-8",
        corpo: xml,
        localizacao: None,
        corpo_binario: None,
    }
}

pub(super) fn criterio(
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    unidade: &UnidadeExibida,
) -> Result<(String, String, &'static str), Estado> {
    let campo = |nome| super::campo_opcional(corpo, nome, "").ok_or(Estado::RequisicaoInvalida);
    let id = campo("hdnIdContato")?;
    let rotulo = campo("txtContato")?;
    let interessado = campo("chkSinInteressado")?;
    let remetente = campo("chkSinRemetente")?;
    let destinatario = campo("chkSinDestinatario")?;
    if id.is_empty() && rotulo.is_empty() {
        return Ok((id, rotulo, ""));
    }
    if id.trim().is_empty()
        || rotulo.trim().is_empty()
        || id.chars().any(char::is_control)
        || rotulo.chars().any(char::is_control)
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let papel = match (
        interessado.as_str(),
        remetente.as_str(),
        destinatario.as_str(),
    ) {
        ("S", "", "") => "interessado",
        ("", "S", "") => "remetente",
        ("", "", "S") => "destinatario",
        ("S", "S", "") => "interessado,remetente",
        ("S", "", "S") => "interessado,destinatario",
        ("", "S", "S") => "remetente,destinatario",
        ("S", "S", "S") => "interessado,remetente,destinatario",
        _ => return Err(Estado::RequisicaoInvalida),
    };
    let (total, coincide): (i64, i64) = banco.query_row(
        "SELECT COUNT(DISTINCT rotulo), COUNT(DISTINCT CASE WHEN rotulo=?5 THEN rotulo END)
         FROM pesquisa_contato_item WHERE origem=?1 AND cenario=?2 AND unidade=?3 AND id_contato=?4",
        params![instalacao.url_base(), cenario, unidade.as_str(), id, rotulo],
        |r| Ok((r.get(0)?, r.get(1)?)),
    ).map_err(|_| Estado::DadosInsuficientes)?;
    if total != 1 || coincide != 1 {
        return Err(Estado::DadosInsuficientes);
    }
    Ok((id, rotulo, papel))
}
