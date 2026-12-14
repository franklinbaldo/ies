//! Ações na barra do documento disponível na unidade da sessão.
use crate::{Estado, assinaturas_externas, publicacao_documento};
use iesei::cancelamento_documento::Situacao;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn link_favoritar(documento: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        r#"<a href="controlador.php?acao=protocolo_modelo_gerenciar&amp;acao_origem=arvore_visualizar&amp;acao_retorno=arvore_visualizar&amp;id_protocolo={documento}&amp;arvore=1&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash={hash}">Adicionar aos Favoritos</a>"#
    )
}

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
    acoes.push_str(&link_favoritar(documento));
    Ok(acoes)
}
