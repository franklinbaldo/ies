//! Estrutura que o SEI publica com o catálogo vazio, sem contador.
use super::{oculto, unico, web};
use crate::acao_do_sei::AcaoDoSei;
use crate::instalacao::Instalacao;
use crate::tela_html::{Elemento, HtmlServido};

pub(super) fn reconhecer(
    instalacao: &Instalacao,
    destino: &str,
    html: &HtmlServido,
    form: Elemento<'_>,
    contexto: &web::Contexto<'_>,
) -> bool {
    let Some(barra) = unico(form.com_id("divInfraBarraComandosSuperior")) else {
        return false;
    };
    let botao = |id, valor, acao| {
        unico(barra.com_id(id)).is_some_and(|n| {
            n.nome() == "button"
                && n.atributo("type") == Some("button")
                && n.atributo("value") == Some(valor)
                && !n.presente("disabled")
        }) && crate::unidade_lupa::destino_do_botao(html, destino, &instalacao.url_base(), id, acao)
            .ok()
            .is_some_and(|alvo| {
                web::Contexto::do_controle(instalacao, &alvo).as_ref() == Some(contexto)
            })
    };
    form.atributo("method") == Some("post")
        && form.elementos("table").next().is_none()
        && form.elementos("input").count() == 2
        && form.com_id("btnExcluir").next().is_none()
        && oculto(form, "hdnInfraTipoPagina") == Some("1")
        && oculto(form, "hdnInfraSelecoes") == Some("Infra")
        && botao("btnNovo", "Novo", AcaoDoSei::GrupoContatoCadastrar)
        && botao("btnFechar", "Fechar", AcaoDoSei::Principal)
}
