//! Projeta a navegação observada sobre os grupos sintéticos da unidade.
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::acompanhamentos::{self, GrupoDeAcompanhamento};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use std::fmt::Write as _;

#[path = "grupos_acompanhamento/criacao.rs"]
mod criacao;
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
    // A fatia sintética oferece navegação nas unidades com grupos semeados.
    (!grupos.is_empty()).then(|| (unidade.to_owned(), grupos))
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
    if metodo != "GET" {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some((unidade, grupos)) = grupos(banco, instalacao, cenario) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = escapar(&unidade);
    let total = grupos.len();
    let sufixo = if total == 1 { "registro" } else { "registros" };
    let mut html = format!(
        r#"<html><body><a id='lnkInfraUnidade'>{unidade}</a>
          <form id='frmGrupoAcompanhamentoLista'>
          <button id='btnNovo' type='button' onclick="location.href='{}'">Novo</button>
          <table summary='Tabela de Grupos de Acompanhamento.'>
          <caption>Lista de Grupos de Acompanhamento ({total} {sufixo}):</caption>
          <tr><th></th><th>Nome</th><th>Ações</th></tr>"#,
        escapar(&criacao::novo())
    );
    for grupo in grupos {
        write!(
            html,
            "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td><a href='{}'>Alterar</a></td></tr>",
            escapar(&grupo.id),
            escapar(&grupo.nome),
            escapar(&criacao::alterar(&grupo.id))
        )
        .expect("formatação String");
    }
    html.push_str("</table></form></body></html>");
    Resposta::html(html)
}
