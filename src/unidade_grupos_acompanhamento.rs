//! Grupos de Acompanhamento Especial publicados na unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::{Colheita, compativel_com_unidade};
use crate::consulta_do_controlador::id_decimal;
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::{TelaDoControle, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

#[path = "unidade_grupos_acompanhamento/criacao.rs"]
mod criacao;
#[path = "unidade_grupos_acompanhamento/exclusao.rs"]
mod exclusao;
#[path = "unidade_grupos_acompanhamento/paginacao.rs"]
mod paginacao;
pub(crate) use criacao::{GrupoAcompanhamento, criar};
use paginacao::{abrir_catalogo_alcance, abrir_catalogo_completo, reler_catalogo_completo};

const LISTAR_ACOMPANHAMENTOS: AcaoDoSei = AcaoDoSei::AcompanhamentoListar;
const LISTAR_GRUPOS: AcaoDoSei = AcaoDoSei::GrupoAcompanhamentoListar;
const FORMULARIO: &str = "frmGrupoAcompanhamentoLista";

#[derive(Serialize)]
struct Grupo {
    id: String,
    nome: String,
    #[serde(skip)]
    alteracoes: Vec<String>,
    #[serde(skip)]
    exclusoes: Vec<(String, String)>,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina_atual: Option<usize>,
    itens: Vec<Grupo>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Grupo>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO)?;
    let mut tabelas = form
        .elementos("table")
        .filter(|tabela| tabela.atributo("summary") == Some("Tabela de Grupos de Acompanhamento."));
    let Some(tabela) = tabelas.next() else {
        let mut areas = form.com_id("divInfraAreaTabela");
        let area = areas
            .next()
            .context("Área de grupos de acompanhamento ausente")?;
        let mut contadores = form.com_id("hdnInfraNroItens");
        let zero = contadores.next().is_some_and(|no| {
            no.nome() == "input"
                && no.atributo("name") == Some("hdnInfraNroItens")
                && no.atributo("type") == Some("hidden")
                && no.atributo("value") == Some("0")
        });
        ensure!(
            zero && contadores.next().is_none()
                && area.nome() == "div"
                && areas.next().is_none()
                && area.filhos().next().is_none()
                && texto(area).is_empty()
                && form.elementos("table").next().is_none()
                && !crate::paginacao_controle::controles_de_paginacao(html),
            "Catálogo sem indicação válida de zero grupos"
        );
        return Ok((
            Legenda {
                total: 0,
                faixa: None,
            },
            Vec::new(),
        ));
    };
    ensure!(
        tabelas.next().is_none(),
        "Tabela de grupos de acompanhamento ambígua"
    );
    let mut captions = tabela.elementos("caption");
    let caption = texto(
        captions
            .next()
            .context("Legenda de grupos de acompanhamento ausente")?,
    );
    ensure!(
        captions.next().is_none() && caption.starts_with("Lista de Grupos de Acompanhamento ("),
        "Legenda de grupos de acompanhamento inesperada"
    );
    let legenda = ler_legenda(&caption)?;
    let mut linhas = tabela.elementos("tr");
    let cabe = linhas
        .next()
        .context("Cabeçalho de grupos de acompanhamento ausente")?;
    ensure!(
        cabe.filhos().map(|no| (no.nome(), texto(no))).eq([
            ("th", String::new()),
            ("th", "Nome".into()),
            ("th", "Ações".into()),
        ]),
        "Colunas de grupos de acompanhamento inesperadas"
    );
    let mut ids = HashSet::new();
    let mut itens = Vec::new();
    for linha in linhas {
        let celulas: Vec<_> = linha.filhos().collect();
        let [selecao, nome, acoes] = celulas.as_slice() else {
            anyhow::bail!("Linha de grupo de acompanhamento incompleta");
        };
        ensure!(
            celulas.iter().all(|no| no.nome() == "td"),
            "Células de grupo de acompanhamento inesperadas"
        );
        let mut caixas = selecao
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"));
        let id = caixas
            .next()
            .and_then(|n| n.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade de grupo de acompanhamento ausente")?;
        ensure!(
            caixas.next().is_none() && ids.insert(id),
            "Identidade de grupo de acompanhamento ambígua"
        );
        let nome = texto(*nome);
        ensure!(!nome.is_empty(), "Nome do grupo de acompanhamento ausente");
        itens.push(Grupo {
            id: id.to_owned(),
            nome,
            alteracoes: acoes
                .elementos("a")
                .filter_map(|no| no.atributo("href"))
                .filter(|href| {
                    crate::consulta_do_controlador::menciona_acao(
                        href,
                        AcaoDoSei::GrupoAcompanhamentoAlterar,
                    )
                })
                .map(str::to_owned)
                .collect(),
            exclusoes: acoes
                .elementos("a")
                .filter_map(|a| {
                    let chamada = a.atributo("onclick")?.trim();
                    chamada.starts_with("acaoExcluir(").then(|| {
                        (
                            a.atributo("href").unwrap_or_default().to_owned(),
                            chamada.to_owned(),
                        )
                    })
                })
                .collect(),
        });
    }
    let quantidade = match &legenda.faixa {
        Some(faixa)
            if faixa.inicio > 0 && faixa.fim >= faixa.inicio && faixa.fim <= legenda.total =>
        {
            faixa.fim - faixa.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de grupos de acompanhamento inválida"),
        None => legenda.total,
    };
    ensure!(
        itens.len() == quantidade,
        "Contagem de grupos de acompanhamento divergente"
    );
    Ok((legenda, itens))
}

fn conferir_unidade(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(html), unidade)?,
        "Unidade inesperada"
    );
    Ok(())
}

pub(crate) fn link_de_grupos_na_lista(
    instalacao: &Instalacao,
    url_lista: &str,
    html: &HtmlServido,
    unidade: &str,
) -> anyhow::Result<String> {
    conferir_unidade(html, unidade)?;
    Ok(crate::unidade_lupa::destino_do_botao(
        html,
        url_lista,
        &instalacao.url_base(),
        "btnGrupoAcompanhamentoListar",
        LISTAR_GRUPOS,
    )?)
}

struct Catalogo {
    instalacao: Instalacao,
    url_lista: Option<String>,
    url: String,
    html: HtmlServido,
    mime: String,
    lista: Lista,
    paginas: Vec<crate::visao_do_controle::TelaAtual>,
    pagina_do_item: Vec<usize>,
}

fn montar_catalogo(
    tela: TelaDoControle,
    url_lista: Option<String>,
    unidade: String,
    colheita: &Colheita<'_>,
) -> anyhow::Result<Catalogo> {
    conferir_unidade(&tela.html, &unidade)?;
    let (legenda, itens) = ler_pagina(&tela.html)?;
    if escopo_dos_grupos(&tela, &unidade).is_some() {
        colheita.guardar_menu_contextual(LISTAR_GRUPOS, &tela.url, &unidade);
    }
    let n = itens.len();
    let pagina = crate::visao_do_controle::TelaAtual {
        url: tela.url.clone(),
        mime: tela.mime.clone(),
        html: tela.html.clone(),
    };
    let lista = Lista {
        unidade,
        total_declarado: legenda.total,
        faixa_observada: legenda.faixa,
        pagina_atual: None,
        itens,
    };
    Ok(Catalogo {
        instalacao: tela.instalacao,
        url_lista,
        url: tela.url,
        html: tela.html,
        mime: tela.mime,
        lista,
        paginas: vec![pagina],
        pagina_do_item: vec![0; n],
    })
}

fn abrir_catalogo<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    if let Some(catalogo) =
        tentar_catalogo_guardado(origem, cookie, unidade_pedida, colheita, &mut get)?
    {
        return Ok(catalogo);
    }
    let contexto = id_decimal(url_controle, "infra_sistema")
        .ok()
        .zip(id_decimal(url_controle, "infra_unidade_atual").ok());
    let lista_guardada = colheita.tentar_lista(
        LISTAR_ACOMPANHAMENTOS,
        unidade_pedida,
        |url| {
            let contexto_confere = contexto
                .is_some_and(|(sistema, unidade)| compativel_com_unidade(url, sistema, unidade));
            if !contexto_confere
                || !crate::unidade_lupa::url_publicada_autorizada(
                    url,
                    origem,
                    LISTAR_ACOMPANHAMENTOS,
                )
            {
                return Ok(None);
            }
            let instalacao =
                Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
            let resposta = get(url, cookie.valor()?)?;
            let (html, _) =
                crate::transporte::envio_post::decodificar_tela_get(&instalacao, url, resposta)?;
            Ok(Some((instalacao, url.to_owned(), html)))
        },
        |oferta, unidade| {
            let (instalacao, url_lista, html) = oferta?;
            let url = link_de_grupos_na_lista(&instalacao, &url_lista, &html, unidade).ok()?;
            let (sistema, unidade_id) = contexto?;
            compativel_com_unidade(&url, sistema, unidade_id)
                .then_some((instalacao, url_lista, url))
        },
    )?;
    if let Some((unidade, (instalacao, url_lista, url))) = lista_guardada {
        return ler_catalogo(
            instalacao,
            url_lista,
            url,
            unidade,
            cookie.valor()?,
            colheita,
            get,
        );
    }
    abrir_catalogo_pelo_controle(url_controle, origem, cookie, unidade_pedida, colheita, get)
}

fn abrir_catalogo_pelo_controle<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_pedida.is_none_or(|u| u == unidade),
        "Unidade inesperada"
    );
    colheita.colher(&controle.html, Some(&controle.mime));
    let url_lista = crate::unidade_lupa::destino(
        &controle.html,
        &controle.url,
        origem,
        LISTAR_ACOMPANHAMENTOS,
    )?;
    catalogo_da_lista(
        controle.instalacao,
        url_lista,
        unidade,
        cookie.valor()?,
        colheita,
        get,
    )
}

fn catalogo_da_lista<R: Read>(
    instalacao: Instalacao,
    url_lista: String,
    unidade: String,
    cookie: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    let acompanhamentos = transporte::decodificar_resposta(get(&url_lista, cookie)?)?;
    let url = link_de_grupos_na_lista(&instalacao, &url_lista, &acompanhamentos, &unidade)?;
    ler_catalogo(instalacao, url_lista, url, unidade, cookie, colheita, get)
}

fn ler_catalogo<R: Read>(
    instalacao: Instalacao,
    url_lista: String,
    url: String,
    unidade: String,
    cookie: &str,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    let resposta = get(&url, cookie)?;
    let (html, mime) =
        crate::transporte::envio_post::decodificar_tela_get(&instalacao, &url, resposta)?;
    montar_catalogo(
        TelaDoControle {
            instalacao,
            url,
            html,
            mime,
        },
        Some(url_lista),
        unidade,
        colheita,
    )
}

/// Reabre diretamente a lista de grupos já publicada e visitada nesta
/// operação. A oferta vem do catálogo validado na mesma sessão/unidade; a
/// tela ainda é fresca e precisa confirmar novamente formulário e escopo.
fn tentar_catalogo_da_oferta<R: Read>(
    antes: &Catalogo,
    origem: &str,
    cookie: &CookieDaSessao,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> Result<Option<Catalogo>, FalhaTransporte> {
    if !crate::unidade_lupa::url_publicada_autorizada(&antes.url, origem, LISTAR_GRUPOS) {
        return Ok(None);
    }
    let tela = match get(&antes.url, cookie.valor()?) {
        Ok(resposta) => {
            let instalacao = antes.instalacao.clone();
            let (html, mime) = crate::transporte::envio_post::decodificar_tela_get(
                &instalacao,
                &antes.url,
                resposta,
            )?;
            TelaDoControle {
                instalacao,
                url: antes.url.clone(),
                html,
                mime,
            }
        }
        Err(erro) => {
            if matches!(erro.status_http().map(|r| r.status), Some(404 | 410)) {
                return Ok(None);
            }
            return Err(erro);
        }
    };
    if escopo_dos_grupos(&tela, &antes.lista.unidade).is_none() {
        return Ok(None);
    }
    Ok(montar_catalogo(
        tela,
        antes.url_lista.clone(),
        antes.lista.unidade.clone(),
        colheita,
    )
    .ok())
}

/// A leitura pós-escrita é independente. Reusa a URL direta já publicada no
/// catálogo, mas baixa uma tela nova e confirma ação, unidade e escopo.
fn reler_catalogo<R: Read>(
    antes: &Catalogo,
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    let unidade = &antes.lista.unidade;
    if let Some(catalogo) =
        tentar_catalogo_guardado(origem, cookie, Some(unidade), colheita, &mut get)?
    {
        return Ok(catalogo);
    }
    if antes.url_lista.is_some()
        && let Some(catalogo) =
            tentar_catalogo_da_oferta(antes, origem, cookie, colheita, &mut get)?
    {
        return Ok(catalogo);
    }
    if let Some(url_lista) = &antes.url_lista {
        return catalogo_da_lista(
            antes.instalacao.clone(),
            url_lista.clone(),
            unidade.clone(),
            cookie.valor()?,
            colheita,
            get,
        );
    }
    abrir_catalogo_pelo_controle(url_controle, origem, cookie, Some(unidade), colheita, get)
}

fn escopo_dos_grupos(tela: &TelaDoControle, unidade: &str) -> Option<()> {
    crate::bloco_cli::conferir_escopo_da_lista(tela, &tela.html, FORMULARIO, LISTAR_GRUPOS, unidade)
}

fn tentar_catalogo_guardado<R: Read>(
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Option<Catalogo>> {
    Ok(colheita
        .tentar_lista(
            LISTAR_GRUPOS,
            unidade_pedida,
            |url| {
                if !crate::unidade_lupa::url_publicada_autorizada(url, origem, LISTAR_GRUPOS) {
                    return Err(FalhaTransporte::UrlInvalida);
                }
                let instalacao =
                    Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
                let resposta = get(url, cookie.valor()?)?;
                let (html, mime) = crate::transporte::envio_post::decodificar_tela_get(
                    &instalacao,
                    url,
                    resposta,
                )?;
                Ok(TelaDoControle {
                    instalacao,
                    url: url.to_owned(),
                    html,
                    mime,
                })
            },
            |tela, unidade| {
                escopo_dos_grupos(&tela, unidade)?;
                montar_catalogo(tela, None, unidade.to_owned(), colheita).ok()
            },
        )?
        .map(|(_, catalogo)| catalogo))
}

#[cfg(test)]
fn ler_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    Ok(abrir_catalogo(url_controle, origem, cookie, unidade_pedida, colheita, get)?.lista)
}

pub(super) fn executar(
    unidade: Option<&str>,
    json: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = abrir_catalogo_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        pagina,
        todas,
        &mut crate::visao_do_controle::EnvioHttps,
    )?
    .lista;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        println!(
            "Grupos de acompanhamento em {}: {} na página de {} declarados.",
            lista.unidade,
            lista.itens.len(),
            lista.total_declarado
        );
        for item in lista.itens {
            println!("{} {}", item.id, item.nome);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "unidade_grupos_acompanhamento/acervo.rs"]
mod acervo;
