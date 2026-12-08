//! Leitura de uma página ou de toda a caixa na visão detalhada.
use super::envio::{EnvioDoControle, Sessao, TelaAtual};
use super::passos::{contexto, ler_detalhada, paginar_detalhada, trocar, unidade_da_tela};
use super::plano::{planejar, posicao};
use super::{ErroVisaoDoControle, Visao};
use crate::caixa_detalhada::{self, LeituraDetalhada};
use crate::dominio::Categoria;
use crate::instalacao::Instalacao;
use crate::transporte::sessao::CookieDaSessao;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) enum AlcanceDaDetalhada {
    #[default]
    Lembrada,
    Pagina(usize),
    Todas,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PedidoDaDetalhada {
    pub(crate) alcance: AlcanceDaDetalhada,
    pub(crate) restaurar_visao: bool,
}

/// Lê a lista D e aproveita as categorias observadas no GET inicial da R.
pub(crate) fn listar_na_visao_detalhada<V: EnvioDoControle>(
    instalacao: &Instalacao,
    tela: &TelaAtual,
    unidade_solicitada: Option<&str>,
    pedido: PedidoDaDetalhada,
    cookie: &CookieDaSessao,
    envio: &mut V,
) -> Result<LeituraDetalhada, super::ErroVisaoDoControle> {
    let encontrado = contexto(&tela.html)?;
    let unidade = unidade_da_tela(&encontrado, unidade_solicitada)?;
    let mut sessao = Sessao {
        instalacao,
        unidade: &unidade,
        cookie,
        envio,
    };
    if encontrado.eh_detalhada() {
        return na_detalhada(&mut sessao, tela, pedido.alcance).map(|(leitura, _)| leitura);
    }
    if !encontrado.eh_resumida() {
        return Err(ErroVisaoDoControle::VisaoDoControleNaoReconhecida);
    }
    vindo_da_resumida(&mut sessao, tela, pedido)
}

fn na_detalhada<V: EnvioDoControle>(
    sessao: &mut Sessao<'_, V>,
    tela: &TelaAtual,
    alcance: AlcanceDaDetalhada,
) -> Result<(LeituraDetalhada, Option<TelaAtual>), ErroVisaoDoControle> {
    let leitura = ler_detalhada(&tela.html, sessao.unidade)?;
    let numero = match alcance {
        AlcanceDaDetalhada::Lembrada => return Ok((leitura, None)),
        AlcanceDaDetalhada::Todas => return todas_as_paginas(sessao, tela, &leitura),
        AlcanceDaDetalhada::Pagina(numero) => numero,
    };
    let encontrada = posicao(&tela.html, &leitura)?;
    let Some(pedido) = planejar(&encontrada, numero)? else {
        return Ok((leitura, None));
    };
    let (nova, leitura_n) =
        paginar_detalhada(sessao, tela, pedido, encontrada.criterio.as_deref())?;
    Ok((leitura_n, Some(nova)))
}

fn todas_as_paginas<V: EnvioDoControle>(
    sessao: &mut Sessao<'_, V>,
    tela: &TelaAtual,
    leitura: &LeituraDetalhada,
) -> Result<(LeituraDetalhada, Option<TelaAtual>), ErroVisaoDoControle> {
    let mut encontrada = posicao(&tela.html, leitura)?;
    let mut ultima: Option<TelaAtual> = None;
    let mut paginas = Vec::new();
    let mut bytes = 0;
    for numero in 1..=encontrada.paginas {
        if let Some(pedido) = planejar(&encontrada, numero)? {
            let atual = ultima.as_ref().unwrap_or(tela);
            let (nova, lida) =
                paginar_detalhada(sessao, atual, pedido, encontrada.criterio.as_deref())?;
            let observada = posicao(&nova.html, &lida)?;
            if observada.indice != pedido.indice {
                return Err(ErroVisaoDoControle::PaginaAtualDaVisaoDetalhadaIncompativelComAFaixa);
            }
            encontrada.indice = observada.indice;
            ultima = Some(nova);
        }
        let html = &ultima.as_ref().unwrap_or(tela).html;
        bytes += html.len();
        if bytes > caixa_detalhada::LIMITE_BYTES_PAGINAS {
            return Err(caixa_detalhada::ErroDetalhada::LimitePaginas.into());
        }
        paginas.push(html.clone());
    }
    let leitura = caixa_detalhada::ler_paginas(&paginas, Some(sessao.unidade))?;
    Ok((leitura, ultima))
}

/// Coleta categorias da R e, se solicitado, volta a ela após ler a D.
fn vindo_da_resumida<V: EnvioDoControle>(
    sessao: &mut Sessao<'_, V>,
    tela: &TelaAtual,
    pedido: PedidoDaDetalhada,
) -> Result<LeituraDetalhada, super::ErroVisaoDoControle> {
    let resumida = crate::paginas::juntar(std::slice::from_ref(&tela.html), Some(sessao.unidade))?;
    let mut categorias: HashMap<String, Categoria> = HashMap::new();
    let mut total = 0usize;
    for (categoria, tabela) in [
        (Categoria::Recebidos, &resumida.caixa.recebidos),
        (Categoria::Gerados, &resumida.caixa.gerados),
    ] {
        total += tabela.total_declarado;
        for processo in &tabela.processos {
            categorias.insert(processo.id.as_str().to_owned(), categoria);
        }
    }
    // Limite seguro antes de qualquer POST: ao menos um processo por página.
    if let AlcanceDaDetalhada::Pagina(numero) = pedido.alcance
        && (numero == 0 || numero > total.max(1))
    {
        return Err(super::ErroVisaoDoControle::PaginaForaDoIntervalo { solicitada: numero });
    }
    let detalhada = trocar(sessao, tela, Visao::Detalhada)?;
    let (mut leitura, ultima) = na_detalhada(sessao, &detalhada, pedido.alcance)?;
    for processo in &mut leitura.processos {
        processo.categoria = categorias.get(processo.id.as_str()).copied();
    }
    if pedido.restaurar_visao {
        trocar(
            sessao,
            ultima.as_ref().unwrap_or(&detalhada),
            Visao::Resumida,
        )?;
    }
    Ok(leitura)
}
