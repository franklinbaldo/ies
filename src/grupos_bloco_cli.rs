//! Lista de grupos de blocos pela oferta publicada na tela de assinatura.
use crate::acao_do_sei::AcaoDoSei;
use crate::bloco::{self, TipoBloco};
use crate::colheita_do_controle::Colheita;
use crate::instalacao::Instalacao;
use crate::legenda::{Legenda, ler_legenda};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

mod criar;
mod reuso;
pub(crate) use criar::{GrupoBloco, executar as criar};
pub(crate) use reuso::colher_oferta_da_assinatura;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Grupo {
    id: String,
    nome: String,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    requisicoes: usize,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<crate::legenda::Faixa>,
    itens: Vec<Grupo>,
}

fn coluna_nome(tabela: Elemento<'_>) -> anyhow::Result<Option<(usize, usize)>> {
    let mut cabecalhos = tabela
        .elementos("tr")
        .map(|linha| {
            linha
                .filhos()
                .filter(|e| e.nome() == "th")
                .collect::<Vec<_>>()
        })
        .filter(|e| !e.is_empty());
    let Some(cabecalho) = cabecalhos.next() else {
        return Ok(None);
    };
    ensure!(
        cabecalhos.next().is_none(),
        "Cabeçalho de grupos de blocos ambíguo"
    );
    let mut nomes = cabecalho
        .iter()
        .enumerate()
        .filter(|(_, e)| e.texto().trim() == "Nome");
    let (indice, _) = nomes.next().context("Cabeçalho Nome do grupo ausente")?;
    ensure!(nomes.next().is_none(), "Cabeçalho Nome do grupo ambíguo");
    Ok(Some((indice, cabecalho.len())))
}

fn nome_da_linha(
    celulas: &[Elemento<'_>],
    coluna: Option<(usize, usize)>,
) -> anyhow::Result<String> {
    let mut nomes = celulas
        .iter()
        .enumerate()
        .filter(|(_, e)| e.atributo("data-label") == Some("Nome"));
    let publicado = nomes.next();
    ensure!(nomes.next().is_none(), "Nome do grupo ambíguo");
    let indice = if let Some((indice, total)) = coluna {
        ensure!(
            celulas.len() == total && publicado.is_none_or(|(publicado, _)| publicado == indice),
            "Coluna Nome do grupo divergente"
        );
        indice
    } else {
        publicado.context("Coluna Nome do grupo ausente")?.0
    };
    let nome = celulas[indice]
        .texto()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    ensure!(!nome.is_empty(), "Nome do grupo não confirmado");
    Ok(nome)
}

fn lista_vazia(form: Elemento<'_>) -> bool {
    let mut areas = form.com_id("divInfraAreaTabela");
    let Some(area) = areas.next() else {
        return false;
    };
    if form.atributo("method") != Some("post")
        || areas.next().is_some()
        || area.nome() != "div"
        || area.filhos().next().is_some()
        || !area.texto().trim().is_empty()
        || form.elementos("table").next().is_some()
    {
        return false;
    }
    [
        ("hdnInfraTipoPagina", "1"),
        ("hdnInfraNroItens", "0"),
        ("hdnInfraItens", ""),
        ("hdnInfraItensSelecionados", ""),
        ("hdnInfraItemId", ""),
    ]
    .into_iter()
    .all(|(nome, valor)| {
        let mut campos = form
            .descendentes()
            .filter(|e| e.atributo("name") == Some(nome));
        campos.next().is_some_and(|c| {
            c.nome() == "input"
                && c.atributo("type") == Some("hidden")
                && c.atributo("value") == Some(valor)
                && !c.presente("disabled")
        }) && campos.next().is_none()
    })
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Grupo>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmGrupoBlocoLista")?;
    let mut tabelas = form.elementos("table").filter(|tabela| {
        tabela.elementos("caption").any(|caption| {
            caption
                .texto()
                .trim_start()
                .starts_with("Lista de Grupos de Blocos (")
        })
    });
    let tabela = match tabelas.next() {
        None if lista_vazia(form) => {
            return Ok((
                Legenda {
                    total: 0,
                    faixa: None,
                },
                Vec::new(),
            ));
        }
        Some(tabela) => tabela,
        None => anyhow::bail!("Tabela de grupos de blocos ausente"),
    };
    ensure!(
        tabelas.next().is_none(),
        "Tabela de grupos de blocos ambígua"
    );
    let mut captions = tabela.elementos("caption");
    let caption = captions
        .next()
        .context("Legenda de grupos de blocos ausente")?;
    ensure!(
        captions.next().is_none(),
        "Legenda de grupos de blocos ambígua"
    );
    let legenda = ler_legenda(&caption.texto())?;
    let coluna = coluna_nome(tabela)?;
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|n| n.nome() == "td").collect();
        if celulas.is_empty() {
            continue;
        }
        let mut caixas = linha
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"));
        let id = caixas
            .next()
            .and_then(|n| n.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade de grupo de blocos ausente")?;
        ensure!(
            caixas.next().is_none() && ids.insert(id.to_owned()),
            "Identidade de grupo de blocos ambígua"
        );
        let nome = nome_da_linha(&celulas, coluna)?;
        itens.push(Grupo {
            id: id.to_owned(),
            nome,
        });
    }
    let quantidade = match &legenda.faixa {
        Some(faixa)
            if faixa.inicio > 0 && faixa.fim >= faixa.inicio && faixa.fim <= legenda.total =>
        {
            faixa.fim - faixa.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de grupos de blocos inválida"),
        None => legenda.total,
    };
    ensure!(
        quantidade == itens.len(),
        "Contagem de grupos de blocos divergente"
    );
    Ok((legenda, itens))
}

struct PaginaDaLista {
    instalacao: Instalacao,
    unidade: String,
    url: String,
    html: HtmlServido,
    codificacao: Option<crate::formulario_web::CodificacaoDaTela>,
}

fn abrir_lista_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<PaginaDaLista> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let guardada = colheita.tentar_lista(
        TipoBloco::Assinatura.acao(),
        unidade_pedida,
        |url| reuso::ler_tela(&instalacao, url, get(url, cookie.valor()?)?),
        reuso::ler_oferta_da_assinatura,
    )?;
    let (unidade, (instalacao, url)) = if let Some(guardada) = guardada {
        guardada
    } else {
        let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_pedida.is_none_or(|u| u == unidade),
            "Unidade inesperada"
        );
        colheita.colher(&controle.html, Some(&controle.mime));
        let url_blocos = bloco::link_do_menu(
            &controle.instalacao,
            &controle.url,
            &controle.html,
            TipoBloco::Assinatura,
        )?;
        let blocos = reuso::ler_tela(
            &controle.instalacao,
            &url_blocos,
            get(&url_blocos, cookie.valor()?)?,
        )?;
        conferir_unidade(&blocos.html, &unidade)?;
        let url = reuso::link_dos_grupos(&blocos)?;
        (unidade, (controle.instalacao, url))
    };
    let tela = reuso::ler_tela(&instalacao, &url, get(&url, cookie.valor()?)?)?;
    conferir_unidade(&tela.html, &unidade)?;
    let codificacao = crate::pagina_do_controle::codificacao_da_tela(&tela.mime);
    if crate::bloco_cli::conferir_escopo_da_lista(
        &tela,
        &tela.html,
        "frmGrupoBlocoLista",
        reuso::LISTAR_GRUPOS,
        &unidade,
    )
    .is_some()
    {
        colheita.guardar_menu_contextual(reuso::LISTAR_GRUPOS, &url, &unidade);
    }
    Ok(PaginaDaLista {
        instalacao,
        unidade,
        url,
        html: tela.html,
        codificacao,
    })
}

fn ler_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let unidade_pedida = unidade_pedida.map(|u| u.split_whitespace().collect::<Vec<_>>().join(" "));
    let unidade_pedida = unidade_pedida.as_deref();
    let mut requisicoes = 0;
    let mut get = |url: &str, cookie: &str| {
        requisicoes += 1;
        get(url, cookie)
    };
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let guardada = colheita.tentar_lista(
        reuso::LISTAR_GRUPOS,
        unidade_pedida,
        |url| reuso::ler_tela(&instalacao, url, get(url, cookie.valor()?)?),
        reuso::ler_grupos_guardados,
    )?;
    let (unidade, (legenda, itens)) = if let Some(guardada) = guardada {
        guardada
    } else {
        let pagina = abrir_lista_via(url_controle, origem, cookie, unidade_pedida, colheita, get)?;
        (pagina.unidade, ler_pagina(&pagina.html)?)
    };
    Ok(Lista {
        unidade,
        requisicoes,
        total_declarado: legenda.total,
        faixa_observada: legenda.faixa,
        itens,
    })
}

fn conferir_unidade(html: &HtmlServido, unidade: &str) -> anyhow::Result<()> {
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(html), unidade)?,
        "Unidade inesperada"
    );
    Ok(())
}

pub(crate) fn executar(unidade: Option<&str>, json: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        transporte::get_https,
    )?;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        println!(
            "Grupos de blocos em {}: {} na página de {} declarados. {} requisição(ões).",
            lista.unidade,
            lista.itens.len(),
            lista.total_declarado,
            lista.requisicoes,
        );
        for item in lista.itens {
            println!("{} {}", item.id, item.nome);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "grupos_bloco_cli/acervo.rs"]
mod acervo;
