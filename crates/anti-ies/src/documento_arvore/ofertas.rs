//! Ações na barra do documento disponível na unidade da sessão.
use crate::{Estado, assinaturas_externas, publicacao_documento};
use iesei::cancelamento_documento::Situacao;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn ofertas_documento(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
    situacao: &Situacao,
    visivel: bool,
) -> Result<String, Estado> {
    if !visivel || !matches!(situacao, Situacao::Disponivel) {
        return Ok(String::new());
    }
    let mut acoes = publicacao_documento::oferta(banco, instalacao, cenario, processo, documento)?;
    acoes.push_str(&assinaturas_externas::botao(
        banco, instalacao, cenario, processo, documento,
    )?);
    Ok(acoes)
}
