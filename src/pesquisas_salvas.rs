use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::{EnderecoRecusado, conferir_endereco_relativo_por};
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::localizar_formulario;
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::legenda::ler_legenda;
use crate::pesquisa_web::fluxo::{SessaoDaBusca, tentar_link_guardado};
use crate::pesquisa_web::link_da_pesquisa::{ErroLinkDaPesquisa, link_da_pesquisa};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::{self, FalhaTransporte, sessao::ReferenciasDaSessao};
use crate::url_observada::UrlHttps;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use serde::Serialize;
use std::collections::HashSet;

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod tests;

const ACAO: AcaoDoSei = AcaoDoSei::PesquisaSelecionar;

/// Colhe o seletor publicado na tela de pesquisa já lida pelo comando.
/// A oferta só entra no índice quando instalação, sistema e unidade da URL
/// coincidem com o Controle da sessão.
pub(crate) fn colher_seletor_da_pesquisa(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    unidade: &str,
    colheita: &Colheita<'_>,
) {
    let Some(contexto) = Contexto::ler(url) else {
        return;
    };
    if localizar_formulario(&arvore(html), "frmPesquisaProtocolo").is_err() {
        return;
    }
    if let Ok(url) = link_do_seletor(instalacao, contexto, html) {
        colheita.guardar_menu_contextual(ACAO, &url, unidade);
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Pesquisa {
    id: String,
    nome: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Lista {
    unidade: String,
    requisicoes: usize,
    total_declarado: usize,
    pesquisas: Vec<Pesquisa>,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
enum Erro {
    Transporte(#[from] FalhaTransporte),
    Controle(#[from] crate::erro_web::ErroCaixa),
    Menu(#[from] ErroLinkDaPesquisa),
    Endereco(#[from] EnderecoRecusado),
    UnidadeDivergente,
    ContextoDaPesquisaNaoReconhecido,
    SeletorAusenteOuAmbiguo,
    SeletorNaoReconhecido,
    TelaNaoReconhecida,
    VazioNaoComprovado,
    TabelaNaoReconhecida,
    ContagemDivergente,
    LinhaNaoReconhecida,
}

pub(crate) fn executar(cli: &crate::Cli) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let lista = listar_na_sessao(
        &SessaoDaBusca {
            url_do_controle: sessao.url_do_controle(),
            origem: sessao.origem(),
            cookie: sessao.cookie(),
            controle_do_relogin: None,
        },
        cli.unidade.as_deref(),
        &Colheita::das_referencias(&indice, &sessao),
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&lista)?);
    } else if lista.pesquisas.is_empty() {
        println!("Nenhuma pesquisa salva.");
    } else {
        for pesquisa in lista.pesquisas {
            println!("{}\t{}", pesquisa.id, pesquisa.nome);
        }
    }
    Ok(())
}

fn listar_na_sessao<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    envio: &mut V,
) -> Result<Lista, Erro> {
    let mut requisicoes = ContagemDeRequisicoes::default();
    let contexto = Contexto::ler(sessao.url_do_controle);
    let guardada = if let Some(contexto) = contexto {
        tentar_lista_guardada(
            sessao,
            unidade_pedida,
            contexto,
            colheita,
            &mut requisicoes,
            envio,
        )?
    } else {
        None
    };
    let (unidade, pesquisas) = if let Some(resultado) = guardada {
        resultado
    } else {
        let pesquisa_guardada = if let Some(contexto) = contexto {
            tentar_link_guardado(
                sessao,
                unidade_pedida,
                colheita,
                |url| Contexto::ler(url) == Some(contexto),
                &mut requisicoes,
                envio,
            )?
            .map(|pesquisa| (contexto, pesquisa))
        } else {
            None
        };
        if let Some((contexto, pesquisa)) = pesquisa_guardada {
            conferir_unidade(&pesquisa.unidade, unidade_pedida)?;
            let pesquisas = ler_pesquisas(
                &pesquisa.instalacao,
                contexto,
                &pesquisa.unidade,
                &pesquisa.tela.html,
                colheita,
                |url| consultar(sessao, url, &mut requisicoes, envio),
            )?;
            (pesquisa.unidade, pesquisas)
        } else {
            let controle = ler_tela_via(
                sessao.url_do_controle,
                sessao.cookie,
                sessao.origem,
                |url, cookie| {
                    requisicoes.registrar();
                    envio.get(url, cookie)
                },
            )?;
            colheita.colher(&controle.html, Some(&controle.mime));
            listar(
                &controle.instalacao,
                &controle.url,
                &controle.html,
                unidade_pedida,
                colheita,
                |url| consultar(sessao, url, &mut requisicoes, envio),
            )?
        }
    };
    Ok(Lista {
        unidade,
        requisicoes: requisicoes.total(),
        total_declarado: pesquisas.len(),
        pesquisas,
    })
}

fn consultar<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    url: &str,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<HtmlServido, Erro> {
    let cookie = sessao.cookie.valor()?;
    requisicoes.registrar();
    Ok(transporte::decodificar_resposta(envio.get(url, cookie)?)?)
}

fn listar(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    mut consultar: impl FnMut(&str) -> Result<HtmlServido, Erro>,
) -> Result<(String, Vec<Pesquisa>), Erro> {
    let unidade = crate::controle_reconhecido::unidade_do_controle(controle)?;
    conferir_unidade(&unidade, unidade_pedida)?;
    let contexto = Contexto::ler(url_controle).ok_or(Erro::ContextoDaPesquisaNaoReconhecido)?;
    let url_pesquisa = link_da_pesquisa(instalacao, url_controle, controle)?;
    if Contexto::ler(&url_pesquisa) != Some(contexto) {
        return Err(Erro::ContextoDaPesquisaNaoReconhecido);
    }
    let pesquisa = consultar(&url_pesquisa)?;
    let pesquisas = ler_pesquisas(
        instalacao, contexto, &unidade, &pesquisa, colheita, consultar,
    )?;
    Ok((unidade, pesquisas))
}

fn conferir_unidade(atual: &str, pedida: Option<&str>) -> Result<(), Erro> {
    if pedida.is_some_and(|pedida| pedida.trim() != atual) {
        return Err(Erro::UnidadeDivergente);
    }
    Ok(())
}

fn ler_pesquisas(
    instalacao: &Instalacao,
    contexto: Contexto<'_>,
    unidade: &str,
    pesquisa: &HtmlServido,
    colheita: &Colheita<'_>,
    consultar: impl FnOnce(&str) -> Result<HtmlServido, Erro>,
) -> Result<Vec<Pesquisa>, Erro> {
    let url_lista = link_do_seletor(instalacao, contexto, pesquisa)?;
    colheita.guardar_menu_contextual(ACAO, &url_lista, unidade);
    let resposta = consultar(&url_lista)?;
    ler_lista(instalacao, contexto, &resposta)
}

fn tentar_lista_guardada<V: EnvioDoControle>(
    sessao: &SessaoDaBusca<'_>,
    unidade_pedida: Option<&str>,
    contexto: Contexto<'_>,
    colheita: &Colheita<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
    envio: &mut V,
) -> Result<Option<(String, Vec<Pesquisa>)>, Erro> {
    let Some((url, unidade)) = colheita.link_da_unidade(ACAO, unidade_pedida) else {
        return Ok(None);
    };
    let Some(instalacao) = Instalacao::interpretar(sessao.origem) else {
        return Ok(None);
    };
    let relativo = format!("{}/", instalacao.url_base());
    let Some(relativo) = url.strip_prefix(&relativo) else {
        colheita.esquecer_link_lido(ACAO, &unidade, &url);
        return Ok(None);
    };
    let Some((_, consulta)) = relativo.split_once('?') else {
        colheita.esquecer_link_lido(ACAO, &unidade, &url);
        return Ok(None);
    };
    let Ok(consulta) = ConsultaDoControlador::ler(consulta) else {
        colheita.esquecer_link_lido(ACAO, &unidade, &url);
        return Ok(None);
    };
    if consulta.unico("tipo_selecao") != Ok("1")
        || contexto.conferir(&instalacao, relativo).is_err()
    {
        colheita.esquecer_link_lido(ACAO, &unidade, &url);
        return Ok(None);
    }
    match consultar(sessao, &url, requisicoes, envio) {
        Ok(resposta) => match ler_lista(&instalacao, contexto, &resposta) {
            Ok(pesquisas) => Ok(Some((unidade, pesquisas))),
            Err(_) => {
                colheita.esquecer_link_lido(ACAO, &unidade, &url);
                Ok(None)
            }
        },
        Err(Erro::Transporte(erro)) => {
            let status = erro.status_http().map(|r| r.status);
            if matches!(status, Some(404 | 410)) {
                colheita.esquecer_link_lido(ACAO, &unidade, &url);
                Ok(None)
            } else {
                if erro.sessao_encerrada() || status == Some(302) {
                    colheita.esquecer_link_lido(ACAO, &unidade, &url);
                }
                Err(Erro::Transporte(erro))
            }
        }
        Err(erro) => Err(erro),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Contexto<'a> {
    sistema: &'a str,
    unidade: &'a str,
}

impl<'a> Contexto<'a> {
    fn ler(url: &'a str) -> Option<Self> {
        let url = UrlHttps::interpretar(url)?;
        let consulta = ConsultaDoControlador::da_url(url.consulta).ok()?;
        let decimal = |chave| {
            consulta
                .unico(chave)
                .ok()
                .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        };
        Some(Self {
            sistema: decimal("infra_sistema")?,
            unidade: decimal("infra_unidade_atual")?,
        })
    }

    fn conferir(self, instalacao: &Instalacao, href: &str) -> Result<String, Erro> {
        let q = href
            .strip_prefix("controlador.php?")
            .ok_or(Erro::SeletorNaoReconhecido)?;
        let q = ConsultaDoControlador::ler(q).map_err(|_| Erro::SeletorNaoReconhecido)?;
        if !q.sem_chaves_repetidas() || q.unico("infra_sistema") != Ok(self.sistema) {
            return Err(Erro::SeletorNaoReconhecido);
        }
        Ok(conferir_endereco_relativo_por(
            instalacao,
            href,
            ACAO,
            "infra_unidade_atual",
            self.unidade,
        )?)
    }
}

fn link_do_seletor(
    instalacao: &Instalacao,
    contexto: Contexto<'_>,
    html: &HtmlServido,
) -> Result<String, Erro> {
    let dom = arvore(html);
    let botao = unico(dom.elementos("button").filter(|b| {
        b.atributo("onclick")
            .is_some_and(|js| js.contains(ACAO.como_na_url()))
    }))
    .ok_or(Erro::SeletorAusenteOuAmbiguo)?;
    let chamada = botao
        .atributo("onclick")
        .filter(|_| botao.atributo("type") == Some("button") && !botao.presente("disabled"))
        .and_then(|js| {
            js.trim()
                .trim_end_matches(';')
                .strip_prefix("infraAbrirJanelaModal('")
        })
        .and_then(|js| js.strip_suffix(')'))
        .and_then(|js| js.split_once("',"))
        .ok_or(Erro::SeletorNaoReconhecido)?;
    let (href, dimensoes) = chamada;
    let (largura, altura) = dimensoes
        .split_once(',')
        .ok_or(Erro::SeletorNaoReconhecido)?;
    let dimensao = |s: &str| s.trim().parse::<u16>().is_ok_and(|n| n > 0);
    let query = ConsultaDoControlador::da_url(href.split_once('?').map(|(_, q)| q))
        .map_err(|_| Erro::SeletorNaoReconhecido)?;
    if !dimensao(largura) || !dimensao(altura) || query.unico("tipo_selecao") != Ok("1") {
        return Err(Erro::SeletorNaoReconhecido);
    }
    contexto.conferir(instalacao, href)
}

fn ler_lista(
    instalacao: &Instalacao,
    contexto: Contexto<'_>,
    html: &HtmlServido,
) -> Result<Vec<Pesquisa>, Erro> {
    let dom = arvore(html);
    if !unico(dom.com_id("divInfraBarraLocalizacao"))
        .is_some_and(|t| t.texto().trim() == "Selecionar Pesquisa")
    {
        return Err(Erro::TelaNaoReconhecida);
    }
    let form = unico(dom.com_id("frmPesquisaLista"))
        .filter(|f| f.nome() == "form" && f.atributo("method") == Some("post"))
        .ok_or(Erro::TelaNaoReconhecida)?;
    let action = form.atributo("action").ok_or(Erro::TelaNaoReconhecida)?;
    contexto.conferir(instalacao, action)?;
    let quantidade = unico(form.com_id("hdnInfraNroItens"))
        .filter(|e| e.nome() == "input" && e.atributo("type") == Some("hidden"))
        .and_then(|e| e.atributo("value"))
        .and_then(|s| s.parse::<usize>().ok())
        .ok_or(Erro::ContagemDivergente)?;
    let area = unico(form.com_id("divInfraAreaTabela")).ok_or(Erro::TelaNaoReconhecida)?;
    if quantidade == 0 {
        let aviso = unico(area.filhos()).is_some_and(|e| {
            e.nome() == "label"
                && e.atributo("class") == Some("infraLabelTabelaNenhumRegistro")
                && e.texto().trim() == "Nenhum registro encontrado."
        });
        return if aviso {
            Ok(Vec::new())
        } else {
            Err(Erro::VazioNaoComprovado)
        };
    }
    let tabela = unico(area.elementos("table"))
        .filter(|t| t.atributo("summary") == Some("Tabela de Pesquisas."))
        .ok_or(Erro::TabelaNaoReconhecida)?;
    ler_tabela(tabela, quantidade)
}

fn ler_tabela(tabela: Elemento<'_>, quantidade: usize) -> Result<Vec<Pesquisa>, Erro> {
    let legenda = unico(tabela.elementos("caption")).ok_or(Erro::TabelaNaoReconhecida)?;
    let legenda = ler_legenda(&legenda.texto()).map_err(|_| Erro::TabelaNaoReconhecida)?;
    let mut linhas = tabela.elementos("tr");
    if !linhas.next().is_some_and(|cabecalho| {
        cabecalho
            .filhos()
            .map(|no| (no.nome(), no.texto().trim().to_owned()))
            .eq([
                ("th", String::new()),
                ("th", "Nome".into()),
                ("th", "Ações".into()),
            ])
    }) {
        return Err(Erro::TabelaNaoReconhecida);
    }
    let pesquisas: Vec<_> = linhas.map(ler_linha).collect::<Result<_, _>>()?;
    let mut ids = HashSet::new();
    if legenda.faixa.is_some()
        || pesquisas.len() != quantidade
        || pesquisas.len() != legenda.total
        || !pesquisas.iter().all(|p| ids.insert(&p.id))
    {
        return Err(Erro::ContagemDivergente);
    }
    Ok(pesquisas)
}

fn ler_linha(linha: Elemento<'_>) -> Result<Pesquisa, Erro> {
    let celulas: Vec<_> = linha.filhos().collect();
    let [selecao, nome, acoes] = celulas.as_slice() else {
        return Err(Erro::LinhaNaoReconhecida);
    };
    if ![selecao, nome, acoes]
        .into_iter()
        .all(|no| no.nome() == "td")
    {
        return Err(Erro::LinhaNaoReconhecida);
    }
    let id = unico(selecao.elementos("input"))
        .filter(|e| {
            e.atributo("name") == Some("chkInfraItem") && e.atributo("type") == Some("radio")
        })
        .and_then(|e| e.atributo("value"))
        .filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Erro::LinhaNaoReconhecida)?;
    let nome = nome.texto().trim().to_owned();
    if nome.is_empty() {
        return Err(Erro::LinhaNaoReconhecida);
    }
    Ok(Pesquisa {
        id: id.to_owned(),
        nome,
    })
}

fn unico<'a>(mut itens: impl Iterator<Item = Elemento<'a>>) -> Option<Elemento<'a>> {
    let primeiro = itens.next()?;
    itens.next().is_none().then_some(primeiro)
}
