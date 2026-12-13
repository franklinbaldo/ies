use crate::Cli;
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::instalacao::Instalacao;
use crate::legenda::{Legenda, ler_legenda};
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::processo_concluir_cli::com_sessao_referencias;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{
    contagem::ContagemDeRequisicoes,
    envio_post::{enviar_post, ler_tela_contada},
};
use anyhow::{Context, ensure};
use serde::Serialize;

const PAGINAR: crate::formulario_web::OperacaoDeFormulario =
    crate::formulario_web::OperacaoDeFormulario {
        acao: AcaoDoSei::LixeiraListar,
        formulario: "frmLixeiraLista",
        envio: crate::formulario_web::EnvioDoFormulario::SubmitPorScript,
        campos_ocultos_exigidos: &[PAGINA_ATUAL],
        campos_ocultos_reescritos: &[PAGINA_ATUAL],
        campos_usuario: &[],
        resultado: crate::formulario_web::ResultadoDoEnvio::ConferidoPorLeituraPosterior,
        unidade: crate::formulario_web::ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
        efeito: crate::formulario_web::EfeitoAvaliado::AlteraEstadoDaSessao {
            o_que: crate::formulario_web::EstadoDeSessao::PaginaOuFiltroLembrado,
        },
    };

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

fn ler_pagina_lixeira(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
    unidade: &str,
) -> anyhow::Result<(Legenda, Vec<Item>)> {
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
    let total_visivel: usize = campo_total
        .atributo("value")
        .context("TotalDaLixeiraAusente")?
        .parse()?;
    ensure!(totais.next().is_none(), "TotalDaLixeiraAmbiguo");
    let mut areas = form.com_id("divInfraAreaTabela");
    if total_visivel == 0
        && campo_total.atributo("type") == Some("hidden")
        && areas.next().is_some_and(|area| {
            area.nome() == "div" && area.filhos().next().is_none() && area.texto().trim().is_empty()
        })
        && areas.next().is_none()
        && form.elementos("table").next().is_none()
    {
        return Ok((
            Legenda {
                total: 0,
                faixa: None,
            },
            Vec::new(),
        ));
    }
    let mut tabelas = form.elementos("table").filter(|t| {
        t.elementos("caption")
            .any(|no| no.texto().trim().starts_with("Lista de Lixeira ("))
    });
    let tabela = tabelas.next().context("TabelaDaLixeiraAusenteOuParcial")?;
    ensure!(tabelas.next().is_none(), "TabelaDaLixeiraAmbigua");
    let mut captions = tabela.elementos("caption");
    let caption = captions.next().context("TabelaDaLixeiraAusenteOuParcial")?;
    ensure!(captions.next().is_none(), "TabelaDaLixeiraAusenteOuParcial");
    let legenda = ler_legenda(&caption.texto()).context("LegendaDaLixeiraInvalida")?;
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
    ensure!(itens.len() == total_visivel, "TotalDaLixeiraDivergente");
    if let Some(faixa) = &legenda.faixa {
        ensure!(
            faixa.inicio > 0
                && faixa.fim >= faixa.inicio
                && faixa.fim <= legenda.total
                && (faixa.fim - faixa.inicio + 1) == itens.len(),
            "TotalDaLixeiraDivergente"
        );
    } else {
        ensure!(itens.len() == legenda.total, "TotalDaLixeiraDivergente");
    }
    Ok((legenda, itens))
}

#[cfg(test)]
fn ler(
    instalacao: &Instalacao,
    html: &HtmlServido,
    id: &str,
    unidade: &str,
) -> anyhow::Result<Vec<Item>> {
    ler_pagina_lixeira(instalacao, html, id, unidade).map(|(_, itens)| itens)
}

pub(crate) fn executar(cli: &Cli, pagina: Option<u32>, todas: bool) -> anyhow::Result<()> {
    let alcance = AlcanceDaLista::de_opcoes(pagina, todas);
    com_sessao_referencias(cli, |_, indice, referencias| {
        let colheita = Colheita::das_referencias(indice, referencias);
        let mut contagem = ContagemDeRequisicoes::default();
        let guardada = colheita.tentar_lista(
            AcaoDoSei::LixeiraListar,
            cli.unidade.as_deref(),
            |url| ler_tela_contada(referencias, url, &mut contagem),
            |tela, unidade| {
                let instalacao = Instalacao::interpretar(referencias.origem())?;
                let id = id_da_unidade(referencias.url_do_controle()).ok()?;
                let (legenda, itens) =
                    ler_pagina_lixeira(&instalacao, &tela.html, id, unidade).ok()?;
                Some((tela, id.to_owned(), legenda, itens))
            },
        )?;
        let (unidade, id_unidade, tela, legenda, itens) = match guardada {
            Some((unidade, (tela, id, legenda, itens))) => (unidade, id, tela, legenda, itens),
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
                let id = id_da_unidade(&controle.url)?.to_owned();
                let url = link(&controle.instalacao, &controle.html, &id)?;
                let tela = ler_tela_contada(referencias, &url, &mut contagem)?;
                let (legenda, itens) =
                    ler_pagina_lixeira(&controle.instalacao, &tela.html, &id, &unidade)?;
                colheita.colher(&controle.html, Some(&controle.mime));
                (unidade, id, tela, legenda, itens)
            }
        };
        let instalacao = tela.instalacao.clone();
        let resultado = coletar_alcance(
            &PAGINAR,
            &instalacao,
            referencias.cookie(),
            &unidade,
            alcance,
            TelaPaginavel {
                url: tela.url,
                mime: tela.mime,
                html: tela.html,
            },
            legenda,
            itens,
            |html| ler_pagina_lixeira(&instalacao, html, &id_unidade, &unidade),
            |submissao, cookie| {
                contagem.registrar();
                enviar_post(submissao, cookie)
            },
            None,
        )?;
        if cli.json {
            let mut valor = serde_json::json!({
                "unidade": unidade,
                "itens": resultado.itens,
                "total": resultado.itens.len(),
                "total_declarado": resultado.total_declarado,
                "origem": "web",
                "requisicoes": contagem.total(),
            });
            if let Some(objeto) = valor.as_object_mut() {
                if let Some(faixa) = &resultado.faixa_observada {
                    objeto.insert("faixa_observada".to_owned(), serde_json::json!(faixa));
                }
                if let Some(pagina_atual) = resultado.pagina_atual {
                    objeto.insert("pagina_atual".to_owned(), serde_json::json!(pagina_atual));
                }
            }
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            if let Some(pagina_atual) = resultado.pagina_atual {
                println!(
                    "{} item(ns) na lixeira da unidade {unidade} (página {pagina_atual} de {} declarados)",
                    resultado.itens.len(),
                    resultado.total_declarado
                );
            } else if resultado.total_declarado != resultado.itens.len() {
                println!(
                    "{} item(ns) na lixeira da unidade {unidade} (de {} declarados)",
                    resultado.itens.len(),
                    resultado.total_declarado
                );
            } else {
                println!(
                    "{} item(ns) na lixeira da unidade {unidade}",
                    resultado.itens.len()
                );
            }
            for item in resultado.itens {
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
