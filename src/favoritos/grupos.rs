//! Catálogo de Grupos de Favoritos (`grupo_protocolo_modelo_listar`).
use super::{campo_oculto_unico, extrair_url_location_href};
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::menciona_acao;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, ResultadoDoEnvio,
};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::paginacao_controle::controles_de_paginacao;
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use crate::unidade_favoritos;
use crate::url_observada::UrlHttps;
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

const LISTAR: AcaoDoSei = AcaoDoSei::GrupoProtocoloModeloListar;
pub(super) const CADASTRAR: AcaoDoSei = AcaoDoSei::GrupoProtocoloModeloCadastrar;
pub(super) const ALTERAR: AcaoDoSei = AcaoDoSei::GrupoProtocoloModeloAlterar;
pub(super) const EXCLUIR: AcaoDoSei = AcaoDoSei::GrupoProtocoloModeloExcluir;
pub(super) const FORMULARIO_LISTA: &str = "frmGrupoProtocoloModeloLista";
pub(super) const FORMULARIO_CADASTRO: &str = "frmGrupoProtocoloModeloCadastro";

pub(super) const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: LISTAR,
    formulario: FORMULARIO_LISTA,
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &[PAGINA_ATUAL],
    campos_ocultos_reescritos: &[PAGINA_ATUAL],
    campos_usuario: &[],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::AlteraEstadoDaSessao {
        o_que: crate::formulario_web::EstadoDeSessao::PaginaOuFiltroLembrado,
    },
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct GrupoFavorito {
    pub(crate) id: String,
    pub(crate) nome: String,
    #[serde(skip)]
    pub(crate) alterar: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Lista {
    pub(crate) unidade: String,
    pub(crate) requisicoes: usize,
    pub(crate) total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) pagina_atual: Option<usize>,
    pub(crate) itens: Vec<GrupoFavorito>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn validar_url_acao(
    instalacao: &Instalacao,
    origem: &str,
    href: &str,
    acao: AcaoDoSei,
) -> anyhow::Result<String> {
    let url = if href.contains("://") {
        href.to_owned()
    } else {
        ensure!(
            !href.starts_with('/') && !href.contains(".."),
            "Link fora da forma esperada para {}",
            acao.como_na_url()
        );
        format!("{origem}/{href}")
    };
    let alvo = UrlHttps::interpretar(&url).context("URL inválida")?;
    ensure!(
        instalacao.autoriza_controlador(alvo.host, alvo.caminho),
        "Host não autorizado para {}",
        acao.como_na_url()
    );
    let consulta = crate::consulta_do_controlador::ConsultaDoControlador::ler(
        alvo.consulta.context("URL sem consulta")?,
    )?;
    ensure!(
        consulta.acao() == Ok(acao.como_na_url()),
        "Ação inesperada no link"
    );
    let hash = consulta.unico("infra_hash")?;
    ensure!(
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
        "infra_hash inválido"
    );
    Ok(url)
}

pub(super) fn url_do_botao_ou_link(
    html: &HtmlServido,
    origem: &str,
    instalacao: &Instalacao,
    acao: AcaoDoSei,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let mut urls = Vec::new();
    for el in dom.elementos("button").chain(dom.elementos("a")) {
        let candidato = el
            .atributo("href")
            .filter(|h| menciona_acao(h, acao))
            .or_else(|| {
                el.atributo("onclick")
                    .and_then(extrair_url_location_href)
                    .filter(|h| menciona_acao(h, acao))
            });
        if let Some(href) = candidato {
            let url = validar_url_acao(instalacao, origem, href, acao)?;
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
    }
    match urls.as_slice() {
        [unico] => Ok(unico.clone()),
        [] => anyhow::bail!("Link {} não publicado na página", acao.como_na_url()),
        [_, ..] => anyhow::bail!("Link {} ambíguo na página", acao.como_na_url()),
    }
}

fn tabela_vazia_valida(form: Elemento<'_>, html: &HtmlServido) -> anyhow::Result<bool> {
    let mut areas = form.com_id("divInfraAreaTabela");
    let Some(area) = areas.next().filter(|n| n.nome() == "div") else {
        return Ok(false);
    };
    if areas.next().is_some() || form.elementos("table").next().is_some() {
        return Ok(false);
    }
    let mut filhos = area.filhos();
    let area_vazia = match (filhos.next(), filhos.next()) {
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
    if !area_vazia || controles_de_paginacao(html) {
        return Ok(false);
    }
    Ok(campo_oculto_unico(form, "hdnInfraNroItens")? == "0")
}

pub(super) fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<GrupoFavorito>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO_LISTA)?;
    let mut tabelas = form.elementos("table");
    let Some(tabela) = tabelas.next() else {
        ensure!(
            tabela_vazia_valida(form, html)?,
            "Lista de grupos de favoritos sem indicação válida de zero"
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
        "Tabela de grupos de favoritos ambígua"
    );
    let summary = tabela
        .atributo("summary")
        .context("Tabela de grupos de favoritos sem summary")?;
    ensure!(
        summary == "Tabela de Grupos de Favoritos.",
        "Summary inesperado na tabela de grupos de favoritos: {summary}"
    );
    let mut captions = tabela.elementos("caption");
    let legenda = ler_legenda(&texto(
        captions
            .next()
            .context("Legenda de grupos de favoritos ausente")?,
    ))?;
    ensure!(
        captions.next().is_none(),
        "Legenda de grupos de favoritos ambígua"
    );
    let mut colunas = tabela
        .elementos("tr")
        .map(|linha| {
            linha
                .filhos()
                .filter(|n| n.nome() == "th")
                .map(texto)
                .collect::<Vec<_>>()
        })
        .filter(|nomes| !nomes.is_empty());
    let nomes = colunas
        .next()
        .context("Cabeçalho de grupos de favoritos ausente")?;
    ensure!(
        colunas.next().is_none(),
        "Cabeçalho de grupos de favoritos ambíguo"
    );
    let mut achados_nome = nomes
        .iter()
        .enumerate()
        .filter(|(_, n)| n.as_str() == "Nome");
    let (col_nome, _) = achados_nome
        .next()
        .context("Coluna Nome ausente na tabela de grupos de favoritos")?;
    ensure!(
        achados_nome.next().is_none(),
        "Coluna Nome repetida na tabela de grupos de favoritos"
    );
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|n| n.nome() == "td").collect();
        if celulas.is_empty() {
            continue;
        }
        ensure!(
            celulas.len() == nomes.len(),
            "Linha de grupo de favoritos incompleta"
        );
        let mut checks = linha
            .elementos("input")
            .filter(|no| no.atributo("type") == Some("checkbox"));
        let id = checks
            .next()
            .and_then(|c| c.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade do grupo de favoritos ausente ou inválida")?;
        ensure!(
            checks.next().is_none(),
            "Checkbox de grupo de favoritos repetido"
        );
        ensure!(
            ids.insert(id.to_owned()),
            "Identidade de grupo de favoritos duplicada"
        );
        let nome = celulas
            .get(col_nome)
            .map(|no| texto(*no))
            .context("Célula de nome ausente")?;
        ensure!(!nome.is_empty(), "Nome ausente no grupo de favoritos");
        let mut alteracoes = linha
            .elementos("a")
            .filter_map(|a| a.atributo("href"))
            .filter(|href| menciona_acao(href, ALTERAR));
        let alterar = alteracoes.next().map(str::to_owned);
        ensure!(
            alteracoes.next().is_none(),
            "Link de alteração repetido no grupo de favoritos"
        );
        itens.push(GrupoFavorito {
            id: id.to_owned(),
            nome,
            alterar,
        });
    }
    let quantidade = match &legenda.faixa {
        Some(f) if f.inicio > 0 && f.fim >= f.inicio && f.fim <= legenda.total => {
            f.fim - f.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de grupos de favoritos inválida"),
        None => legenda.total,
    };
    ensure!(
        itens.len() == quantidade,
        "Contagem de grupos de favoritos divergente"
    );
    Ok((legenda, itens))
}

pub(super) fn abrir_lista<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    permitir_colheita: bool,
    get: &mut impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<(
    Instalacao,
    String,
    TelaPaginavel,
    Legenda,
    Vec<GrupoFavorito>,
)> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let (unidade, url_fav, html_fav) = if permitir_colheita {
        let guardada = colheita.tentar_lista(
            unidade_favoritos::LISTAR,
            unidade_pedida,
            |url| {
                let (html, mime) =
                    decodificar_tela_get(&instalacao, url, get(url, cookie.valor()?)?)?;
                Ok((url.to_owned(), mime, html))
            },
            |(url, _mime, html), unidade| {
                unidade_favoritos::ler_guardada(&instalacao, &html, &url, unidade)
                    .map(|_| (url, html))
            },
        )?;
        if let Some((unidade, (url, html))) = guardada {
            (unidade, url, html)
        } else {
            let controle = ler_tela_via(url_controle, cookie, origem, &mut *get)?;
            let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
            ensure!(
                unidade_pedida.is_none_or(|u| u == unidade),
                "Unidade inesperada"
            );
            colheita.colher(&controle.html, Some(&controle.mime));
            let url = unidade_favoritos::link_da_lista(&controle.html, origem)?;
            let (html, _mime) =
                decodificar_tela_get(&instalacao, &url, get(&url, cookie.valor()?)?)?;
            ensure!(
                crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), &unidade)?,
                "Unidade inesperada na lista de favoritos"
            );
            (unidade, url, html)
        }
    } else {
        let controle = ler_tela_via(url_controle, cookie, origem, &mut *get)?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_pedida.is_none_or(|u| u == unidade),
            "Unidade inesperada"
        );
        let url = unidade_favoritos::link_da_lista(&controle.html, origem)?;
        let (html, _mime) = decodificar_tela_get(&instalacao, &url, get(&url, cookie.valor()?)?)?;
        ensure!(
            crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), &unidade)?,
            "Unidade inesperada na lista de favoritos"
        );
        (unidade, url, html)
    };
    let _ = url_fav;
    let url_grupos = url_do_botao_ou_link(&html_fav, origem, &instalacao, LISTAR)?;
    let (html_grupos, mime_grupos) =
        decodificar_tela_get(&instalacao, &url_grupos, get(&url_grupos, cookie.valor()?)?)?;
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(&html_grupos), &unidade)?,
        "Unidade inesperada na lista de grupos de favoritos"
    );
    let (legenda, itens) = ler_pagina(&html_grupos)?;
    Ok((
        instalacao,
        unidade,
        TelaPaginavel {
            url: url_grupos,
            mime: mime_grupos,
            html: html_grupos,
        },
        legenda,
        itens,
    ))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ler_com_alcance<R: Read, P: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    alcance: AlcanceDaLista,
    colheita: &Colheita<'_>,
    permitir_colheita: bool,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
    mut post: impl FnMut(
        crate::formulario_web::SubmissaoDerivada,
        &str,
    ) -> Result<crate::formulario_web::RespostaDoPost<P>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut g = |u: &str, c: &str| {
        requisicoes.registrar();
        get(u, c)
    };
    let (instalacao, unidade, tela, legenda, itens) = abrir_lista(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        permitir_colheita,
        &mut g,
    )?;
    let resultado = coletar_alcance(
        &PAGINAR,
        &instalacao,
        cookie,
        &unidade,
        alcance,
        tela,
        legenda,
        itens,
        ler_pagina,
        |sub, c| {
            requisicoes.registrar();
            post(sub, c)
        },
        Some(|item: &GrupoFavorito| item.id.as_str()),
    )?;
    Ok(Lista {
        unidade,
        requisicoes: requisicoes.total(),
        total_declarado: resultado.total_declarado,
        faixa_observada: resultado.faixa_observada,
        pagina_atual: resultado.pagina_atual,
        itens: resultado.itens,
    })
}

pub(crate) fn listar(
    unidade: Option<&str>,
    json: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let alcance = AlcanceDaLista::de_opcoes(pagina, todas);
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        alcance,
        &colheita,
        true,
        transporte::get_https,
        enviar_post,
    )?;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        if let Some(pagina_atual) = lista.pagina_atual {
            println!(
                "Grupos de favoritos em {} (página {pagina_atual}): {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        } else {
            println!(
                "Grupos de favoritos em {}: {} de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        }
        for g in lista.itens {
            println!("{} | {}", g.id, g.nome);
        }
    }
    Ok(())
}
