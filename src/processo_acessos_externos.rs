//! Consulta de disponibilizações de acesso externo, sem executar a ação de liberação.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::{endereco::conferir_endereco_relativo, hrefs_da_barra};
use crate::consulta_do_controlador::menciona_acao;
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, leitura, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::processo_obter::abrir_para_escrever;
use crate::tela_html::{Elemento, HtmlServido, No, arvore};
use crate::visao_do_controle::EnvioHttps;
use crate::{Cli, Domain, Processo, ProcessoAcao};
use anyhow::{Context, ensure};
use serde::Serialize;

pub(crate) mod cancelamento;
pub(crate) mod liberacao;
mod liberacao_oferta;
#[cfg(test)]
mod liberar_acervo;

const ACAO: AcaoDoSei = AcaoDoSei::AcessoExternoGerenciar;
const TITULO: &str = "Lista de Disponibilizações de Acesso Externo";

#[derive(Debug, PartialEq, Eq, Serialize)]
struct AcessoExterno {
    id: String,
    destinatario: String,
    email: String,
    unidade: String,
    liberada_em: String,
    validade: String,
    visualizacao: String,
    cancelada_em: String,
    acoes: Vec<String>,
}

fn link(instalacao: &Instalacao, html: &str, processo: &str) -> anyhow::Result<String> {
    let hrefs = hrefs_da_barra(html)?;
    let mut links = hrefs.iter().filter(|href| menciona_acao(href, ACAO));
    let href = links.next().context("AcessoExternoNaoOferecido")?;
    ensure!(links.next().is_none(), "LinkDeAcessoExternoAmbiguo");
    Ok(conferir_endereco_relativo(
        instalacao, href, ACAO, processo,
    )?)
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn email_protegido(hexa: &str) -> Option<String> {
    let (pares, resto) = hexa.as_bytes().as_chunks::<2>();
    if !resto.is_empty() {
        return None;
    }
    let byte = |[a, b]: &[u8; 2]| {
        u8::try_from(char::from(*a).to_digit(16)? * 16 + char::from(*b).to_digit(16)?).ok()
    };
    let (chave, caracteres) = pares.split_first()?;
    let chave = byte(chave)?;
    let endereco = caracteres
        .iter()
        .map(|par| byte(par).map(|b| b ^ chave))
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(endereco).ok()
}

fn destinatario(celula: Elemento<'_>) -> (String, String) {
    let partes: Vec<_> = celula
        .nos()
        .filter_map(|no| match no {
            No::Texto(texto) => Some(texto.trim().to_owned()),
            No::Elemento(elemento) if !elemento.presente("data-cfemail") => Some(texto(elemento)),
            _ => None,
        })
        .filter(|parte| !parte.is_empty())
        .collect();
    let conteudo = partes.join(" ");
    let email = celula
        .descendentes()
        .filter_map(|no| no.atributo("data-cfemail"))
        .find_map(email_protegido)
        .or_else(|| {
            celula
                .elementos("a")
                .filter_map(|no| no.atributo("href"))
                .find_map(|href| href.strip_prefix("mailto:").map(str::to_owned))
        })
        .or_else(|| {
            conteudo
                .split_whitespace()
                .find(|parte| parte.contains('@'))
                .map(|parte| parte.trim_matches(['(', ')', '<', '>']).to_owned())
        })
        .unwrap_or_default();
    let nome = celula
        .elementos("a")
        .filter_map(|no| no.atributo("title"))
        .find(|titulo| !titulo.trim().is_empty())
        .map_or_else(
            || {
                conteudo
                    .replace(&email, "")
                    .trim_matches(|c: char| c.is_whitespace() || ['(', ')', '-'].contains(&c))
                    .to_owned()
            },
            |titulo| titulo.trim().to_owned(),
        );
    (nome, email)
}

fn id_da_linha(selecao: Elemento<'_>) -> anyhow::Result<&str> {
    let mut ids = selecao
        .elementos("input")
        .filter(|no| no.atributo("type") == Some("checkbox"));
    let id = ids
        .next()
        .and_then(|no| no.atributo("value"))
        .context("AcessoExternoSemIdentidade")?;
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) && ids.next().is_none(),
        "IdentidadeDeAcessoExternoInvalida"
    );
    Ok(id)
}

fn linha(linha: Elemento<'_>) -> anyhow::Result<AcessoExterno> {
    let celulas: Vec<_> = linha.elementos("td").collect();
    let [
        selecao,
        contato,
        unidade,
        inicio,
        validade,
        visualizacao,
        cancelamento,
        acoes,
    ] = celulas.as_slice()
    else {
        anyhow::bail!("LinhaDeAcessoExternoInvalida");
    };
    let id = id_da_linha(*selecao)?;
    let (destinatario, email) = destinatario(*contato);
    let acoes = acoes
        .elementos("img")
        .filter_map(|no| no.atributo("title"))
        .map(str::trim)
        .filter(|titulo| !titulo.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(AcessoExterno {
        id: id.to_owned(),
        destinatario,
        email,
        unidade: texto(*unidade),
        liberada_em: texto(*inicio),
        validade: texto(*validade),
        visualizacao: texto(*visualizacao),
        cancelada_em: texto(*cancelamento),
        acoes,
    })
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    processo: &str,
) -> anyhow::Result<Vec<AcessoExterno>> {
    let dom = arvore(html);
    let mut forms = dom.com_id("frmAcessoExternoGerenciar");
    let form = forms.next().context("FormularioDeAcessoExternoAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDeAcessoExternoInvalido"
    );
    conferir_endereco_relativo(
        instalacao,
        form.atributo("action").context("AcaoDoFormularioAusente")?,
        ACAO,
        processo,
    )?;
    let mut areas = form.com_id("divInfraAreaTabela");
    let area = areas.next().context("AreaDeAcessoExternoAusente")?;
    ensure!(areas.next().is_none(), "AreaDeAcessoExternoAmbigua");
    let mut tabelas = area.elementos("table");
    let Some(tabela) = tabelas.next() else {
        ensure!(
            texto(area).is_empty(),
            "TabelaDeAcessoExternoAusenteOuParcial"
        );
        return Ok(Vec::new());
    };
    ensure!(tabelas.next().is_none(), "TabelaDeAcessoExternoAmbigua");
    let mut legendas = tabela.elementos("caption");
    let legenda = texto(legendas.next().context("LegendaDeAcessoExternoAusente")?);
    ensure!(
        legenda.starts_with(&format!("{TITULO} (")) && legendas.next().is_none(),
        "LegendaDeAcessoExternoInvalida"
    );
    let total = crate::legenda::ler_legenda(&legenda)?.total;
    let mut totais = form.com_id("hdnInfraNroItens");
    let oculto = totais
        .next()
        .and_then(|no| no.atributo("value"))
        .context("TotalDeAcessosExternosAusente")?
        .parse::<usize>()?;
    ensure!(
        total == oculto && totais.next().is_none(),
        "TotalDeAcessosExternosDivergente"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("CabecalhoDeAcessoExternoAusente")?;
    let colunas: Vec<_> = cabecalho.elementos("th").map(texto).collect();
    ensure!(
        colunas
            == [
                "",
                "Destinatário",
                "Unidade",
                "Disponibilização",
                "Validade",
                "Visualização",
                "Cancelamento",
                "Ações"
            ],
        "ColunasDeAcessoExternoInvalidas"
    );
    let itens = linhas.map(linha).collect::<anyhow::Result<Vec<_>>>()?;
    let ids: std::collections::HashSet<_> = itens.iter().map(|item| &item.id).collect();
    ensure!(
        itens.len() == total && ids.len() == total,
        "ListaDeAcessoExternoIncompleta"
    );
    Ok(itens)
}

pub(crate) fn tentar_ler(cli: &Cli) -> Option<anyhow::Result<()>> {
    let Domain::Processo(Processo {
        acao: Some(ProcessoAcao::AcessosExternos { numero }),
        ..
    }) = &cli.command
    else {
        return None;
    };
    Some(com_sessao(cli, |sessao, indice| {
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let (aberto, acoes) = abrir_para_escrever(
            sessao,
            &leitura(numero, cli.unidade.as_deref(), false),
            indice,
            &mut rede,
        )?;
        let processo = aberto.arvore.processo;
        let url = link(&instalacao, &acoes.html_da_arvore, &processo.id)?;
        let (html, _) =
            obter_tela(&mut rede, &acoes.cookie, &url).map_err(|falha| match falha {
                FalhaDaTela::Transporte(erro) => anyhow::Error::new(erro),
                FalhaDaTela::SessaoEncerrada(erro) => anyhow::Error::new(erro),
                FalhaDaTela::Redirecionada => {
                    anyhow::anyhow!("ListaDeAcessosExternosRedirecionada")
                }
            })?;
        let itens = ler(&instalacao, &html, &processo.id)?;
        if cli.json {
            let mut valor = serde_json::json!({
                "processo": processo.nup, "itens": itens, "total": itens.len(),
                "requisicoes": rede.feitas(), "origem": "web",
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{} acessos externos do processo {}",
                itens.len(),
                processo.nup
            );
            for item in &itens {
                println!(
                    "{} | {} | {} | {} | {} | {} | {}",
                    item.id,
                    item.destinatario,
                    item.email,
                    item.unidade,
                    item.liberada_em,
                    item.validade,
                    item.cancelada_em
                );
            }
        }
        Ok(())
    }))
}

#[cfg(test)]
mod acervo;
