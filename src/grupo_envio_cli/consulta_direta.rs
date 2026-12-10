//! Reuso do detalhe que uma linha de catálogo já publicou.
use super::{Grupo, Linha, consulta_da_linha, ler_grupo};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::EnvioDoControle;
use crate::{controle_contexto, unidade_lupa};

const LISTAR: AcaoDoSei = AcaoDoSei::GrupoUnidadeListar;
const CONSULTAR: AcaoDoSei = AcaoDoSei::GrupoUnidadeConsultar;

pub(super) fn colher_ofertas(
    linhas: &[Linha],
    url_lista: &str,
    origem: &str,
    colheita: &Colheita<'_>,
) {
    for linha in linhas {
        if let Ok(url) = consulta_da_linha(linha, url_lista, origem) {
            colheita.guardar_menu_contextual(CONSULTAR, &url, &linha.item.id);
        }
    }
}

pub(super) fn tentar_obter<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_pedida: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Option<(String, Grupo)>> {
    let controle = sessao.url_do_controle();
    let Some((_, unidade)) = colheita.link_da_unidade(LISTAR, unidade_pedida) else {
        return Ok(None);
    };
    let Some(url) = colheita.link(CONSULTAR, id) else {
        return Ok(None);
    };
    if !mesmo_escopo(&url, controle)
        || !parametro_unico(&url, "id_grupo_unidade").is_ok_and(|valor| valor == id)
        || unidade_lupa::destino_de_candidatos(
            vec![url.clone()],
            controle,
            sessao.origem(),
            CONSULTAR,
        )
        .is_err()
    {
        colheita.esquecer_link_lido(CONSULTAR, id, &url);
        return Ok(None);
    }
    let cookie = sessao.cookie().valor()?;
    let resposta = match envio.get(&url, cookie) {
        Ok(resposta) => resposta,
        Err(erro)
            if erro
                .status_http()
                .is_some_and(|r| matches!(r.status, 404 | 410)) =>
        {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let html = match decodificar_tela_get(
        &crate::instalacao::Instalacao::interpretar(sessao.origem())
            .ok_or(FalhaTransporte::OrigemNaoAutorizada)?,
        &url,
        resposta,
    ) {
        Ok((html, _)) => html,
        Err(erro)
            if erro
                .status_http()
                .is_some_and(|r| matches!(r.status, 404 | 410)) =>
        {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            return Ok(None);
        }
        Err(erro) => return Err(erro.into()),
    };
    let unidade_ok = unidade_publicada(&html, &unidade);
    let formulario_ok = formulario_no_escopo(&html, &url, sessao.origem(), controle);
    if !unidade_ok || !formulario_ok {
        colheita.esquecer_link_lido(CONSULTAR, id, &url);
        return Ok(None);
    }
    match ler_grupo(&html, id) {
        Ok(grupo) => Ok(Some((unidade, grupo))),
        Err(_) => {
            colheita.esquecer_link_lido(CONSULTAR, id, &url);
            Ok(None)
        }
    }
}

pub(super) fn mesmo_escopo(url: &str, controle: &str) -> bool {
    ["infra_sistema", "infra_unidade_atual"]
        .into_iter()
        .all(|chave| id_decimal(url, chave).is_ok_and(|id| id_decimal(controle, chave) == Ok(id)))
}

fn parametro_unico<'a>(url: &'a str, nome: &'static str) -> Result<&'a str, anyhow::Error> {
    let query = url.split_once('?').map(|(_, q)| q).unwrap_or_default();
    Ok(ConsultaDoControlador::ler(query)?.unico(nome)?)
}

pub(super) fn unidade_publicada(html: &crate::tela_html::HtmlServido, unidade: &str) -> bool {
    controle_contexto::unidade_html(&crate::tela_html::arvore(html))
        .is_ok_and(|unidade_publicada| unidade_publicada.as_deref() == Some(unidade))
}

pub(super) fn formulario_no_escopo(
    html: &crate::tela_html::HtmlServido,
    url: &str,
    origem: &str,
    controle: &str,
) -> bool {
    let dom = crate::tela_html::arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        return false;
    };
    if form.nome() != "form" {
        return false;
    }
    let Some(action) = form.atributo("action") else {
        return false;
    };
    let Ok(destino) =
        unidade_lupa::destino_de_candidatos(vec![action.to_owned()], url, origem, CONSULTAR)
    else {
        return false;
    };
    mesmo_escopo(&destino, controle)
}

#[cfg(test)]
#[path = "consulta_direta_tests.rs"]
mod tests;
