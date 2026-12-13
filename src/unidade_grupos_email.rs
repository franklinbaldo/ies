//! Leitura da página de grupos de e-mail publicada para a unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, EstadoDeSessao, OperacaoDeFormulario,
    RespostaDoPost, ResultadoDoEnvio, SubmissaoDerivada,
};
use crate::indice_local::{self, IndiceLocal};
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

#[path = "unidade_grupos_email/alteracao.rs"]
mod alteracao;
#[path = "unidade_grupos_email/consulta.rs"]
mod consulta;
#[path = "unidade_grupos_email/criacao.rs"]
mod criacao;
#[path = "unidade_grupos_email/exclusao.rs"]
mod exclusao;
pub(crate) use consulta::{GrupoEmail, executar as obter};

#[derive(Serialize)]
struct Grupo {
    id: String,
    nome: String,
    descricao: String,
    #[serde(skip)]
    links_de_consulta: Vec<String>,
    #[serde(skip)]
    links_de_alteracao: Vec<String>,
    #[serde(skip)]
    exclusoes: Vec<(String, String)>,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    #[serde(skip)]
    requisicoes: u8,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina_atual: Option<usize>,
    itens: Vec<Grupo>,
    #[serde(skip)]
    paginada: bool,
}

const PAGINAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::GrupoEmailListar,
    formulario: "frmGrupoEmailLista",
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

fn limpo(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn texto(no: Elemento<'_>) -> String {
    limpo(&no.texto())
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Grupo>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmGrupoEmailLista")?;
    let mut tabelas = form
        .elementos("table")
        .filter(|tabela| tabela.atributo("summary") == Some("Tabela de Grupos de E-mail."));
    let Some(tabela) = tabelas.next() else {
        let mut areas = form
            .elementos("div")
            .filter(|no| no.atributo("id") == Some("divInfraAreaTabela"));
        let area = areas
            .next()
            .context("Área da tabela de grupos de e-mail ausente")?;
        ensure!(
            areas.next().is_none()
                && area.elementos("table").next().is_none()
                && texto(area) == "Nenhum registro encontrado."
                && !crate::paginacao_controle::controles_de_paginacao(html),
            "Lista de grupos de e-mail sem indicação válida de lista vazia"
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
        "Tabela de grupos de e-mail ambígua"
    );
    let mut captions = tabela.elementos("caption");
    let caption = texto(
        captions
            .next()
            .context("Legenda de grupos de e-mail ausente")?,
    );
    ensure!(
        captions.next().is_none(),
        "Legenda de grupos de e-mail ambígua"
    );
    ensure!(
        caption.starts_with("Lista de Grupos de E-mail. ("),
        "Legenda de grupos de e-mail inesperada"
    );
    let legenda = ler_legenda(&caption)?;
    let mut cabecalhos = tabela
        .elementos("tr")
        .map(|linha| {
            linha
                .filhos()
                .filter(|n| n.nome() == "th")
                .map(texto)
                .collect::<Vec<_>>()
        })
        .filter(|nomes| !nomes.is_empty());
    let nomes = cabecalhos
        .next()
        .context("Cabeçalho de grupos de e-mail ausente")?;
    ensure!(
        cabecalhos.next().is_none(),
        "Cabeçalho de grupos de e-mail ambíguo"
    );
    ensure!(
        nomes == ["", "Nome", "Descrição", "Ações"],
        "Colunas de grupos de e-mail inesperadas"
    );
    let mut ids = HashSet::new();
    let mut itens = Vec::new();
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|n| n.nome() == "td").collect();
        if celulas.is_empty() {
            continue;
        }
        let [selecao, nome, descricao, acoes] = celulas.as_slice() else {
            anyhow::bail!("Linha de grupo de e-mail incompleta");
        };
        let mut caixas = selecao
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"));
        let id = caixas
            .next()
            .and_then(|n| n.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade de grupo de e-mail ausente")?;
        ensure!(
            caixas.next().is_none() && ids.insert(id.to_owned()),
            "Identidade de grupo de e-mail ambígua"
        );
        let nome = texto(*nome);
        ensure!(!nome.is_empty(), "Nome do grupo de e-mail ausente");
        itens.push(Grupo {
            id: id.to_owned(),
            nome,
            descricao: texto(*descricao),
            links_de_consulta: acoes
                .elementos("a")
                .filter_map(|no| no.atributo("href"))
                .filter(|href| {
                    crate::consulta_do_controlador::menciona_acao(
                        href,
                        AcaoDoSei::GrupoEmailConsultar,
                    )
                })
                .map(str::to_owned)
                .collect(),
            links_de_alteracao: acoes
                .elementos("a")
                .filter_map(|no| no.atributo("href"))
                .filter(|href| {
                    crate::consulta_do_controlador::menciona_acao(
                        href,
                        AcaoDoSei::GrupoEmailAlterar,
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
        Some(_) => anyhow::bail!("Faixa de grupos de e-mail inválida"),
        None => legenda.total,
    };
    ensure!(
        itens.len() == quantidade,
        "Contagem de grupos de e-mail divergente"
    );
    Ok((legenda, itens))
}

struct Catalogo {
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
    let instalacao = crate::instalacao::Instalacao::interpretar(origem)
        .context("Origem da instalação não reconhecida")?;
    if let Some((_, catalogo)) = colheita.tentar_lista(
        AcaoDoSei::GrupoEmailListar,
        unidade_pedida,
        |url| {
            decodificar_tela_get(&instalacao, url, get(url, cookie.valor()?)?)
                .map(|(html, mime)| (url.to_owned(), html, mime))
        },
        |(url, html, mime), unidade| {
            let lista = lista_na_unidade(&html, unidade.to_owned()).ok()?;
            Some(Catalogo {
                lista,
                url,
                html,
                mime,
            })
        },
    )? {
        return Ok(catalogo);
    }
    let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_pedida.is_none_or(|u| u == unidade),
        "Unidade inesperada"
    );
    colheita.colher(&controle.html, Some(&controle.mime));
    let url = crate::unidade_lupa::destino(
        &controle.html,
        &controle.url,
        origem,
        AcaoDoSei::GrupoEmailListar,
    )?;
    let (html, mime) = decodificar_tela_get(&instalacao, &url, get(&url, cookie.valor()?)?)?;
    let lista = lista_na_unidade(&html, unidade)?;
    Ok(Catalogo {
        lista,
        url,
        html,
        mime,
    })
}

fn lista_na_unidade(html: &HtmlServido, unidade: String) -> anyhow::Result<Lista> {
    ensure!(
        crate::controle_contexto::unidade_publicada_compativel(&arvore(html), &unidade)?,
        "Unidade inesperada na lista de grupos de e-mail"
    );
    let (legenda, itens) = ler_pagina(html)?;
    Ok(Lista {
        unidade,
        requisicoes: 0,
        total_declarado: legenda.total,
        faixa_observada: legenda.faixa,
        pagina_atual: None,
        itens,
        paginada: crate::paginacao_controle::controles_de_paginacao(html),
    })
}

#[cfg(test)]
fn ler_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    Ok(catalogo_via(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        &Colheita::nenhuma(),
        get,
    )?
    .lista)
}

fn sessao(arquivos: &crate::configuracao::ArquivosDeAcesso) -> anyhow::Result<ReferenciasDaSessao> {
    Ok(ReferenciasDaSessao::ler(
        &arquivos.url_controle,
        &arquivos.origem,
        &arquivos.cookie,
    )?)
}

fn ler_listagem_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut lista = catalogo_via(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        |url, valor_cookie| {
            requisicoes.registrar();
            get(url, valor_cookie)
        },
    )?
    .lista;
    lista.requisicoes = requisicoes.total_u8();
    Ok(lista)
}

#[allow(clippy::too_many_arguments)]
fn ler_listagem_com_alcance<R: Read, P: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    alcance: AlcanceDaLista,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
    mut post: impl FnMut(SubmissaoDerivada, &str) -> Result<RespostaDoPost<P>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let cat = catalogo_via(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        colheita,
        |url, valor_cookie| {
            requisicoes.registrar();
            get(url, valor_cookie)
        },
    )?;
    let resultado = coletar_alcance(
        &PAGINAR,
        &instalacao,
        cookie,
        &cat.lista.unidade,
        alcance,
        TelaPaginavel {
            url: cat.url,
            mime: cat.mime,
            html: cat.html,
        },
        Legenda {
            total: cat.lista.total_declarado,
            faixa: cat.lista.faixa_observada,
        },
        cat.lista.itens,
        ler_pagina,
        |sub, c| {
            requisicoes.registrar();
            post(sub, c)
        },
        Some(|g: &Grupo| g.id.as_str()),
    )?;
    Ok(Lista {
        unidade: cat.lista.unidade,
        requisicoes: requisicoes.total_u8(),
        total_declarado: resultado.total_declarado,
        faixa_observada: resultado.faixa_observada,
        pagina_atual: resultado.pagina_atual,
        itens: resultado.itens,
        paginada: false,
    })
}

pub(super) fn executar(
    unidade: Option<&str>,
    json: bool,
    pagina: Option<u32>,
    todas: bool,
) -> anyhow::Result<()> {
    let alcance = AlcanceDaLista::de_opcoes(pagina, todas);
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao = sessao(&arquivos)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_listagem_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        alcance,
        &colheita,
        transporte::get_https,
        enviar_post,
    )?;
    if indice.ligado()
        && let Some(instalacao) = crate::instalacao::Instalacao::interpretar(sessao.origem())
    {
        consulta::colher_ofertas(&lista, &instalacao, &colheita);
    }
    if json {
        let mut valor = serde_json::to_value(&lista)?;
        if let Some(obj) = valor.as_object_mut() {
            obj.insert(
                "requisicoes".to_owned(),
                serde_json::json!(lista.requisicoes),
            );
        }
        indice_local::anexar_avisos(&mut valor, &indice);
        println!("{valor}");
    } else {
        if let Some(pagina_atual) = lista.pagina_atual {
            println!(
                "Grupos de e-mail em {} (página {pagina_atual}): {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes
            );
        } else {
            println!(
                "Grupos de e-mail em {}: {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes
            );
        }
        for item in lista.itens {
            println!("{} {}", item.id, item.nome);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "unidade_grupos_email/acervo.rs"]
mod acervo;
#[cfg(test)]
#[path = "unidade_grupos_email/tests_lista.rs"]
mod tests_lista;
