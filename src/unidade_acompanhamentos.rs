//! Página de Acompanhamento Especial publicada para a unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use crate::visao_do_controle::TelaAtual;
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

#[derive(Serialize)]
struct Item {
    id: String,
    processo: String,
    usuario: String,
    data: String,
    grupo: String,
    observacao: String,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina_atual: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grupo: Option<String>,
    itens: Vec<Item>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn contador(form: Elemento<'_>) -> anyhow::Result<usize> {
    let mut controles = form.com_id("hdnInfraNroItens");
    let valor = controles
        .next()
        .filter(|no| no.nome() == "input" && no.atributo("type") == Some("hidden"))
        .and_then(|no| no.atributo("value"))
        .and_then(|v| v.parse().ok())
        .context("Contador de acompanhamentos ausente ou inválido")?;
    ensure!(
        controles.next().is_none(),
        "Contador de acompanhamentos ambíguo"
    );
    Ok(valor)
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Item>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmAcompanhamentoLista")?;
    let mut areas = form.com_id("divInfraAreaTabela");
    let area = areas
        .next()
        .filter(|no| no.nome() == "div")
        .context("Área de acompanhamentos ausente")?;
    ensure!(areas.next().is_none(), "Área de acompanhamentos ambígua");
    let total_pagina = contador(form)?;
    let mut tabelas = area.elementos("table");
    let Some(tabela) = tabelas.next() else {
        let mut filhos = area.filhos();
        let vazio_explicito = match (filhos.next(), filhos.next()) {
            (None, None) => texto(area).is_empty(),
            (Some(rotulo), None) => {
                rotulo.nome() == "label"
                    && (!rotulo.presente("class")
                        || rotulo.tem_classe("infraLabelTabelaNenhumRegistro"))
                    && texto(rotulo) == "Nenhum registro encontrado."
                    && texto(area) == "Nenhum registro encontrado."
            }
            _ => false,
        };
        ensure!(
            total_pagina == 0
                && vazio_explicito
                && !crate::paginacao_controle::controles_de_paginacao(html),
            "Lista de acompanhamentos sem indicação válida de zero"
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
        tabelas.next().is_none()
            && tabela.atributo("summary") == Some("Tabela de Acompanhamentos."),
        "Tabela de acompanhamentos inesperada"
    );
    let mut legendas = tabela.elementos("caption");
    let legenda = texto(
        legendas
            .next()
            .context("Legenda de acompanhamentos ausente")?,
    );
    ensure!(
        legendas.next().is_none() && legenda.starts_with("Lista de Acompanhamentos ("),
        "Legenda de acompanhamentos inesperada"
    );
    let legenda = ler_legenda(&legenda)?;
    let mut linhas = tabela.elementos("tr");
    let cabe = linhas
        .next()
        .context("Cabeçalho de acompanhamentos ausente")?;
    ensure!(
        cabe.filhos().map(|no| (no.nome(), texto(no))).eq([
            "",
            "",
            "Processo",
            "Usuário",
            "Data",
            "Grupo",
            "Observação",
            "Ações"
        ]
        .map(|rotulo| ("th", rotulo.to_owned()))),
        "Colunas de acompanhamentos inesperadas"
    );
    let mut ids = HashSet::new();
    let mut itens = Vec::new();
    for linha in linhas {
        let celulas: Vec<_> = linha.filhos().collect();
        let [
            selecao,
            _indicadores,
            processo,
            usuario,
            data,
            grupo,
            observacao,
            _acoes,
        ] = celulas.as_slice()
        else {
            anyhow::bail!("Linha de acompanhamento incompleta");
        };
        ensure!(
            celulas.iter().all(|no| no.nome() == "td"),
            "Células de acompanhamento inesperadas"
        );
        let mut caixas = selecao
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"));
        let id = caixas
            .next()
            .and_then(|n| n.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade de acompanhamento ausente")?;
        ensure!(
            caixas.next().is_none() && ids.insert(id),
            "Identidade de acompanhamento ambígua"
        );
        let processo = texto(*processo);
        ensure!(!processo.is_empty(), "Processo do acompanhamento ausente");
        itens.push(Item {
            id: id.to_owned(),
            processo,
            usuario: texto(*usuario),
            data: texto(*data),
            grupo: texto(*grupo),
            observacao: texto(*observacao),
        });
    }
    let quantidade = match &legenda.faixa {
        Some(faixa)
            if faixa.inicio > 0 && faixa.fim >= faixa.inicio && faixa.fim <= legenda.total =>
        {
            faixa.fim - faixa.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de acompanhamentos inválida"),
        None => legenda.total,
    };
    ensure!(
        itens.len() == quantidade && total_pagina == quantidade,
        "Contagem de acompanhamentos divergente"
    );
    Ok((legenda, itens))
}

fn ler_tela_lista(
    url: String,
    html: HtmlServido,
    mime: String,
    unidade: &str,
) -> anyhow::Result<(Lista, TelaAtual)> {
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), unidade)?,
        "Unidade inesperada na lista de acompanhamentos"
    );
    let (legenda, itens) = ler_pagina(&html)?;
    Ok((
        Lista {
            unidade: unidade.to_owned(),
            total_declarado: legenda.total,
            faixa_observada: legenda.faixa,
            pagina_atual: None,
            grupo: None,
            itens,
        },
        TelaAtual { url, html, mime },
    ))
}

fn abrir_lista<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<(
    crate::transporte::envio_post::TelaDoControle,
    Lista,
    TelaAtual,
)> {
    let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_pedida.is_none_or(|u| u == unidade),
        "Unidade inesperada"
    );
    let url = link_para_indice(&controle.instalacao, &controle.url, &controle.html)
        .context("Link de acompanhamentos ausente ou inválido")?;
    let resposta = get(&url, cookie.valor()?)?;
    let mime = resposta.mime.clone();
    let html = transporte::decodificar_resposta(resposta)?;
    let (lista, tela) = ler_tela_lista(url, html, mime, &unidade)?;
    Ok((controle, lista, tela))
}

pub(crate) fn link_para_indice(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
) -> Option<String> {
    crate::unidade_lupa::destino(
        controle,
        url_controle,
        &instalacao.url_base(),
        AcaoDoSei::AcompanhamentoListar,
    )
    .ok()
}

pub(super) fn executar(
    unidade: Option<&str>,
    json: bool,
    pagina: Option<u32>,
    todas: bool,
    grupo: Option<&str>,
) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = crate::colheita_do_controle::Colheita::das_referencias(&indice, &sessao);
    let mut requisicoes = crate::transporte::contagem::ContagemDeRequisicoes::default();
    let guardada = colheita.tentar_lista(
        AcaoDoSei::AcompanhamentoListar,
        unidade,
        |url| crate::transporte::envio_post::ler_tela_contada(&sessao, url, &mut requisicoes),
        |tela, nome| {
            let instalacao = tela.instalacao.clone();
            let (lista, pagina) = ler_tela_lista(tela.url, tela.html, tela.mime, nome).ok()?;
            Some((instalacao, lista, pagina))
        },
    )?;
    let (instalacao, lista, tela) = if let Some((_unidade, guardada)) = guardada {
        guardada
    } else {
        let (controle, lista, tela) = abrir_lista(
            sessao.url_do_controle(),
            sessao.origem(),
            sessao.cookie(),
            unidade,
            |url, cookie| {
                requisicoes.registrar();
                transporte::get_https(url, cookie)
            },
        )?;
        colheita.colher(&controle.html, Some(&controle.mime));
        (controle.instalacao, lista, tela)
    };
    if let Ok(url) = crate::cli_unidade_aux::link_de_grupos_na_lista(
        &instalacao,
        &tela.url,
        &tela.html,
        &lista.unidade,
    ) {
        colheita.guardar_menu_contextual(
            AcaoDoSei::GrupoAcompanhamentoListar,
            &url,
            &lista.unidade,
        );
    }
    let (lista, tela) = paginacao::filtrar_grupo(
        &instalacao,
        sessao.cookie(),
        lista,
        tela,
        grupo,
        transporte::envio_post::enviar_post,
    )?;
    let lista = paginacao::ler_alcance(
        &instalacao,
        sessao.cookie(),
        lista,
        tela,
        pagina,
        todas,
        transporte::envio_post::enviar_post,
    )?;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        let sufixo_grupo = lista
            .grupo
            .as_deref()
            .map(|g| format!(" (grupo \"{g}\")"))
            .unwrap_or_default();
        if let Some(pagina_atual) = lista.pagina_atual {
            println!(
                "Acompanhamentos em {}{sufixo_grupo} (página {pagina_atual}): {} na página de {} declarados.",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado
            );
        } else {
            println!(
                "Acompanhamentos em {}{sufixo_grupo}: {} na página de {} declarados.",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado
            );
        }
        for item in lista.itens {
            println!(
                "{} | {} | {} | {} | {} | {}",
                item.id, item.processo, item.usuario, item.data, item.grupo, item.observacao
            );
        }
    }
    Ok(())
}

#[path = "unidade_acompanhamentos/paginacao.rs"]
mod paginacao;

#[cfg(test)]
#[path = "unidade_acompanhamentos/acervo.rs"]
mod acervo;
