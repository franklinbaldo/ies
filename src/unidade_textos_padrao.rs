//! Lista os textos padrão publicados no menu da unidade.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal, menciona_acao};
use crate::formulario_web::localizar_formulario;
use crate::instalacao::Instalacao;
use crate::legenda::ler_legenda;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::envio_post::{TelaDoControle, decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

mod alteracao;
mod cli;
mod criacao;
pub(crate) use cli::{TextoPadraoArgs, executar as executar_texto};
mod detalhe;
mod exclusao;
use alteracao::AlterarArgs;
use criacao::CriarArgs;

const ACAO: AcaoDoSei = AcaoDoSei::TextoPadraoInternoListar;
const FORMULARIO: &str = "frmTextoPadraoInternoLista";
const LEGENDA: &str = "Lista de Textos Padrão da Unidade (";
const CHAVE_UNIDADE: &str = "infra_unidade_atual";

#[derive(Serialize)]
struct TextoPadrao {
    id: String,
    nome: String,
    descricao: String,
    #[serde(skip)]
    consultas: Vec<String>,
    #[serde(skip)]
    alteracoes: Vec<String>,
    #[serde(skip)]
    exclusoes: Vec<(String, String)>,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    total_declarado: usize,
    itens: Vec<TextoPadrao>,
}

pub(crate) fn id_do_texto(valor: &str) -> Result<String, &'static str> {
    if decimal(valor) {
        Ok(valor.to_owned())
    } else {
        Err("informe o ID decimal exibido na lista de textos padrão")
    }
}

fn decimal(valor: &str) -> bool {
    !valor.is_empty() && valor.bytes().all(|b| b.is_ascii_digit())
}

fn endereco(instalacao: &Instalacao, href: &str, unidade_id: &str) -> anyhow::Result<String> {
    Ok(conferir_endereco_relativo_por(
        instalacao,
        href,
        ACAO,
        CHAVE_UNIDADE,
        unidade_id,
    )?)
}

pub(crate) fn link(
    instalacao: &Instalacao,
    html: &HtmlServido,
    unidade_id: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let mut candidatos = dom
        .elementos("a")
        .filter_map(|link| link.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = candidatos
        .next()
        .context("A unidade não oferece a lista de textos padrão")?;
    ensure!(candidatos.next().is_none(), "Link de textos padrão ambíguo");
    endereco(instalacao, href, unidade_id)
}

fn ler_lista(
    instalacao: &Instalacao,
    html: &HtmlServido,
    unidade_id: &str,
    unidade: String,
) -> anyhow::Result<Lista> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade.as_str()),
        "Unidade da lista de textos padrão divergente"
    );
    let form = localizar_formulario(&dom, FORMULARIO)?;
    endereco(
        instalacao,
        form.atributo("action")
            .context("Ação do formulário de textos padrão ausente")?,
        unidade_id,
    )?;
    let mut totais = form.com_id("hdnInfraNroItens");
    let total: usize = totais
        .next()
        .and_then(|campo| campo.atributo("value"))
        .context("Total de textos padrão ausente")?
        .parse()?;
    ensure!(totais.next().is_none(), "Total de textos padrão ambíguo");
    let mut legendas = form.elementos("table").filter_map(|tabela| {
        let mut captions = tabela.elementos("caption");
        let legenda = captions.next()?.texto();
        legenda
            .trim_start()
            .starts_with(LEGENDA)
            .then_some((tabela, legenda, captions.count()))
    });
    let (tabela, legenda, outras) = legendas.next().context("Tabela de textos padrão ausente")?;
    ensure!(
        outras == 0 && legendas.next().is_none(),
        "Tabela de textos padrão ambígua"
    );
    let legenda = ler_legenda(&legenda)?;
    ensure!(
        legenda.total == total
            && legenda
                .faixa
                .is_none_or(|f| f.inicio == 1 && f.fim == total),
        "Contagem ou faixa de textos padrão divergente"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas
        .next()
        .context("Cabeçalho de textos padrão ausente")?;
    let colunas: Vec<_> = cabecalho
        .filhos()
        .filter(|no| no.nome() == "th")
        .map(|no| no.texto().trim().to_owned())
        .collect();
    ensure!(
        colunas == ["", "ID", "Nome", "Descrição", "Ações"],
        "Colunas de textos padrão desconhecidas"
    );

    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in linhas {
        let celulas: Vec<_> = linha.filhos().filter(|no| no.nome() == "td").collect();
        let [selecao, id, nome, descricao, acoes] = celulas.as_slice() else {
            anyhow::bail!("Linha de textos padrão inválida");
        };
        let id = id.texto().trim().to_owned();
        let nome = nome.texto().trim().to_owned();
        let mut caixas = selecao
            .elementos("input")
            .filter(|c| c.atributo("type") == Some("checkbox"));
        ensure!(
            decimal(&id)
                && caixas.next().and_then(|c| c.atributo("value")) == Some(id.as_str())
                && caixas.next().is_none()
                && ids.insert(id.clone()),
            "Identidade de texto padrão ausente, divergente ou repetida"
        );
        ensure!(!nome.is_empty(), "Nome de texto padrão ausente");
        itens.push(TextoPadrao {
            id,
            nome,
            descricao: descricao.texto().trim().to_owned(),
            consultas: acoes
                .elementos("a")
                .filter_map(|link| link.atributo("href"))
                .filter(|href| menciona_acao(href, AcaoDoSei::TextoPadraoInternoConsultar))
                .map(str::to_owned)
                .collect(),
            alteracoes: acoes
                .elementos("a")
                .filter_map(|link| link.atributo("href"))
                .filter(|href| menciona_acao(href, AcaoDoSei::TextoPadraoInternoAlterar))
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
    ensure!(
        itens.len() == total,
        "Quantidade de textos padrão divergente"
    );
    Ok(Lista {
        unidade,
        total_declarado: total,
        itens,
    })
}

struct Catalogo {
    instalacao: Instalacao,
    unidade_id: String,
    lista: Lista,
    url: String,
    html: HtmlServido,
    mime: String,
}

fn catalogo_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Catalogo> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let guardado = colheita.tentar_lista(
        ACAO,
        unidade_pedida,
        |url| {
            let resposta = get(url, cookie.valor()?)?;
            let (html, mime) = decodificar_tela_get(&instalacao, url, resposta)?;
            Ok(TelaDoControle {
                url: url.to_owned(),
                html,
                mime,
                instalacao: instalacao.clone(),
            })
        },
        |tela, unidade| {
            crate::bloco_cli::conferir_escopo_da_lista(
                &tela, &tela.html, FORMULARIO, ACAO, unidade,
            )?;
            let unidade_id = id_decimal(&tela.url, CHAVE_UNIDADE).ok()?.to_owned();
            catalogo_da_tela(tela, unidade_id, unidade.to_owned()).ok()
        },
    )?;
    if let Some((_, catalogo)) = guardado {
        detalhe::guardar_ofertas(&catalogo, colheita);
        return Ok(catalogo);
    }
    let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_pedida.is_none_or(|u| u == unidade),
        "Unidade do Controle divergente"
    );
    let (_, consulta) = controle
        .url
        .split_once('?')
        .context("Controle sem consulta")?;
    let unidade_id = ConsultaDoControlador::ler(consulta)?.unico(CHAVE_UNIDADE)?;
    ensure!(
        decimal(unidade_id),
        "Identidade da unidade do Controle inválida"
    );
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = link(&controle.instalacao, &controle.html, unidade_id)?;
    let resposta = get(&url, cookie.valor()?)?;
    let (html, mime) = decodificar_tela_get(&instalacao, &url, resposta)?;
    let tela = TelaDoControle {
        instalacao,
        url,
        html,
        mime,
    };
    let catalogo = catalogo_da_tela(tela, unidade_id.to_owned(), unidade)?;
    detalhe::guardar_ofertas(&catalogo, colheita);
    Ok(catalogo)
}

fn catalogo_da_tela(
    tela: TelaDoControle,
    unidade_id: String,
    unidade: String,
) -> anyhow::Result<Catalogo> {
    let lista = ler_lista(&tela.instalacao, &tela.html, &unidade_id, unidade)?;
    Ok(Catalogo {
        instalacao: tela.instalacao,
        unidade_id,
        lista,
        url: tela.url,
        html: tela.html,
        mime: tela.mime,
    })
}

pub(crate) fn executar(unidade: Option<&str>, json: bool) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = catalogo_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &colheita,
        transporte::get_https,
    )?
    .lista;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        println!(
            "{} texto(s) padrão na unidade {}.",
            lista.total_declarado, lista.unidade
        );
        for item in lista.itens {
            println!("{} | {} | {}", item.id, item.nome, item.descricao);
        }
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
