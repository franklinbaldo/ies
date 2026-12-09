use crate::Cli;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::instalacao::Instalacao;
use crate::processo_concluir_cli::com_sessao_referencias;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{contagem::ContagemDeRequisicoes, envio_post::ler_tela_contada};
use anyhow::{Context, ensure};
use serde::Serialize;

#[derive(Serialize)]
struct Item {
    data: String,
    operacao: String,
    processo: String,
    documento: String,
    identificacao: String,
    unidade: String,
}

fn id_da_unidade(url: &str) -> anyhow::Result<&str> {
    let (_, consulta) = url.split_once('?').context("ControleSemConsulta")?;
    let consulta = ConsultaDoControlador::ler(consulta)?;
    let id = consulta.unico("infra_unidade_atual")?;
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "UnidadeDoControleInvalida"
    );
    Ok(id)
}

fn conferir_url(instalacao: &Instalacao, href: &str, id: &str) -> anyhow::Result<String> {
    Ok(conferir_endereco_relativo_por(
        instalacao,
        href,
        AcaoDoSei::LixeiraListar,
        "infra_unidade_atual",
        id,
    )?)
}

pub(crate) fn link(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
) -> anyhow::Result<String> {
    let dom = arvore(html);
    let mut links = dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, AcaoDoSei::LixeiraListar));
    let href = links.next().context("LixeiraNaoOferecida")?;
    ensure!(links.next().is_none(), "LinkDaLixeiraAmbiguo");
    conferir_url(instalacao, href, id)
}

fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
    unidade: &str,
) -> anyhow::Result<Vec<Item>> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade),
        "UnidadeDaLixeiraDivergente"
    );
    let mut forms = dom.com_id("frmLixeiraLista");
    let form = forms.next().context("FormularioDaLixeiraAusente")?;
    ensure!(
        form.nome() == "form" && forms.next().is_none(),
        "FormularioDaLixeiraInvalido"
    );
    conferir_url(
        instalacao,
        form.atributo("action").context("AcaoDaLixeiraAusente")?,
        id,
    )?;
    let mut totais = form.com_id("hdnInfraNroItens");
    let campo_total = totais
        .next()
        .filter(|no| no.nome() == "input")
        .context("TotalDaLixeiraAusente")?;
    let total: usize = campo_total
        .atributo("value")
        .context("TotalDaLixeiraAusente")?
        .parse()?;
    ensure!(totais.next().is_none(), "TotalDaLixeiraAmbiguo");
    let mut areas = form.com_id("divInfraAreaTabela");
    if total == 0
        && campo_total.atributo("type") == Some("hidden")
        && areas.next().is_some_and(|area| {
            area.nome() == "div" && area.filhos().next().is_none() && area.texto().trim().is_empty()
        })
        && areas.next().is_none()
        && form.elementos("table").next().is_none()
    {
        return Ok(Vec::new());
    }
    let palavra = if total == 1 { "registro" } else { "registros" };
    let legenda = format!("Lista de Lixeira ({total} {palavra}):");
    let mut tabelas = form.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|no| no.texto().trim() == legenda)
    });
    let tabela = tabelas.next().context("TabelaDaLixeiraAusenteOuParcial")?;
    ensure!(tabelas.next().is_none(), "TabelaDaLixeiraAmbigua");
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("CabecalhoDaLixeiraAusente")?;
    let colunas: Vec<_> = cabecalho
        .elementos("th")
        .map(|no| no.texto().trim().to_owned())
        .collect();
    ensure!(
        colunas
            == [
                "",
                "Data",
                "Operação",
                "Processo",
                "Documento",
                "Identificação",
                "Unidade",
                "Ações"
            ],
        "ColunasDaLixeiraInvalidas"
    );
    let mut itens = Vec::new();
    for linha in linhas {
        let celulas: Vec<_> = linha
            .elementos("td")
            .map(|no| no.texto().trim().to_owned())
            .collect();
        let [
            _,
            data,
            operacao,
            processo,
            documento,
            identificacao,
            unidade,
            _,
        ] = celulas.as_slice()
        else {
            anyhow::bail!("LinhaDaLixeiraInvalida");
        };
        itens.push(Item {
            data: data.clone(),
            operacao: operacao.clone(),
            processo: processo.clone(),
            documento: documento.clone(),
            identificacao: identificacao.clone(),
            unidade: unidade.clone(),
        });
    }
    ensure!(itens.len() == total, "TotalDaLixeiraDivergente");
    Ok(itens)
}

pub(crate) fn executar(cli: &Cli) -> anyhow::Result<()> {
    com_sessao_referencias(cli, |_, indice, referencias| {
        let colheita = Colheita::das_referencias(indice, referencias);
        let mut contagem = ContagemDeRequisicoes::default();
        let guardada = colheita.tentar_lista(
            AcaoDoSei::LixeiraListar,
            cli.unidade.as_deref(),
            |url| ler_tela_contada(referencias, url, &mut contagem).map(|tela| tela.html),
            |html, unidade| {
                let instalacao = Instalacao::interpretar(referencias.origem())?;
                let id = id_da_unidade(referencias.url_do_controle()).ok()?;
                ler(&instalacao, &html, id, unidade).ok()
            },
        )?;
        let (unidade, itens) = match guardada {
            Some(lida) => lida,
            None => {
                let controle =
                    ler_tela_contada(referencias, referencias.url_do_controle(), &mut contagem)?;
                let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
                ensure!(
                    cli.unidade
                        .as_deref()
                        .is_none_or(|esperada| esperada == unidade),
                    "UnidadeDoControleDivergente"
                );
                let id = id_da_unidade(&controle.url)?;
                let url = link(&controle.instalacao, &controle.html, id)?;
                let tela = ler_tela_contada(referencias, &url, &mut contagem)?;
                let itens = ler(&controle.instalacao, &tela.html, id, &unidade)?;
                colheita.colher(&controle.html, Some(&controle.mime));
                (unidade, itens)
            }
        };
        if cli.json {
            let mut valor = serde_json::json!({
                "unidade": unidade, "itens": itens, "total": itens.len(), "origem": "web", "requisicoes": contagem.total(),
            });
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!("{} item(ns) na lixeira da unidade {unidade}", itens.len());
            for item in itens {
                println!(
                    "{} | {} | {} | {} | {} | {}",
                    item.data,
                    item.operacao,
                    item.processo,
                    item.documento,
                    item.identificacao,
                    item.unidade
                );
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod acervo;

#[cfg(test)]
mod tests;
