use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::{EnderecoRecusado, conferir_endereco_relativo_por};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::instalacao::Instalacao;
use crate::legenda::ler_legenda;
use crate::pesquisa_web::link_da_pesquisa::{ErroLinkDaPesquisa, link_da_pesquisa};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::{self, FalhaTransporte, sessao::ReferenciasDaSessao};
use crate::url_observada::UrlHttps;
use serde::Serialize;
use std::collections::HashSet;

#[cfg(test)]
mod acervo;
#[cfg(test)]
mod tests;

const ACAO: AcaoDoSei = AcaoDoSei::PesquisaSelecionar;

#[derive(Debug, clap::Args)]
pub(crate) struct UsuarioArgs {
    #[command(subcommand)]
    acao: AcaoDoUsuario,
}

#[derive(Debug, clap::Subcommand)]
enum AcaoDoUsuario {
    /// Lista as pesquisas salvas oferecidas ao usuário da sessão
    ListarPesquisasSalvas,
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

pub(crate) fn executar(cli: &crate::Cli, args: &UsuarioArgs) -> anyhow::Result<()> {
    match args.acao {
        AcaoDoUsuario::ListarPesquisasSalvas => {
            let arquivos = crate::configuracao::arquivos_de_acesso()?;
            let sessao = ReferenciasDaSessao::ler(
                &arquivos.url_controle,
                &arquivos.origem,
                &arquivos.cookie,
            )?;
            let controle = transporte::envio_post::ler_tela_do_controle(&sessao)?;
            let lista = listar(
                &controle.instalacao,
                &controle.url,
                &controle.html,
                cli.unidade.as_deref(),
                |url| {
                    transporte::decodificar_resposta(transporte::get_https(
                        url,
                        sessao.cookie().valor()?,
                    )?)
                },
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
    }
}

fn listar(
    instalacao: &Instalacao,
    url_controle: &str,
    controle: &HtmlServido,
    unidade_pedida: Option<&str>,
    mut consultar: impl FnMut(&str) -> Result<HtmlServido, Erro>,
) -> Result<Lista, Erro> {
    let unidade = crate::controle_reconhecido::unidade_do_controle(controle)?;
    if unidade_pedida.is_some_and(|pedida| pedida.trim() != unidade) {
        return Err(Erro::UnidadeDivergente);
    }
    let contexto = Contexto::ler(url_controle).ok_or(Erro::ContextoDaPesquisaNaoReconhecido)?;
    let url_pesquisa = link_da_pesquisa(instalacao, url_controle, controle)?;
    if Contexto::ler(&url_pesquisa) != Some(contexto) {
        return Err(Erro::ContextoDaPesquisaNaoReconhecido);
    }
    let pesquisa = consultar(&url_pesquisa)?;
    let url_lista = link_do_seletor(instalacao, contexto, &pesquisa)?;
    let resposta = consultar(&url_lista)?;
    let pesquisas = ler_lista(instalacao, contexto, &resposta)?;
    Ok(Lista {
        unidade,
        requisicoes: 3,
        total_declarado: pesquisas.len(),
        pesquisas,
    })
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
