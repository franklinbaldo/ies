//! Travessia da consulta de acervo com o envio nativo, sem retry de POST.
use super::{ErroAcervo, ProcessoDoAcervo, conferir_pagina, detalhe, total_do_resultado};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, ErroSubmissaoFormulario,
    EstadoDeSessao, OperacaoDeFormulario, ResultadoDoEnvio, SubmissaoDerivada, TelaServida,
    derivar_submissao,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioContado, EnvioDoControle, EnvioHttps, TelaAtual};

/// Reutiliza o formulário da página atual, sem fabricar action ou hash.
/// O índice é zero-based; o corpo original não foi persistido pelo gravador.
pub(super) fn formulario_da_pagina(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    pagina: usize,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
        acao: crate::acao_do_sei::AcaoDoSei::EstatisticasDetalharUnidade,
        formulario: "frmEstatisticasLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraPaginaAtual"],
        campos_ocultos_reescritos: &["hdnInfraPaginaAtual"],
        campos_usuario: &[],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    };
    derivar_submissao(
        &PAGINAR,
        instalacao,
        tela,
        Some(unidade),
        &[("hdnInfraPaginaAtual", &pagina.to_string())],
    )
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroEnvioPagina {
    Submissao(#[from] ErroSubmissaoFormulario),
    Redirecionamento,
}

/// Conserva a URL do POST e o MIME da resposta para a próxima derivação.
/// Reutiliza todas as verificações do envio comum, sem repetir a requisição.
pub(super) fn enviar_pagina_via<R: std::io::Read>(
    submissao: SubmissaoDerivada,
    cookie: &crate::transporte::sessao::CookieDaSessao,
    enviar: impl FnOnce(
        SubmissaoDerivada,
        &str,
    ) -> Result<
        crate::formulario_web::RespostaDoPost<R>,
        crate::transporte::FalhaTransporte,
    >,
) -> Result<(String, String, HtmlServido), ErroEnvioPagina> {
    use crate::formulario_web::{RespostaDoEnvio, enviar_submissao_via};
    let url = submissao.url().to_owned();
    let mut mime = String::new();
    let resposta = enviar_submissao_via(submissao, cookie, |post, cookie| {
        let resposta = enviar(post, cookie)?;
        mime.clone_from(&resposta.resposta.mime);
        Ok(resposta)
    })?;
    match resposta {
        RespostaDoEnvio::Html(html) => Ok((url, mime, html)),
        RespostaDoEnvio::Redirecionamento(_) => Err(ErroEnvioPagina::Redirecionamento),
    }
}

fn link_do_menu(instalacao: &Instalacao, html: &HtmlServido) -> Result<String, ErroAcervo> {
    use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
    use crate::consulta_do_controlador::menciona_acao;
    let acao = AcaoDoSei::GerarEstatisticasUnidade;
    let dom = arvore(html);
    let mut links = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|href| menciona_acao(href, acao));
    let href = links
        .next()
        .ok_or(ErroAcervo::MenuDeEstatisticasNaoReconhecido)?;
    if links.next().is_some() {
        return Err(ErroAcervo::MenuDeEstatisticasNaoReconhecido);
    }
    conferir_endereco_relativo_por(instalacao, href, acao, "acao", acao.como_na_url())
        .map_err(|_| ErroAcervo::MenuDeEstatisticasNaoReconhecido)
}

pub(crate) fn link_para_indice(instalacao: &Instalacao, html: &HtmlServido) -> Option<String> {
    link_do_menu(instalacao, html).ok()
}

fn tela_servida(tela: &TelaAtual) -> Result<TelaServida<'_>, ErroAcervo> {
    Ok(TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao: codificacao_da_tela(&tela.mime)
            .ok_or(ErroAcervo::CharsetDaTelaNaoSuportado)?,
    })
}

fn get<V: EnvioDoControle>(
    envio: &mut V,
    sessao: &ReferenciasDaSessao,
    url: String,
) -> Result<TelaAtual, crate::transporte::FalhaTransporte> {
    // O chamador fornece somente o link conferido na mesma instalação.
    let resposta = envio.get(&url, sessao.cookie().valor()?)?;
    let mime = resposta.mime.clone();
    let html = crate::transporte::decodificar_resposta(resposta)?;
    Ok(TelaAtual { url, html, mime })
}

fn post<V: EnvioDoControle>(
    envio: &mut V,
    sessao: &ReferenciasDaSessao,
    submissao: SubmissaoDerivada,
) -> Result<TelaAtual, ErroEnvioPagina> {
    let (url, mime, html) = enviar_pagina_via(submissao, sessao.cookie(), |post, cookie| {
        envio.post(post, cookie)
    })?;
    Ok(TelaAtual { url, html, mime })
}

pub(super) fn formulario_com_orgao(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    (de, ate): (DataCivil, DataCivil),
    orgao: &str,
) -> Result<SubmissaoDerivada, ErroSubmissaoFormulario> {
    const CONSULTAR: OperacaoDeFormulario = OperacaoDeFormulario {
        acao: AcaoDoSei::GerarEstatisticasUnidade,
        formulario: "frmEstatisticas",
        envio: EnvioDoFormulario::BotaoDeEnvio("sbmPesquisar"),
        campos_ocultos_exigidos: &[],
        campos_ocultos_reescritos: &[],
        campos_usuario: &["selOrgao", "txtPeriodoDe", "txtPeriodoA"],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
            evidencia: "Todos estatisticas.py: consulta historica, sem escrita observada",
        },
    };
    derivar_submissao(
        &CONSULTAR,
        instalacao,
        tela,
        Some(unidade),
        &[
            ("selOrgao", orgao),
            ("txtPeriodoDe", &de.to_string()),
            ("txtPeriodoA", &ate.to_string()),
        ],
    )
}

pub(crate) fn consultar_estatisticas_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    periodo: (DataCivil, DataCivil),
    orgao: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(
    String,
    Instalacao,
    Option<crate::unidade_desempenho::filtros::OrgaoSelecionado>,
    TelaAtual,
)> {
    let inst = Instalacao::interpretar(sessao.origem())
        .ok_or(crate::transporte::FalhaTransporte::OrigemNaoAutorizada)?;
    let guardada = colheita.tentar_lista(
        AcaoDoSei::GerarEstatisticasUnidade,
        unidade_esperada,
        |url| get(envio, sessao, url.to_owned()),
        |tela, unidade| {
            if crate::controle_contexto::unidade_html(&arvore(&tela.html)).ok()?? != unidade {
                return None;
            }
            let servida = tela_servida(&tela).ok()?;
            for chave in ["infra_sistema", "infra_unidade_atual"] {
                id_decimal(&tela.url, chave).ok()?;
            }
            let tentativa = (|| -> anyhow::Result<_> {
                let selecionado = orgao
                    .map(|pedido| {
                        crate::unidade_desempenho::filtros::resolver_orgao(
                            &tela.html,
                            "frmEstatisticas",
                            pedido,
                        )
                    })
                    .transpose()?;
                let valor_orgao = selecionado.as_ref().map_or("", |s| s.valor.as_str());
                let consulta =
                    formulario_com_orgao(&inst, &servida, unidade, periodo, valor_orgao)?;
                for chave in ["infra_sistema", "infra_unidade_atual"] {
                    if id_decimal(&tela.url, chave)? != id_decimal(consulta.url(), chave)? {
                        anyhow::bail!("Escopo divergente");
                    }
                }
                Ok((selecionado, consulta))
            })();
            match tentativa {
                Ok(par) => Some(Ok(par)),
                Err(erro) if orgao.is_some() => Some(Err(erro)),
                Err(_) => None,
            }
        },
    )?;
    if let Some((unidade, tentativa)) = guardada {
        let (selecionado, consulta) = tentativa?;
        return Ok((unidade, inst, selecionado, post(envio, sessao, consulta)?));
    }
    let controle = ler_tela_via(
        sessao.url_do_controle(),
        sessao.cookie(),
        sessao.origem(),
        |url, cookie| envio.get(url, cookie),
    )?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    if unidade_esperada.is_some_and(|esperada| esperada != unidade) {
        return Err(ErroAcervo::UnidadeDiferenteDaSolicitada.into());
    }
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = link_do_menu(&inst, &controle.html)?;
    let tela = get(envio, sessao, url)?;
    let selecionado = orgao
        .map(|pedido| {
            crate::unidade_desempenho::filtros::resolver_orgao(
                &tela.html,
                "frmEstatisticas",
                pedido,
            )
        })
        .transpose()?;
    let valor_orgao = selecionado.as_ref().map_or("", |s| s.valor.as_str());
    let consulta =
        formulario_com_orgao(&inst, &tela_servida(&tela)?, &unidade, periodo, valor_orgao)?;
    let resultado = post(envio, sessao, consulta)?;
    Ok((unidade, inst, selecionado, resultado))
}

pub(crate) fn consultar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    periodo: (DataCivil, DataCivil),
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(String, Instalacao, TelaAtual)> {
    let (unidade, inst, _, tela) =
        consultar_estatisticas_via(sessao, unidade_esperada, periodo, None, colheita, envio)?;
    Ok((unidade, inst, tela))
}

fn ler_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    data: DataCivil,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<(String, Vec<ProcessoDoAcervo>)> {
    let (unidade, inst, resultado) =
        consultar_via(sessao, unidade_esperada, (data, data), colheita, envio)?;
    let (total, url) = total_do_resultado(&resultado.html, &inst)?;
    let Some(url) = url else {
        return Ok((unidade, Vec::new()));
    };
    let mut tela = get(envio, sessao, url)?;
    let mut processos = Vec::new();
    let mut indice = 0;
    loop {
        let pagina = detalhe(&tela.html)?;
        conferir_pagina(&pagina, total, processos.len(), indice == 0)?;
        processos.extend(pagina.processos);
        if processos.len() == total {
            return Ok((unidade, processos));
        }
        indice += 1;
        let submissao = formulario_da_pagina(&inst, &tela_servida(&tela)?, &unidade, indice)?;
        tela = post(envio, sessao, submissao)?;
    }
}

pub(crate) fn listar(
    unidade: Option<&str>,
    json_mode: bool,
    data: DataCivil,
    destino: Option<&std::path::Path>,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let mut envio = EnvioContado::novo(EnvioHttps);
    // Não envolver em relogin que recomeçaria os POSTs de paginação.
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let (unidade, processos) = ler_via(&sessao, unidade, data, &colheita, &mut envio)?;
    super::publicar(
        &unidade,
        data,
        &processos,
        envio.pedidos.total(),
        json_mode,
        destino,
    )
}

#[test]
fn menu_exige_link_unico_assinado_da_instalacao() {
    use crate::formulario_web::tests::{HASH_TELA, instalacao};
    let inst = instalacao();
    let link = format!(
        "<a href='controlador.php?acao=gerar_estatisticas_unidade&amp;infra_hash={HASH_TELA}'>Estatísticas</a>"
    );
    assert!(link_do_menu(&inst, &HtmlServido::de_teste(&link)).is_ok());
    for html in [
        String::new(),
        format!("{link}{link}"),
        link.replace("controlador.php?", "https://fora.example/controlador.php?"),
        link.replace(HASH_TELA, "x"),
    ] {
        assert!(link_do_menu(&inst, &HtmlServido::de_teste(&html)).is_err());
    }
}

#[cfg(test)]
mod replay;
