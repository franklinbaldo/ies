//! Leitura de uma lista de grupos de contatos publicada na unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::menciona_acao;
use crate::instalacao::Instalacao;
use crate::legenda::{ErroLegenda, Faixa, Legenda, ler_legenda};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use serde::Serialize;
use std::collections::HashSet;

#[cfg(test)]
mod acervo;
mod alteracao;
mod consulta;
mod criacao;
mod exclusao;
mod ofertas;
#[cfg(test)]
mod tests;
mod vazio;
mod web;
pub(crate) use consulta::{GrupoContato, obter};
pub(crate) use web::{link_para_indice, listar};

const ACAO: AcaoDoSei = AcaoDoSei::GrupoContatoListar;
const TITULO: &str = "Grupos de Contatos";
const FORM: &str = "frmGrupoContatoLista";
const TABELA: &str = "Tabela de Grupos de Contatos.";

#[derive(Clone, Serialize)]
struct Grupo {
    id: String,
    nome: String,
    #[serde(skip)]
    consulta: String,
}

#[derive(Serialize)]
struct Lista {
    total_declarado: usize,
    total_observado: usize,
    faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina_atual: Option<usize>,
    grupos: Vec<Grupo>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum ErroLista {
    TelaNaoReconhecida,
    Unidade(#[source] crate::erro_web::ErroCaixa),
    UnidadeDivergente,
    VazioNaoComprovado,
    TabelaNaoReconhecida,
    CabecalhoNaoReconhecido,
    Legenda(#[from] ErroLegenda),
    #[cfg_attr(not(test), expect(dead_code))]
    PaginacaoNaoSuportada,
    ContagemDivergente,
    LinhaNaoReconhecida,
    IdRepetido,
}

fn unico<'a>(mut itens: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let primeiro = itens.next()?;
    itens.next().is_none().then_some(primeiro)
}

fn oculto<'d>(form: Elemento<'d>, nome: &str) -> Option<&'d str> {
    unico(form.com_id(nome))
        .filter(|n| {
            n.nome() == "input"
                && n.atributo("type") == Some("hidden")
                && n.atributo("name") == Some(nome)
                && !n.presente("disabled")
        })?
        .atributo("value")
}

fn linha_por_id<'d>(form: Elemento<'d>, id: &str) -> Option<Elemento<'d>> {
    unico(form.elementos("tr").filter(|linha| {
        linha
            .elementos("input")
            .any(|e| e.atributo("type") == Some("checkbox") && e.atributo("value") == Some(id))
    }))
}

#[cfg(test)]
fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    unidade: &str,
    contexto: &web::Contexto<'_>,
) -> Result<Lista, ErroLista> {
    let dom = arvore(html);
    let form = unico(dom.com_id(FORM)).filter(|e| e.nome() == "form");
    if form.is_some_and(|form| {
        [
            "hdnInfraPaginaAtual",
            "divInfraAreaPaginacaoSuperior",
            "divInfraAreaPaginacaoInferior",
        ]
        .into_iter()
        .any(|id| form.com_id(id).next().is_some())
    }) {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let (legenda, grupos) = ler_pagina_com_legenda(instalacao, html, unidade, contexto)?;
    if legenda.faixa.is_some() {
        return Err(ErroLista::PaginacaoNaoSuportada);
    }
    let total = grupos.len();
    Ok(Lista {
        total_declarado: total,
        total_observado: total,
        faixa_observada: (total > 0).then_some(Faixa {
            inicio: 1,
            fim: total,
        }),
        pagina_atual: None,
        grupos,
    })
}

fn ler_pagina_com_legenda(
    instalacao: &Instalacao,
    html: &HtmlServido,
    unidade: &str,
    contexto: &web::Contexto<'_>,
) -> Result<(Legenda, Vec<Grupo>), ErroLista> {
    let dom = arvore(html);
    let titulo = unico(dom.com_id("divInfraBarraLocalizacao"));
    let form = unico(dom.com_id(FORM)).filter(|e| e.nome() == "form");
    let form = form
        .filter(|_| titulo.is_some_and(|e| e.texto().trim() == TITULO))
        .ok_or(ErroLista::TelaNaoReconhecida)?;
    let destino = form
        .atributo("action")
        .and_then(|href| contexto.conferir_link(instalacao, href))
        .ok_or(ErroLista::TelaNaoReconhecida)?;
    if crate::controle_contexto::unidade_html(&dom)
        .map_err(ErroLista::Unidade)?
        .as_deref()
        != Some(unidade)
    {
        return Err(ErroLista::UnidadeDivergente);
    }
    let area = unico(form.com_id("divInfraAreaTabela"))
        .filter(|e| e.nome() == "div")
        .ok_or(ErroLista::TelaNaoReconhecida)?;
    if area.filhos().next().is_none() && area.texto().trim().is_empty() {
        if !vazio::reconhecer(instalacao, &destino, html, form, contexto) {
            return Err(ErroLista::VazioNaoComprovado);
        }
        return Ok((
            Legenda {
                total: 0,
                faixa: None,
            },
            Vec::new(),
        ));
    }
    let tabela = unico(area.elementos("table"))
        .filter(|e| e.atributo("summary") == Some(TABELA))
        .ok_or(ErroLista::TabelaNaoReconhecida)?;
    let contador = unico(form.com_id("hdnInfraNroItens"))
        .filter(|e| e.nome() == "input" && e.atributo("type") == Some("hidden"))
        .and_then(|e| e.atributo("value"))
        .and_then(|v| v.parse::<usize>().ok())
        .ok_or(ErroLista::ContagemDivergente)?;
    ler_tabela(instalacao, tabela, contador)
}

fn ler_tabela(
    instalacao: &Instalacao,
    tabela: Elemento<'_>,
    contador: usize,
) -> Result<(Legenda, Vec<Grupo>), ErroLista> {
    let legenda = unico(tabela.elementos("caption")).ok_or(ErroLista::TabelaNaoReconhecida)?;
    let legenda = ler_legenda(&legenda.texto())?;
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().ok_or(ErroLista::CabecalhoNaoReconhecido)?;
    let colunas: Vec<_> = cabecalho
        .filhos()
        .map(|no| (no.nome(), no.texto()))
        .collect();
    if !colunas.iter().map(|(tag, texto)| (*tag, texto.trim())).eq([
        ("th", ""),
        ("th", "Nome"),
        ("th", "Ações"),
    ]) {
        return Err(ErroLista::CabecalhoNaoReconhecido);
    }
    let grupos: Vec<_> = linhas
        .map(|linha| ler_grupo(instalacao, linha))
        .collect::<Result<_, _>>()?;
    let esperado = match legenda.faixa {
        Some(faixa)
            if faixa.inicio >= 1 && faixa.fim >= faixa.inicio && faixa.fim <= legenda.total =>
        {
            faixa.fim - faixa.inicio + 1
        }
        Some(_) => return Err(ErroLista::ContagemDivergente),
        None => legenda.total,
    };
    let total = grupos.len();
    if total == 0 || total != contador || total != esperado {
        return Err(ErroLista::ContagemDivergente);
    }
    let mut ids = HashSet::with_capacity(total);
    if !grupos.iter().all(|g| ids.insert(g.id.as_str())) {
        return Err(ErroLista::IdRepetido);
    }
    Ok((legenda, grupos))
}

fn ler_grupo(instalacao: &Instalacao, linha: Elemento<'_>) -> Result<Grupo, ErroLista> {
    let celulas: Vec<_> = linha.filhos().collect();
    let [selecao, nome, acoes] = celulas.as_slice() else {
        return Err(ErroLista::LinhaNaoReconhecida);
    };
    if !celulas.iter().all(|no| no.nome() == "td") {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let id = unico(selecao.elementos("input"))
        .filter(|e| e.atributo("type") == Some("checkbox"))
        .and_then(|e| e.atributo("value"))
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(ErroLista::LinhaNaoReconhecida)?;
    let mut detalhes = acoes
        .elementos("a")
        .filter_map(|e| e.atributo("href"))
        .filter(|href| menciona_acao(href, AcaoDoSei::GrupoContatoConsultar));
    let detalhe = detalhes.next().ok_or(ErroLista::LinhaNaoReconhecida)?;
    if detalhes.next().is_some() {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    let consulta = conferir_endereco_relativo_por(
        instalacao,
        detalhe,
        AcaoDoSei::GrupoContatoConsultar,
        "id_grupo_contato",
        id,
    )
    .map_err(|_| ErroLista::LinhaNaoReconhecida)?;
    let nome = nome.texto().trim().to_owned();
    if nome.is_empty() {
        return Err(ErroLista::LinhaNaoReconhecida);
    }
    Ok(Grupo {
        id: id.to_owned(),
        nome,
        consulta,
    })
}
