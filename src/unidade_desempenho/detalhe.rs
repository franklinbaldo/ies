//! Coleta paginada do modal `estatisticas_detalhar_desempenho`.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::id_decimal;
use crate::controle_contexto::unidade_publicada_compativel;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    ResultadoDoEnvio,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::CookieDaSessao;
use crate::visao_do_controle::EnvioDoControle;
use anyhow::{Context, ensure};
use serde::Serialize;

const FORM_DETALHE: &str = "frmEstatisticasDesempenhoDetalhe";
const PAGINAR_DETALHE: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::EstatisticasDetalharDesempenho,
    formulario: FORM_DETALHE,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

#[derive(Serialize)]
pub(super) struct DetalheProcesso {
    pub(super) processo: String,
    pub(super) abertura: String,
    pub(super) conclusao: String,
    pub(super) tempo: String,
}

#[derive(Serialize)]
pub(super) struct DetalhamentoItem {
    pub(super) total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) pagina_atual: Option<usize>,
    pub(super) processos: Vec<DetalheProcesso>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn extrair_url_detalhe(
    instalacao: &Instalacao,
    linha: Elemento<'_>,
    unidade_id: Option<&str>,
) -> anyhow::Result<Option<String>> {
    let mut urls = Vec::new();
    for link in linha.elementos("a") {
        let Some(onclick) = link.atributo("onclick") else {
            continue;
        };
        let Some((_, resto)) = onclick.split_once("abrirDetalhe('") else {
            continue;
        };
        let Some((bruta, _)) = resto.split_once('\'') else {
            continue;
        };
        let bruta = bruta.replace("&amp;", "&");
        let acao = AcaoDoSei::EstatisticasDetalharDesempenho;
        let url =
            conferir_endereco_relativo_por(instalacao, &bruta, acao, "acao", acao.como_na_url())
                .context("Endereço inválido no detalhamento de desempenho")?;
        if let Some(esperada) = unidade_id {
            ensure!(
                id_decimal(&url, "infra_unidade_atual") == Ok(esperada),
                "Unidade de detalhamento diverge da consulta"
            );
        }
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    ensure!(
        urls.len() <= 1,
        "Linha de desempenho contém links conflitantes de detalhamento"
    );
    Ok(urls.into_iter().next())
}

fn ler_pagina_detalhe(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<DetalheProcesso>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORM_DETALHE)?;
    let mut tabelas = form.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|c| texto(c).starts_with("Lista de Registros de Detalhamento"))
    });
    let tabela = tabelas
        .next()
        .context("Tabela de detalhamento de desempenho ausente")?;
    ensure!(
        tabelas.next().is_none(),
        "Tabela de detalhamento de desempenho ambígua"
    );
    let caption = tabela
        .elementos("caption")
        .next()
        .context("Legenda do detalhamento ausente")?;
    let legenda = ler_legenda(&texto(caption)).context("Legenda do detalhamento inválida")?;
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("Cabeçalho do detalhamento ausente")?;
    let ths: Vec<_> = cabecalho.elementos("th").map(texto).collect();
    ensure!(
        ths == ["", "Processo", "Abertura", "Conclusão", "Tempo"],
        "Colunas inesperadas no detalhamento de desempenho: {ths:?}"
    );
    let processos = linhas
        .map(|tr| {
            let celulas: Vec<_> = tr.elementos("td").map(texto).collect();
            let [_, processo, abertura, conclusao, tempo] = celulas.as_slice() else {
                anyhow::bail!("Linha de detalhamento com número inesperado de células");
            };
            ensure!(
                !processo.is_empty() && !abertura.is_empty() && !tempo.is_empty(),
                "Linha de detalhamento incompleta"
            );
            Ok(DetalheProcesso {
                processo: processo.clone(),
                abertura: abertura.clone(),
                conclusao: conclusao.clone(),
                tempo: tempo.clone(),
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    Ok((legenda, processos))
}

pub(super) fn coletar_detalhe(
    instalacao: &Instalacao,
    cookie: &CookieDaSessao,
    unidade: &str,
    url_detalhe: &str,
    alcance: AlcanceDaLista,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<DetalhamentoItem> {
    let (html, mime) = decodificar_tela_get(
        instalacao,
        url_detalhe,
        envio.get(url_detalhe, cookie.valor()?)?,
    )?;
    ensure!(
        unidade_publicada_compativel(&arvore(&html), unidade)?,
        "Unidade publicada no detalhamento diverge da unidade ativa"
    );
    let (legenda, itens) = ler_pagina_detalhe(&html)?;
    let pagina = coletar_alcance(
        &PAGINAR_DETALHE,
        instalacao,
        cookie,
        unidade,
        alcance,
        TelaPaginavel {
            url: url_detalhe.to_owned(),
            mime,
            html,
        },
        legenda,
        itens,
        ler_pagina_detalhe,
        |sub, c| envio.post(sub, c),
        None,
    )?;
    Ok(DetalhamentoItem {
        total_declarado: pagina.total_declarado,
        faixa_observada: pagina.faixa_observada,
        pagina_atual: pagina.pagina_atual,
        processos: pagina.itens,
    })
}
