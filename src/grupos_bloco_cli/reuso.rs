use super::{AcaoDoSei, FalhaTransporte, Instalacao, RespostaWeb, TipoBloco};
use crate::bloco_cli::conferir_escopo_da_lista;
use crate::colheita_do_controle::Colheita;
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get};
use std::io::Read;

const LISTAR_BLOCOS: AcaoDoSei = TipoBloco::Assinatura.acao();
pub(super) const LISTAR_GRUPOS: AcaoDoSei = AcaoDoSei::GrupoBlocoListar;

pub(super) fn ler_tela<R: Read>(
    instalacao: &Instalacao,
    url: &str,
    resposta: RespostaWeb<R>,
) -> Result<TelaDoControle, FalhaTransporte> {
    let (html, mime) = decodificar_tela_get(instalacao, url, resposta)?;
    Ok(TelaDoControle {
        instalacao: instalacao.clone(),
        url: url.to_owned(),
        html,
        mime,
    })
}

pub(super) fn link_dos_grupos(tela: &TelaDoControle) -> anyhow::Result<String> {
    crate::unidade_lupa::destino_do_botao(
        &tela.html,
        &tela.url,
        &tela.instalacao.url_base(),
        "btnGrupoBlocoListar",
        LISTAR_GRUPOS,
    )
    .map_err(Into::into)
}

pub(crate) fn colher_oferta_da_assinatura(
    colheita: &Colheita<'_>,
    tela: &TelaDoControle,
    unidade: &str,
) {
    if conferir_escopo_da_lista(tela, &tela.html, "frmBlocoLista", LISTAR_BLOCOS, unidade).is_some()
        && let Ok(url) = link_dos_grupos(tela)
    {
        colheita.guardar_menu_contextual(LISTAR_GRUPOS, &url, unidade);
    }
}

pub(super) fn ler_oferta_da_assinatura(
    tela: TelaDoControle,
    unidade: &str,
) -> Option<(Instalacao, String)> {
    conferir_escopo_da_lista(&tela, &tela.html, "frmBlocoLista", LISTAR_BLOCOS, unidade)?;
    let url = link_dos_grupos(&tela).ok()?;
    Some((tela.instalacao, url))
}

pub(super) fn ler_grupos_guardados(
    tela: &TelaDoControle,
    unidade: &str,
) -> Option<(super::Legenda, Vec<super::Grupo>)> {
    conferir_escopo_da_lista(
        &tela,
        &tela.html,
        "frmGrupoBlocoLista",
        LISTAR_GRUPOS,
        unidade,
    )?;
    super::ler_pagina(&tela.html).ok()
}
