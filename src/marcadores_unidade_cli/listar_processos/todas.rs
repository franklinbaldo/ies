//! Coleta todas as páginas de processos filtrados por um marcador.
use super::{Grupo, Leitura, Marcador, ler_filtrada};
use crate::dominio::Categoria;
use crate::formulario_web::{CodificacaoDaTela, TelaServida};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::obter_pagina_via_com_retorno;
use crate::tela_html::HtmlServido;
use crate::transporte::envio_post;
use crate::transporte::sessao::CookieDaSessao;
use anyhow::{Context, ensure};
use std::collections::HashSet;

pub(super) struct EstadoNavegacao {
    pub(super) html_atual: HtmlServido,
    pub(super) url_atual: String,
    pub(super) anterior_paginacao: Option<(HtmlServido, String)>,
}

#[allow(clippy::too_many_arguments)]
fn coletar_categoria(
    instalacao: &Instalacao,
    codificacao: CodificacaoDaTela,
    atual: &str,
    campo: &str,
    m: &Marcador,
    categoria: Categoria,
    cookie: &CookieDaSessao,
    nav: &mut EstadoNavegacao,
) -> anyhow::Result<Grupo> {
    let inicial = ler_filtrada(&nav.html_atual, atual, campo, m)?;
    let grupo_inicial = match categoria {
        Categoria::Recebidos => inicial.recebidos,
        Categoria::Gerados => inicial.gerados,
    };
    if grupo_inicial.processos.len() == grupo_inicial.total_declarado {
        return Ok(grupo_inicial);
    }
    let total = grupo_inicial.total_declarado;
    let primeiro = if matches!(grupo_inicial.faixa, Some((1, _))) {
        grupo_inicial
    } else {
        let mut url_p1 = None;
        let paginada = obter_pagina_via_com_retorno(
            instalacao,
            &TelaServida {
                url: &nav.url_atual,
                html: &nav.html_atual,
                codificacao,
            },
            atual,
            categoria,
            1,
            cookie,
            |pedido, c| {
                url_p1 = Some(pedido.url().to_owned());
                envio_post::enviar_post(pedido, c)
            },
        )?
        .context("Paginação filtrada não retornou a página 1")?;
        nav.anterior_paginacao = Some((nav.html_atual.clone(), nav.url_atual.clone()));
        if let Some(u) = url_p1 {
            nav.url_atual = u;
        }
        nav.html_atual = paginada.html;
        if let Err(erro) = paginada.conferencia {
            return Err(erro.into());
        }
        let lida = ler_filtrada(&nav.html_atual, atual, campo, m)?;
        match categoria {
            Categoria::Recebidos => lida.recebidos,
            Categoria::Gerados => lida.gerados,
        }
    };
    let Some((1, fim1)) = primeiro.faixa else {
        anyhow::bail!("Primeira página filtrada sem faixa esperada");
    };
    if fim1 == total {
        return Ok(primeiro);
    }
    ensure!(fim1 > 0, "Primeira página filtrada vazia");
    let tamanho = fim1;
    let paginas = total.div_ceil(tamanho);
    let mut todos = Vec::with_capacity(total);
    let mut ids = HashSet::with_capacity(total);
    for p in primeiro.processos {
        ensure!(
            ids.insert(p.id.as_str().to_owned()),
            "Processo repetido na listagem filtrada: {}",
            p.id.as_str()
        );
        todos.push(p);
    }
    for pagina in 2..=paginas {
        let mut url_paginada = None;
        let paginada = obter_pagina_via_com_retorno(
            instalacao,
            &TelaServida {
                url: &nav.url_atual,
                html: &nav.html_atual,
                codificacao,
            },
            atual,
            categoria,
            pagina,
            cookie,
            |pedido, c| {
                url_paginada = Some(pedido.url().to_owned());
                envio_post::enviar_post(pedido, c)
            },
        )?
        .with_context(|| format!("Paginação filtrada não retornou a página {pagina}"))?;
        nav.anterior_paginacao = Some((nav.html_atual.clone(), nav.url_atual.clone()));
        if let Some(u) = url_paginada {
            nav.url_atual = u;
        }
        nav.html_atual = paginada.html;
        if let Err(erro) = paginada.conferencia {
            return Err(erro.into());
        }
        let lida = ler_filtrada(&nav.html_atual, atual, campo, m)?;
        let g = match categoria {
            Categoria::Recebidos => lida.recebidos,
            Categoria::Gerados => lida.gerados,
        };
        ensure!(
            g.total_declarado == total,
            "Total declarado mudou durante a paginação filtrada"
        );
        let esp_ini = (pagina - 1) * tamanho + 1;
        let esp_fim = total.min(pagina * tamanho);
        ensure!(
            g.faixa == Some((esp_ini, esp_fim)),
            "Faixa inesperada na página {pagina} filtrada"
        );
        for p in g.processos {
            ensure!(
                ids.insert(p.id.as_str().to_owned()),
                "Processo repetido entre páginas filtradas: {}",
                p.id.as_str()
            );
            todos.push(p);
        }
    }
    ensure!(
        todos.len() == total,
        "Lista filtrada incompleta após paginação"
    );
    Ok(Grupo {
        total_declarado: total,
        faixa: Some((1, total)),
        processos: todos,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ler_todas_filtradas(
    instalacao: &Instalacao,
    codificacao: CodificacaoDaTela,
    atual: &str,
    campo: &str,
    m: &Marcador,
    categoria_pedida: Option<Categoria>,
    cookie: &CookieDaSessao,
    nav: &mut EstadoNavegacao,
) -> anyhow::Result<Leitura> {
    let inicial = ler_filtrada(&nav.html_atual, atual, campo, m)?;
    let recebidos = if categoria_pedida.is_none_or(|c| c == Categoria::Recebidos) {
        coletar_categoria(
            instalacao,
            codificacao,
            atual,
            campo,
            m,
            Categoria::Recebidos,
            cookie,
            nav,
        )?
    } else {
        inicial.recebidos
    };
    let gerados = if categoria_pedida.is_none_or(|c| c == Categoria::Gerados) {
        coletar_categoria(
            instalacao,
            codificacao,
            atual,
            campo,
            m,
            Categoria::Gerados,
            cookie,
            nav,
        )?
    } else {
        inicial.gerados
    };
    let completa = [&recebidos, &gerados].iter().all(|g| {
        g.processos.len() == g.total_declarado
            && (g.total_declarado == 0 || g.faixa == Some((1, g.total_declarado)))
    });
    Ok(Leitura {
        recebidos,
        gerados,
        completa,
    })
}
