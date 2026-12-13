//! Projeta a navegação observada sobre os grupos sintéticos da unidade.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::acompanhamentos::{self, GrupoDeAcompanhamento};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

#[path = "grupos_acompanhamento/criacao.rs"]
mod criacao;
#[path = "grupos_acompanhamento/exclusao.rs"]
mod exclusao;
#[path = "grupos_acompanhamento/listagem.rs"]
mod listagem;

const HASH: &str = crate::protocolo_sintetico::INFRA_HASH;

fn grupos(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Option<(String, Vec<GrupoDeAcompanhamento>)> {
    let controle = iesei::banco_cassettes::ler(banco, instalacao, cenario).ok()??;
    let unidade = controle.unidade.as_str();
    let grupos = acompanhamentos::grupos(banco, instalacao, cenario, unidade).ok()?;
    // Uma fotografia de acompanhamento também sustenta um catálogo conhecido vazio.
    (!grupos.is_empty()
        || matches!(
            acompanhamentos::unidade_observada(banco, instalacao, cenario, unidade),
            Ok(true)
        ))
    .then(|| (unidade.to_owned(), grupos))
}

pub(crate) fn acrescentar_menu(
    mut resposta: Resposta,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if resposta.estado == Estado::Ok
        && (grupos(banco, instalacao, cenario).is_some()
            || listagem::publicada(banco, instalacao, cenario))
    {
        let link = format!(
            "<a href='controlador.php?acao=acompanhamento_listar&amp;infra_hash={HASH}'>Acompanhamento Especial</a>"
        );
        resposta.corpo = resposta
            .corpo
            .replacen("</body>", &format!("{link}</body>"), 1);
    }
    resposta
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if parametro_unico(alvo, "infra_hash") != Some(HASH) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if parametro_unico(alvo, "acao") == Some("acompanhamento_listar") {
        return listagem::responder(metodo, corpo, banco, instalacao, cenario);
    }
    if matches!(
        parametro_unico(alvo, "acao"),
        Some("grupo_acompanhamento_cadastrar" | "grupo_acompanhamento_alterar")
    ) {
        return criacao::responder(metodo, alvo, corpo, banco, instalacao, cenario);
    }
    if parametro_unico(alvo, "acao") == Some(exclusao::EXCLUIR) {
        return exclusao::responder(metodo, alvo, corpo, banco, instalacao, cenario);
    }
    if metodo != "GET"
        && (metodo != "POST" || parametro_unico(alvo, "acao") != Some(criacao::LISTAR))
    {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((unidade, grupos)) = grupos(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let total = grupos.len();
    let Some(indice) = crate::infra_paginacao::pagina_do_pedido(metodo, corpo, total) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let (inicio, fim) = crate::infra_paginacao::intervalo(total, indice);
    let tamanho = fim - inicio;
    let unidade = escapar(&unidade);
    let legenda =
        crate::infra_paginacao::legenda("Lista de Grupos de Acompanhamento", total, inicio, fim);
    let mut html = format!(
        r#"<html><body><a id='lnkInfraUnidade'>{unidade}</a>
          <form id='frmGrupoAcompanhamentoLista' method='post' action='{}'>
          <button id='btnNovo' type='button' onclick="location.href='{}'">Novo</button>
          <input type='hidden' id='hdnInfraNroItens' name='hdnInfraNroItens' value='{tamanho}'>
          <div id='divInfraAreaTabela'>"#,
        escapar(&format!(
            "controlador.php?acao={}&{}",
            criacao::LISTAR,
            criacao::contexto()
        )),
        escapar(&criacao::novo())
    );
    if total > 0 {
        write!(
            html,
            "<table summary='Tabela de Grupos de Acompanhamento.'><caption>{legenda}</caption><tr><th></th><th>Nome</th><th>Ações</th></tr>"
        )
        .expect("formatação String");
    }
    for grupo in &grupos[inicio..fim] {
        write!(
            html,
            r##"<tr><td><input type='checkbox' value='{id}'></td><td>{}</td><td>
              <a href='{}'>Alterar</a>
              <a href='#ID-{id}' onclick="acaoExcluir('{id}','Grupo');">Excluir</a>
              </td></tr>"##,
            escapar(&grupo.nome),
            escapar(&criacao::alterar(&grupo.id)),
            id = escapar(&grupo.id),
        )
        .expect("formatação String");
    }
    if total > 0 {
        html.push_str("</table>");
    }
    html.push_str("</div><input type='hidden' name='hdnInfraTipoPagina' value='1'>");
    html.push_str("<input type='hidden' id='hdnInfraItemId' name='hdnInfraItemId' value=''>");
    html.push_str("<input type='hidden' id='hdnInfraItensSelecionados' name='hdnInfraItensSelecionados' value=''>");
    crate::infra_paginacao::controles(&mut html, total, indice);
    html.push_str("</form>");
    exclusao::publicar_script(&mut html);
    html.push_str("</body></html>");

    Resposta::html(html)
}
