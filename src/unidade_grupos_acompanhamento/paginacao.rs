use super::{Catalogo, FORMULARIO, LISTAR_GRUPOS, abrir_catalogo, ler_pagina, reler_catalogo};
use crate::colheita_do_controle::Colheita;
use crate::transporte::sessao::CookieDaSessao;

fn completar_catalogo<V: crate::visao_do_controle::EnvioDoControle>(
    mut catalogo: Catalogo,
    cookie: &CookieDaSessao,
    envio: &mut V,
) -> anyhow::Result<Catalogo> {
    let legenda = crate::legenda::Legenda {
        total: catalogo.lista.total_declarado,
        faixa: catalogo.lista.faixa_observada,
    };
    let primeira = crate::visao_do_controle::TelaAtual {
        url: catalogo.url.clone(),
        mime: catalogo.mime.clone(),
        html: catalogo.html.clone(),
    };
    let primeiros = std::mem::take(&mut catalogo.lista.itens);
    let completa = crate::paginacao_infra_lista::ler_todas(
        crate::paginacao_infra_lista::PedidoPaginacao {
            acao: LISTAR_GRUPOS,
            formulario: FORMULARIO,
        },
        &catalogo.instalacao,
        cookie,
        &catalogo.lista.unidade,
        primeira,
        legenda,
        primeiros,
        ler_pagina,
        |g| &g.id,
        envio,
    )?;
    catalogo.lista.faixa_observada = completa.faixa_observada;
    catalogo.lista.itens = completa.itens;
    catalogo.paginas = completa.paginas;
    catalogo.pagina_do_item = completa.pagina_do_item;
    Ok(catalogo)
}

pub(super) fn abrir_catalogo_completo<V: crate::visao_do_controle::EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Catalogo> {
    let catalogo = abrir_catalogo(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        |u, c| envio.get(u, c),
    )?;
    completar_catalogo(catalogo, cookie, envio)
}

pub(super) fn reler_catalogo_completo<V: crate::visao_do_controle::EnvioDoControle>(
    antes: &Catalogo,
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<Catalogo> {
    let catalogo = reler_catalogo(antes, url_controle, origem, cookie, colheita, |u, c| {
        envio.get(u, c)
    })?;
    completar_catalogo(catalogo, cookie, envio)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn abrir_catalogo_alcance<V: crate::visao_do_controle::EnvioDoControle>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    pagina: Option<u32>,
    todas: bool,
    envio: &mut V,
) -> anyhow::Result<Catalogo> {
    let mut catalogo = abrir_catalogo(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        |u, c| envio.get(u, c),
    )?;
    let Some(pagina) = pagina else {
        return completar_catalogo(catalogo, cookie, envio);
    };
    let _ = todas;
    let legenda = crate::legenda::Legenda {
        total: catalogo.lista.total_declarado,
        faixa: catalogo.lista.faixa_observada,
    };
    let primeira = crate::visao_do_controle::TelaAtual {
        url: catalogo.url.clone(),
        mime: catalogo.mime.clone(),
        html: catalogo.html.clone(),
    };
    let primeiros = std::mem::take(&mut catalogo.lista.itens);
    let alcance = crate::paginacao_infra_lista::ler_alcance(
        crate::paginacao_infra_lista::PedidoPaginacao {
            acao: LISTAR_GRUPOS,
            formulario: FORMULARIO,
        },
        &catalogo.instalacao,
        cookie,
        &catalogo.lista.unidade,
        primeira,
        legenda,
        primeiros,
        Some(pagina),
        false,
        ler_pagina,
        |g| &g.id,
        envio,
    )?;
    catalogo.lista.faixa_observada = alcance.faixa_observada;
    catalogo.lista.pagina_atual = alcance.pagina_atual;
    catalogo.lista.itens = alcance.itens;
    Ok(catalogo)
}
