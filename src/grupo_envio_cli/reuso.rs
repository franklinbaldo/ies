use super::{ErroGrupo, ler_pagina};
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco_cli::conferir_escopo_da_lista;
use crate::colheita_do_controle::{Colheita, compativel_com_unidade};
use crate::consulta_do_controlador::id_decimal;
use crate::instalacao::Instalacao;
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, TelaAtual};
use crate::{controle_reconhecido, unidade_lupa};

const LISTAR: AcaoDoSei = AcaoDoSei::GrupoUnidadeListar;

/// Relê o catálogo pela oferta da mesma unidade antes de voltar ao Controle.
pub(super) fn reler_lista_publicada<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    colheita: &Colheita<'_>,
    anterior: &TelaAtual,
    unidade: &str,
    envio: &mut V,
) -> anyhow::Result<TelaAtual> {
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let controle = sessao.url_do_controle();
    let url = &anterior.url;
    let oferta = TelaDoControle {
        url: url.clone(),
        html: anterior.html.clone(),
        mime: anterior.mime.clone(),
        instalacao: instalacao.clone(),
    };
    if let (Ok(sistema), Ok(id_unidade)) = (
        id_decimal(url, "infra_sistema"),
        id_decimal(url, "infra_unidade_atual"),
    ) && compativel_com_unidade(controle, sistema, id_unidade)
        && conferir_escopo_da_lista(
            &oferta,
            &oferta.html,
            "frmGrupoUnidadeLista",
            LISTAR,
            unidade,
        )
        .is_some()
    {
        let cookie = sessao.cookie().valor()?;
        let (html, mime) = decodificar_tela_get(&instalacao, url, envio.get(url, cookie)?)?;
        let tela = TelaDoControle {
            url: url.clone(),
            html,
            mime,
            instalacao,
        };
        if conferir_escopo_da_lista(&tela, &tela.html, "frmGrupoUnidadeLista", LISTAR, unidade)
            .is_some()
        {
            return Ok(TelaAtual {
                url: tela.url,
                html: tela.html,
                mime: tela.mime,
            });
        }
    }
    abrir_lista_com_colheita(sessao, Some(unidade), colheita, envio).map(|(_, _, tela)| tela)
}

pub(super) fn abrir_lista_com_colheita<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(String, Instalacao, TelaAtual)> {
    abrir_lista_com_controle(sessao, unidade_esperada, colheita, envio, drop)
}

pub(super) fn abrir_lista_com_controle<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(TelaDoControle),
) -> anyhow::Result<(String, Instalacao, TelaAtual)> {
    let instalacao =
        Instalacao::interpretar(sessao.origem()).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let cookie = sessao.cookie().valor()?;
    let guardada = colheita.tentar_lista(
        LISTAR,
        unidade_esperada,
        |url| {
            let (html, mime) = decodificar_tela_get(&instalacao, url, envio.get(url, cookie)?)?;
            Ok(TelaDoControle {
                url: url.to_owned(),
                html,
                mime,
                instalacao: instalacao.clone(),
            })
        },
        |tela, unidade| {
            conferir_escopo_da_lista(&tela, &tela.html, "frmGrupoUnidadeLista", LISTAR, unidade)?;
            ler_pagina(&tela.html).ok()?;
            Some(TelaAtual {
                url: tela.url,
                html: tela.html,
                mime: tela.mime,
            })
        },
    )?;
    if let Some((unidade, tela)) = guardada {
        return Ok((unidade, instalacao, tela));
    }
    let controle = ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade_esperada.is_some_and(|v| v != unidade) {
        return Err(ErroGrupo::UnidadeInesperada.into());
    }
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = unidade_lupa::destino(&controle.html, &controle.url, sessao.origem(), LISTAR)?;
    let (html, mime) = decodificar_tela_get(&instalacao, &url, envio.get(&url, cookie)?)?;
    let tela = TelaDoControle {
        url: url.clone(),
        html,
        mime,
        instalacao: instalacao.clone(),
    };
    if conferir_escopo_da_lista(&tela, &tela.html, "frmGrupoUnidadeLista", LISTAR, &unidade)
        .is_some()
        && ler_pagina(&tela.html).is_ok()
    {
        colheita.guardar_menu_contextual(LISTAR, &url, &unidade);
    }
    receber_controle(controle);
    Ok((
        unidade,
        instalacao,
        TelaAtual {
            url,
            html: tela.html,
            mime: tela.mime,
        },
    ))
}
