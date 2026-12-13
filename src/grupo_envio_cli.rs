//! Leitura de grupos de envio por identidade publicada na unidade atual.
//! Forma de tela: Todos @caabe699, `src/todos/grupos_envio.py`; PEN1 4.0.12.
//! Página observada; paginação Infra ainda é hipótese para grupos.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::TelaDoControle;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioContado, EnvioDoControle, EnvioHttps};
use crate::{Cli, configuracao, transporte, unidade_lupa};
use serde::Serialize;
use std::collections::HashSet;

mod alterar;
mod alterar_leitura;
mod consulta_direta;
mod criar;
mod excluir;
mod paginacao;
mod reuso;
mod todas;
use reuso::{abrir_lista_com_colheita, abrir_lista_com_controle};

#[derive(Debug, clap::Subcommand)]
pub(crate) enum Acao {
    /// Lista grupos da unidade.
    Listar {
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        pagina: Option<u32>,
        /// Lê todas as páginas publicadas até o fim e restaura a página inicial
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
    /// Consulta o grupo pelo ID publicado.
    Obter { id: String },
    /// Prepara alteração; --confirmar (ou --confirmar-previa) grava e valida por releitura.
    Alterar {
        id: String,
        #[arg(long)]
        nome: Option<String>,
        #[arg(long)]
        descricao: Option<String>,
        /// Substitui a lista completa de membros; pode ser repetida.
        #[arg(long = "membro", conflicts_with_all = ["adicionar", "remover"])]
        membros: Vec<String>,
        #[arg(long = "remover")]
        remover: Vec<String>,
        #[arg(long = "adicionar")]
        adicionar: Vec<String>,
        /// JSON da prévia efetivamente aprovada.
        #[arg(long, conflicts_with = "confirmar")]
        confirmar_previa: Option<std::path::PathBuf>,
        #[arg(long, conflicts_with = "confirmar_previa")]
        confirmar: bool,
    },
    /// Exclui grupo após prévia e confirmação, validando por releitura.
    Excluir {
        id: String,
        #[arg(long, conflicts_with = "confirmar")]
        confirmar_previa: Option<std::path::PathBuf>,
        #[arg(long, conflicts_with = "confirmar_previa")]
        confirmar: bool,
    },
    /// Prepara a criação de um grupo; --confirmar grava e valida por releitura.
    Criar {
        #[arg(long)]
        nome: String,
        #[arg(long, default_value = "")]
        descricao: String,
        /// Unidade a incluir; pode ser repetida.
        #[arg(long = "membro")]
        membros: Vec<String>,
        #[arg(long)]
        confirmar: bool,
    },
}

#[derive(Debug, clap::Args)]
pub(crate) struct GrupoEnvio {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("{self:?}")]
enum ErroGrupo {
    ListaInesperada,
    ListaIncompleta,
    IdentidadeAmbigua,
    GrupoNaoEncontradoNaPagina,
    PaginaNaoOferecida,
    ConsultaNaoOferecida,
    ConsultaInesperada,
    UnidadeInesperada,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Item {
    id: String,
    nome: String,
    descricao: String,
}

// URLs assinadas não aparecem na saída, nem em Debug.
struct Linha {
    item: Item,
    consulta: Vec<String>,
    alteracao: Vec<String>,
    exclusao: Vec<String>,
    exclusao_inline: Vec<(String, String)>,
}

#[derive(Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Membro {
    pub(crate) id: String,
    pub(crate) nome: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Grupo {
    pub(crate) id: String,
    pub(crate) nome: String,
    pub(crate) descricao: String,
    pub(crate) unidades: Vec<Membro>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ler_pagina(html: &HtmlServido) -> Result<(crate::legenda::Legenda, Vec<Linha>), ErroGrupo> {
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoUnidadeLista").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroGrupo::ListaInesperada);
    };
    if form.nome() != "form" {
        return Err(ErroGrupo::ListaInesperada);
    }
    let paginada = crate::paginacao_controle::controles_de_paginacao(html);
    let tabelas: Vec<_> = form
        .elementos("table")
        .filter(|t| t.elementos("th").any(|th| texto(th) == "Nome"))
        .collect();
    // Forma de vazio observada em outras listagens Infra (Todos @caabe699,
    // sei/menu.py). Para grupos, ainda é hipótese: exigir o formulário próprio.
    if tabelas.is_empty() && !paginada {
        let areas: Vec<_> = form
            .elementos("div")
            .filter(|n| n.atributo("id") == Some("divInfraAreaTabela"))
            .collect();
        if let [area] = areas.as_slice()
            && area.elementos("table").next().is_none()
        {
            let aviso = texto(*area);
            let contadores: Vec<_> = form
                .elementos("input")
                .filter(|n| n.atributo("name") == Some("hdnInfraNroItens"))
                .map(|n| n.atributo("value"))
                .collect();
            if (aviso == "Nenhum registro encontrado."
                && (contadores.is_empty() || contadores == [Some("0")]))
                || (aviso.is_empty() && contadores == [Some("0")])
            {
                return Ok((
                    crate::legenda::Legenda {
                        total: 0,
                        faixa: None,
                    },
                    Vec::new(),
                ));
            }
        }
    }
    let [tabela] = tabelas.as_slice() else {
        return Err(ErroGrupo::ListaInesperada);
    };
    let legendas: Vec<_> = tabela.elementos("caption").collect();
    let [legenda] = legendas.as_slice() else {
        return Err(ErroGrupo::ListaInesperada);
    };
    let contagem =
        crate::legenda::ler_legenda(&texto(*legenda)).map_err(|_| ErroGrupo::ListaInesperada)?;
    let linhas = ler_linhas(*tabela)?;
    let completa = match &contagem.faixa {
        Some(f) => {
            f.inicio > 0
                && f.inicio <= f.fim
                && f.fim <= contagem.total
                && linhas.len() == f.fim - f.inicio + 1
        }
        None => !paginada && linhas.len() == contagem.total,
    };
    if !completa {
        return Err(ErroGrupo::ListaIncompleta);
    }
    Ok((contagem, linhas))
}

#[cfg(test)]
fn ler_lista(html: &HtmlServido) -> Result<Vec<Linha>, ErroGrupo> {
    let (legenda, linhas) = ler_pagina(html)?;
    if linhas.len() != legenda.total {
        return Err(ErroGrupo::ListaIncompleta);
    }
    Ok(linhas)
}

fn ler_linhas(tabela: Elemento<'_>) -> Result<Vec<Linha>, ErroGrupo> {
    let mut colunas = None;
    let mut linhas = Vec::new();
    let mut ids = HashSet::new();
    for tr in tabela.elementos("tr") {
        let th: Vec<_> = tr
            .filhos()
            .filter(|n| n.nome() == "th")
            .map(texto)
            .collect();
        if !th.is_empty() {
            if colunas.is_some() {
                return Err(ErroGrupo::ListaInesperada);
            }
            colunas = Some(th);
            continue;
        }
        let td: Vec<_> = tr.filhos().filter(|n| n.nome() == "td").collect();
        if td.is_empty() {
            continue;
        }
        let headers = colunas.as_ref().ok_or(ErroGrupo::ListaInesperada)?;
        if td.len() != headers.len() {
            return Err(ErroGrupo::ListaInesperada);
        }
        let celula = |nome: &str| -> Result<String, ErroGrupo> {
            let achados: Vec<_> = headers
                .iter()
                .zip(&td)
                .filter(|(h, _)| h.as_str() == nome)
                .collect();
            match achados.as_slice() {
                [(_, no)] => Ok(texto(**no)),
                _ => Err(ErroGrupo::ListaInesperada),
            }
        };
        let checkboxes: Vec<_> = tr
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"))
            .collect();
        let [checkbox] = checkboxes.as_slice() else {
            return Err(ErroGrupo::ListaInesperada);
        };
        let id = checkbox
            .atributo("value")
            .filter(|id| !id.is_empty())
            .ok_or(ErroGrupo::ListaInesperada)?
            .to_owned();
        if !ids.insert(id.clone()) {
            return Err(ErroGrupo::IdentidadeAmbigua);
        }
        let nome = celula("Nome")?;
        if nome.is_empty() {
            return Err(ErroGrupo::ListaInesperada);
        }
        let descricao = if headers.iter().any(|h| h == "Descrição") {
            celula("Descrição")?
        } else {
            String::new()
        };
        let consulta = tr
            .elementos("a")
            .filter_map(|a| a.atributo("href"))
            .filter(|href| menciona_acao(href, AcaoDoSei::GrupoUnidadeConsultar))
            .map(str::to_owned)
            .collect();
        let alteracao = tr
            .elementos("a")
            .filter_map(|a| a.atributo("href"))
            .filter(|href| menciona_acao(href, AcaoDoSei::GrupoUnidadeAlterar))
            .map(str::to_owned)
            .collect();
        let exclusao = tr
            .elementos("a")
            .filter_map(|a| a.atributo("href"))
            .filter(|href| menciona_acao(href, AcaoDoSei::GrupoUnidadeExcluir))
            .map(str::to_owned)
            .collect();
        let exclusao_inline = tr
            .elementos("a")
            .filter_map(|a| {
                let onclick = a.atributo("onclick")?;
                onclick.contains("acaoExcluir").then(|| {
                    (
                        a.atributo("href").unwrap_or_default().to_owned(),
                        onclick.to_owned(),
                    )
                })
            })
            .collect();
        linhas.push(Linha {
            item: Item {
                id,
                nome,
                descricao,
            },
            consulta,
            alteracao,
            exclusao,
            exclusao_inline,
        });
    }
    if colunas.is_none() {
        return Err(ErroGrupo::ListaInesperada);
    }
    Ok(linhas)
}

fn consulta_da_linha(linha: &Linha, url: &str, origem: &str) -> anyhow::Result<String> {
    let [href] = linha.consulta.as_slice() else {
        return Err(ErroGrupo::ConsultaNaoOferecida.into());
    };
    let (_, query) = href.split_once('?').ok_or(ErroGrupo::ConsultaInesperada)?;
    let query = ConsultaDoControlador::ler(query)?;
    if query.unico("id_grupo_unidade")? != linha.item.id {
        return Err(ErroGrupo::ConsultaInesperada.into());
    }
    Ok(unidade_lupa::destino_de_candidatos(
        vec![href.clone()],
        url,
        origem,
        AcaoDoSei::GrupoUnidadeConsultar,
    )?)
}

fn ler_grupo(html: &HtmlServido, id: &str) -> Result<Grupo, ErroGrupo> {
    let dom = arvore(html);
    let forms: Vec<_> = dom.com_id("frmGrupoCadastro").collect();
    let [form] = forms.as_slice() else {
        return Err(ErroGrupo::ConsultaInesperada);
    };
    if form.nome() != "form" {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    let campo = |tag, nome| {
        let achados: Vec<_> = form
            .elementos(tag)
            .filter(|n| n.atributo("name") == Some(nome))
            .collect();
        match achados.as_slice() {
            [no] => Ok(*no),
            _ => Err(ErroGrupo::ConsultaInesperada),
        }
    };
    if campo("input", "hdnIdGrupoUnidade")?.atributo("value") != Some(id) {
        return Err(ErroGrupo::ConsultaInesperada);
    }
    let nome = campo("input", "txtNome")?
        .atributo("value")
        .filter(|n| !n.trim().is_empty())
        .ok_or(ErroGrupo::ConsultaInesperada)?
        .to_owned();
    let descricao = texto(campo("textarea", "txaDescricao")?);
    campo("input", "hdnUnidades")?;
    let select = campo("select", "selUnidades")?;
    let mut unidades = Vec::new();
    let mut ids = HashSet::new();
    for opcao in select.elementos("option") {
        let id = opcao
            .atributo("value")
            .ok_or(ErroGrupo::ConsultaInesperada)?;
        if id.is_empty() {
            continue;
        }
        let nome = texto(opcao);
        if nome.is_empty() || !ids.insert(id) {
            return Err(ErroGrupo::IdentidadeAmbigua);
        }
        unidades.push(Membro {
            id: id.to_owned(),
            nome,
        });
    }
    Ok(Grupo {
        id: id.to_owned(),
        nome,
        descricao,
        unidades,
    })
}

// Janela derivada do Controle pode omitir a barra; se publicar, deve
// confirmar a unidade, inclusive no par móvel/desktop já reconhecido.
fn conferir_unidade_publicada(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    let dom = arvore(html);
    if !crate::controle_contexto::unidade_publicada_compativel(&dom, unidade)? {
        return Err(ErroGrupo::UnidadeInesperada.into());
    }
    Ok(())
}

fn listar_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    pagina: Option<u32>,
    todas: bool,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(TelaDoControle),
) -> anyhow::Result<(String, String, crate::legenda::Legenda, Vec<Linha>)> {
    let (unidade, instalacao, tela) =
        abrir_lista_com_controle(sessao, unidade_esperada, colheita, envio, receber_controle)?;
    let (url, legenda, linhas) = paginacao::ler_observada_com_alcance(
        tela,
        sessao,
        &instalacao,
        &unidade,
        pagina,
        todas,
        envio,
    )?;
    consulta_direta::colher_ofertas(&linhas, &url, sessao.origem(), colheita);
    Ok((unidade, url, legenda, linhas))
}

fn listar_todas_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(TelaDoControle),
) -> anyhow::Result<(String, crate::legenda::Legenda, Vec<Linha>)> {
    let (unidade, instalacao, tela) =
        abrir_lista_com_controle(sessao, unidade_esperada, colheita, envio, receber_controle)?;
    let completo =
        todas::ler_catalogo_completo(&instalacao, sessao, &unidade, tela, colheita, envio)?;
    let legenda = crate::legenda::Legenda {
        total: completo.legenda.total,
        faixa: completo.faixa_observada,
    };
    Ok((unidade, legenda, completo.linhas))
}

/// Consulta tipada pelo link publicado no catálogo (inclusive além da primeira página).
pub(crate) fn obter_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    id: &str,
    colheita: &Colheita<'_>,
    envio: &mut V,
    receber_controle: impl FnOnce(TelaDoControle),
) -> anyhow::Result<(String, Grupo)> {
    if let Some(resultado) =
        consulta_direta::tentar_obter(sessao, unidade_esperada, id, colheita, envio)?
    {
        return Ok(resultado);
    }
    let (unidade, instalacao, tela) =
        abrir_lista_com_controle(sessao, unidade_esperada, colheita, envio, receber_controle)?;
    let (pagina, linhas, pos) =
        todas::localizar_na_lista(&instalacao, sessao, &unidade, tela, id, colheita, envio)?;
    let grupo = obter_da_lista(sessao, &unidade, &pagina.url, &linhas[pos..=pos], id, envio)?;
    Ok((unidade, grupo))
}

fn obter_da_lista<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade: &str,
    url: &str,
    linhas: &[Linha],
    id: &str,
    envio: &mut V,
) -> anyhow::Result<Grupo> {
    let linha = linhas
        .iter()
        .find(|l| l.item.id == id)
        .ok_or(ErroGrupo::GrupoNaoEncontradoNaPagina)?;
    let consulta = consulta_da_linha(linha, url, sessao.origem())?;
    let cookie = sessao.cookie().valor()?;
    let html = transporte::decodificar_resposta(envio.get(&consulta, cookie)?)?;
    conferir_unidade_publicada(&html, unidade)?;
    Ok(ler_grupo(&html, id)?)
}

fn ler_via<V: EnvioDoControle>(
    sessao: &ReferenciasDaSessao,
    unidade_esperada: Option<&str>,
    acao: &Acao,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> anyhow::Result<serde_json::Value> {
    match acao {
        Acao::Listar { pagina, todas } => {
            let (unidade, _, legenda, linhas) = listar_via(
                sessao,
                unidade_esperada,
                *pagina,
                *todas,
                colheita,
                envio,
                drop,
            )?;
            let itens: Vec<_> = linhas.into_iter().map(|linha| linha.item).collect();
            Ok(paginacao::saida(unidade, legenda, itens))
        }
        Acao::Obter { id } => {
            let (unidade, grupo) = obter_via(sessao, unidade_esperada, id, colheita, envio, drop)?;
            Ok(serde_json::json!({"unidade": unidade, "origem": "web", "grupo": grupo}))
        }
        Acao::Alterar {
            id,
            nome,
            descricao,
            membros,
            remover,
            adicionar,
            confirmar_previa,
            confirmar,
        } => {
            let aprovado = confirmar_previa
                .as_deref()
                .map(alterar::ler_previa)
                .transpose()?;
            Ok(serde_json::to_value(alterar::alterar_via(
                sessao,
                unidade_esperada,
                colheita,
                id,
                &alterar::Pedido {
                    nome: nome.as_deref(),
                    descricao: descricao.as_deref(),
                    membros: (!membros.is_empty()).then_some(membros.as_slice()),
                    remover,
                    adicionar,
                },
                aprovado.as_ref(),
                *confirmar,
                envio,
            )?)?)
        }
        Acao::Excluir {
            id,
            confirmar_previa,
            confirmar,
        } => {
            let aprovado = confirmar_previa
                .as_deref()
                .map(excluir::ler_previa)
                .transpose()?;
            Ok(serde_json::to_value(excluir::excluir_via(
                sessao,
                unidade_esperada,
                colheita,
                id,
                aprovado.as_ref(),
                *confirmar,
                envio,
            )?)?)
        }
        Acao::Criar {
            nome,
            descricao,
            membros,
            confirmar,
        } => Ok(serde_json::to_value(criar::criar_via(
            sessao,
            unidade_esperada,
            colheita,
            &criar::Pedido {
                nome,
                descricao,
                unidades: membros,
                confirmar: *confirmar,
            },
            envio,
        )?)?),
    }
}

pub(crate) fn executar(cli: &Cli, grupo: &GrupoEnvio) -> anyhow::Result<()> {
    let arquivos = configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let mut envio = EnvioContado::novo(EnvioHttps);
    let mut valor = ler_via(
        &sessao,
        cli.unidade.as_deref(),
        &grupo.acao,
        &colheita,
        &mut envio,
    )?;
    if matches!(grupo.acao, Acao::Listar { .. } | Acao::Obter { .. })
        && let Some(objeto) = valor.as_object_mut()
    {
        objeto.insert(
            "requisicoes".to_owned(),
            serde_json::json!(envio.pedidos.total()),
        );
    }
    println!("{}", serde_json::to_string_pretty(&valor)?);
    Ok(())
}

#[cfg(test)]
mod tests;
