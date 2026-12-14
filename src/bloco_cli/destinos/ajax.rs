//! Candidato R333: reutiliza a extração lexical; cadastro/derivação em etapas separadas.
use crate::tela_html::{HtmlServido, arvore, javascript::url_de_autocomplete};

const PREFIXO: &str =
    "objAutoCompletarUnidade = new infraAjaxAutoCompletar('hdnIdUnidade','txtUnidade','";

/// Hipótese de forma do Todos. URL assinada precisa ainda passar pela
/// derivação da consulta tipada; não é prova de script efetivamente executado.
pub(in crate::bloco_cli) fn url_publicada(html: &HtmlServido) -> Option<String> {
    url_de_autocomplete(&arvore(html), PREFIXO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distingue_declaracao_de_destino_e_de_texto_padrao() {
        let url = "controlador_ajax.php?acao_ajax=unidade_auto_completar_outras";
        let linha = format!("{PREFIXO}{url}');");
        let ativa = format!("<script>{linha}</script>");
        let chamada =
            format!("<script>function inicializar() {{\n{linha}\n}}\ninicializar();</script>");
        let onload = format!(
            "<html><body onload=\"inicializar();\"><script>function inicializar() {{\n{linha}\n}}</script></body></html>"
        );
        for html in [ativa, chamada, onload] {
            assert_eq!(
                url_publicada(&HtmlServido::de_teste(&html)).as_deref(),
                Some(url)
            );
        }
        for html in [
            format!("<script>function inicializar() {{\n{linha}\n}}</script>"),
            format!("<script>/*\n{linha}\n*/</script>"),
            format!("<script>if (false) {{\n{linha}\n}}</script>"),
            format!("<script>{linha}\n{linha}</script>"),
            format!(
                "<script>{}</script>",
                linha.replace("objAutoCompletarUnidade", "objAutoCompletarTextoPadrao")
            ),
        ] {
            assert!(url_publicada(&HtmlServido::de_teste(&html)).is_none());
        }
    }
}
