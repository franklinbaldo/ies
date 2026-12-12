//! Ações via formulário `frmMarcadorLista` e leitura do catálogo com filtro S/N.
use super::{filtro_sn, url_publicada};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao_com_action,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::marcadores_unidade::{self, ErroCatalogo, Estado, Lista};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use anyhow::{Context, ensure};
use regex::Regex;

pub(super) fn ler_catalogo_atual(
    html: &HtmlServido,
) -> Result<(Lista, Option<Estado>), ErroCatalogo> {
    match marcadores_unidade::ler(html) {
        Ok(lista) => Ok((lista, None)),
        Err(ErroCatalogo::FiltroPersistente) => {
            let estado = filtro_sn::valor(html)?.ok_or(ErroCatalogo::FiltroPersistente)?;
            match marcadores_unidade::ler_para_listagem(html, estado) {
                Ok(selecao) => Ok((
                    Lista {
                        total_declarado: selecao.total_declarado,
                        faixa_observada: selecao.faixa_observada,
                        itens: selecao.itens,
                    },
                    Some(estado),
                )),
                Err(ErroCatalogo::TabelaAusenteOuAmbigua) if inativo_vazio_get(html, estado) => {
                    Ok((
                        Lista {
                            total_declarado: 0,
                            faixa_observada: None,
                            itens: Vec::new(),
                        },
                        Some(estado),
                    ))
                }
                Err(erro) => Err(erro),
            }
        }
        Err(outro) => Err(outro),
    }
}

fn inativo_vazio_get(html: &HtmlServido, estado: Estado) -> bool {
    if estado != Estado::Inativo {
        return false;
    }
    let dom = arvore(html);
    let Ok(form) = localizar_formulario(&dom, "frmMarcadorLista") else {
        return false;
    };
    let zero_itens = form.elementos("input").any(|e| {
        e.atributo("name") == Some("hdnInfraNroItens") && e.atributo("value") == Some("0")
    });
    let sem_tabela = form
        .com_id("divInfraAreaTabela")
        .next()
        .is_some_and(|area| area.elementos("table").next().is_none());
    zero_itens && sem_tabela
}

pub(super) fn trocar_vista(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url_lista: &str,
    html: &HtmlServido,
    mime: &str,
    destino: Estado,
) -> anyhow::Result<(HtmlServido, String, Lista)> {
    let codificacao =
        crate::pagina_do_controle::codificacao_da_tela(mime).context("CharsetNaoSuportado")?;
    let tela = TelaServida {
        url: url_lista,
        html,
        codificacao,
    };
    let submissao = filtro_sn::derivar(instalacao, &tela, unidade, destino)?;
    let (nova_html, nova_mime) = filtro_sn::enviar_com_mime(submissao, sessao)?;
    filtro_sn::conferir(&nova_html, unidade, destino)?;
    let selecao = marcadores_unidade::ler_para_listagem(&nova_html, destino)?;
    Ok((
        nova_html,
        nova_mime,
        Lista {
            total_declarado: selecao.total_declarado,
            faixa_observada: selecao.faixa_observada,
            itens: selecao.itens,
        },
    ))
}

pub(super) fn restaurar_se_trocado(
    sessao: &ReferenciasDaSessao,
    instalacao: &Instalacao,
    unidade: &str,
    url_lista: &str,
    atual: (&HtmlServido, &str),
    destino: Estado,
) -> anyhow::Result<(HtmlServido, String)> {
    let codificacao =
        crate::pagina_do_controle::codificacao_da_tela(atual.1).context("CharsetNaoSuportado")?;
    let tela = TelaServida {
        url: url_lista,
        html: atual.0,
        codificacao,
    };
    let submissao = filtro_sn::derivar(instalacao, &tela, unidade, destino)?;
    let (nova_html, nova_mime) = filtro_sn::enviar_com_mime(submissao, sessao)?;
    filtro_sn::conferir(&nova_html, unidade, destino)?;
    Ok((nova_html, nova_mime))
}

pub(super) fn derivar_acao_da_lista(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    unidade: &str,
    id: &str,
    acao: AcaoDoSei,
    fn_js: &str,
) -> anyhow::Result<SubmissaoDerivada> {
    let dom = arvore(tela.html);
    let _ = localizar_formulario(&dom, "frmMarcadorLista")?;
    let mut ofertas = dom
        .elementos("a")
        .filter_map(|e| e.atributo("onclick"))
        .filter(|onclick| onclick.starts_with(&format!("{fn_js}('{id}',")));
    ensure!(ofertas.next().is_some(), "AcaoNaoOferecidaNaLinha");
    ensure!(ofertas.next().is_none(), "AcaoAmbiguaNaLinha");

    let padrao = format!(
        r"function\s+{}\s*\([^)]*\)\s*\{{[^}}]*document\.getElementById\('hdnInfraItemId'\)\.value\s*=\s*[^;]+;\s*document\.getElementById\('frmMarcadorLista'\)\.action\s*=\s*['\x22]([^'\x22]+)['\x22];\s*document\.getElementById\('frmMarcadorLista'\)\.submit\(\);\s*\}}",
        regex::escape(fn_js)
    );
    let script = Regex::new(&padrao)?;
    let mut acoes = Vec::new();
    for no in dom.elementos("script") {
        for captura in script.captures_iter(&no.texto()) {
            acoes.push(captura[1].replace("&amp;", "&"));
        }
    }
    let [acao_url] = acoes.as_slice() else {
        anyhow::bail!("AcaoJsNaoUnica");
    };
    let _ = url_publicada(&acao_url, tela.url, instalacao, acao)?;

    let operacao = OperacaoDeFormulario {
        acao,
        formulario: "frmMarcadorLista",
        envio: EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &["hdnInfraItemId", "hdnMarcadoresFiltro"],
        campos_ocultos_reescritos: &["hdnInfraItemId"],
        campos_usuario: &[],
        resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
        efeito: EfeitoAvaliado::AlteraCadastroDeMarcadoresDaUnidade,
    };
    derivar_submissao_com_action(
        &operacao,
        instalacao,
        tela,
        Some(unidade),
        &[("hdnInfraItemId", id)],
        Some(&acao_url),
    )
    .map_err(Into::into)
}
