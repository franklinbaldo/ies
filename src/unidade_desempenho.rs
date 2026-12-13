//! Leitura da consulta de desempenho publicada pelo SEI.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::paginacao_infra::AlcanceDaLista;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::FalhaTransporte;
use crate::transporte::envio_post::{decodificar_tela_get, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps, TelaAtual};
use anyhow::{Context, ensure};
use serde::Serialize;

mod detalhe;
pub(crate) mod filtros;

const ACAO: AcaoDoSei = AcaoDoSei::GerarEstatisticasDesempenho;
const FORM: &str = "frmEstatisticasDesempenho";
const TABELA: &str = "Tabela de Desempenho de processos no período";
const CONSULTA: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: ACAO,
    formulario: FORM,
    envio: EnvioDoFormulario::BotaoDeEnvio("sbmPesquisar"),
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdTipoProcedimento",
        "hdnTiposProcedimento",
        "hdnInfraSelecoes",
    ],
    campos_ocultos_reescritos: &[],
    campos_usuario: &[
        "txtPeriodoDe",
        "txtPeriodoA",
        "selOrgao",
        "txtTipoProcedimento",
        "chkSinConcluidos",
    ],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDeOrigemDoLink,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "unidade-desempenho-processos: dois POSTs de pesquisa e reabertura do formulário",
    },
};

const CONSULTA_COM_TIPOS: OperacaoDeFormulario = OperacaoDeFormulario {
    campos_ocultos_exigidos: &[
        "hdnInfraTipoPagina",
        "hdnIdTipoProcedimento",
        "hdnInfraSelecoes",
    ],
    campos_ocultos_reescritos: &["hdnTiposProcedimento"],
    ..CONSULTA
};

#[derive(Clone, Copy)]
pub(crate) struct Periodo {
    pub(crate) de: DataCivil,
    pub(crate) ate: DataCivil,
    pub(crate) concluidos: bool,
}

pub(crate) struct ConsultaDesempenho<'a> {
    pub(crate) periodo: Periodo,
    pub(crate) orgao: Option<&'a str>,
    pub(crate) tipos: &'a [String],
    pub(crate) detalhar: bool,
    pub(crate) pagina: Option<u32>,
    pub(crate) todas: bool,
}

#[derive(Serialize)]
struct Item {
    tipo: String,
    quantidade: u64,
    tempo_medio: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    detalhes: Option<detalhe::DetalhamentoItem>,
}

struct ItemLido {
    item: Item,
    url_detalhe: Option<String>,
}

#[derive(Serialize)]
struct Desempenho {
    unidade: String,
    de: String,
    ate: String,
    concluidos: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    orgao: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tipos: Vec<String>,
    total: usize,
    itens: Vec<Item>,
}

pub(crate) fn data_da_cli(s: &str) -> anyhow::Result<DataCivil> {
    DataCivil::ler(s)
        .or_else(|| crate::cli_unidade_aux::data_do_acervo(s).ok())
        .context("Use uma data civil em AAAA-MM-DD ou DD/MM/AAAA")
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn campo<'a>(form: Elemento<'a>, nome: &str, tipo: &str) -> anyhow::Result<Elemento<'a>> {
    let mut controles = form.com_id(nome);
    let controle = controles
        .next()
        .filter(|no| {
            no.nome() == "input"
                && no.atributo("name") == Some(nome)
                && no.atributo("type") == Some(tipo)
        })
        .with_context(|| format!("Campo de desempenho ausente ou inválido: {nome}"))?;
    ensure!(
        controles.next().is_none(),
        "Campo de desempenho ambíguo: {nome}"
    );
    Ok(controle)
}

fn ler_resultado(
    instalacao: &Instalacao,
    html: &HtmlServido,
    periodo: Periodo,
    orgao_esperado: Option<&filtros::OrgaoSelecionado>,
    hdn_tipos_esperado: Option<&str>,
    unidade_id: Option<&str>,
) -> anyhow::Result<Vec<ItemLido>> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORM)?;
    let de = periodo.de.to_string();
    let ate = periodo.ate.to_string();
    ensure!(
        campo(form, "txtPeriodoDe", "text")?.atributo("value") == Some(de.as_str())
            && campo(form, "txtPeriodoA", "text")?.atributo("value") == Some(ate.as_str())
            && campo(form, "chkSinConcluidos", "checkbox")?
                .atributo("checked")
                .is_some()
                == periodo.concluidos,
        "O resultado de desempenho não confirmou os critérios solicitados"
    );
    if let Some(orgao) = orgao_esperado {
        filtros::confirmar_orgao(form, orgao)?;
    }
    if let Some(esperado) = hdn_tipos_esperado {
        let recebido = campo(form, "hdnTiposProcedimento", "hidden")?
            .atributo("value")
            .unwrap_or("");
        ensure!(
            recebido == esperado,
            "A resposta de desempenho não confirmou os tipos selecionados"
        );
    }
    ensure!(
        !crate::paginacao_controle::controles_de_paginacao(html),
        "Paginação de desempenho desconhecida"
    );
    let mut tabelas = form
        .elementos("table")
        .filter(|no| no.atributo("summary") == Some(TABELA));
    let tabela = tabelas
        .next()
        .context("Resultado da consulta de desempenho ausente")?;
    ensure!(tabelas.next().is_none(), "Resultado de desempenho ambíguo");
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("Cabeçalho de desempenho ausente")?;
    ensure!(
        cabecalho
            .elementos("th")
            .map(texto)
            .eq(["Tipo", "Quantidade", "Tempo Médio"]
                .into_iter()
                .map(str::to_owned)),
        "Colunas de desempenho desconhecidas"
    );
    linhas
        .map(|linha| {
            let celulas: Vec<_> = linha.elementos("td").map(texto).collect();
            let [tipo, quantidade, tempo_medio] = celulas.as_slice() else {
                anyhow::bail!("Linha de desempenho com número inesperado de células");
            };
            ensure!(
                !tipo.is_empty() && !tempo_medio.is_empty(),
                "Linha de desempenho incompleta"
            );
            let quantidade = quantidade
                .replace('.', "")
                .parse()
                .context("Quantidade de processos inválida")?;
            let url_detalhe = detalhe::extrair_url_detalhe(instalacao, linha, unidade_id)?;
            Ok(ItemLido {
                item: Item {
                    tipo: tipo.clone(),
                    quantidade,
                    tempo_medio: tempo_medio.clone(),
                    detalhes: None,
                },
                url_detalhe,
            })
        })
        .collect()
}

pub(crate) fn link_do_menu(instalacao: &Instalacao, html: &HtmlServido) -> anyhow::Result<String> {
    use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
    use crate::consulta_do_controlador::menciona_acao;
    let dom = arvore(html);
    let mut links = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = links
        .next()
        .context("Menu de desempenho indisponível na unidade ativa")?;
    ensure!(links.next().is_none(), "Menu de desempenho ambíguo");
    conferir_endereco_relativo_por(instalacao, href, ACAO, "acao", ACAO.como_na_url())
        .context("Endereço inválido no menu de desempenho")
}

fn ler_formulario(
    instalacao: &Instalacao,
    url: &str,
    cookie: &CookieDaSessao,
    envio: &mut impl EnvioDoControle,
) -> Result<TelaAtual, FalhaTransporte> {
    let (html, mime) = decodificar_tela_get(instalacao, url, envio.get(url, cookie.valor()?)?)?;
    Ok(TelaAtual {
        url: url.to_owned(),
        html,
        mime,
    })
}

fn formulario_do_desempenho(
    instalacao: &Instalacao,
    tela: &TelaAtual,
    unidade: &str,
    periodo: Periodo,
    orgao_valor: &str,
    tipos_hdn: Option<&str>,
) -> anyhow::Result<SubmissaoDerivada> {
    let de = periodo.de.to_string();
    let ate = periodo.ate.to_string();
    let mut campos = vec![
        ("txtPeriodoDe", de.as_str()),
        ("txtPeriodoA", ate.as_str()),
        ("selOrgao", orgao_valor),
        ("txtTipoProcedimento", ""),
    ];
    if let Some(hdn) = tipos_hdn {
        campos.push(("hdnTiposProcedimento", hdn));
    }
    if periodo.concluidos {
        campos.push(("chkSinConcluidos", "on"));
    }
    let tela_servida = TelaServida {
        url: &tela.url,
        html: &tela.html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&tela.mime)
            .context("Codificação do formulário de desempenho não suportada")?,
    };
    let operacao = if tipos_hdn.is_some() {
        &CONSULTA_COM_TIPOS
    } else {
        &CONSULTA
    };
    Ok(derivar_submissao(
        operacao,
        instalacao,
        &tela_servida,
        Some(unidade),
        &campos,
    )?)
}

fn ler_via(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_esperada: Option<&str>,
    consulta: &ConsultaDesempenho<'_>,
    colheita: &Colheita<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Desempenho> {
    let periodo = consulta.periodo;
    ensure!(
        periodo.de <= periodo.ate,
        "A data inicial deve anteceder ou igualar a data final"
    );
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let guardado = colheita.tentar_lista(
        ACAO,
        unidade_esperada,
        |url| ler_formulario(&instalacao, url, cookie, envio),
        |tela, unidade| {
            if crate::controle_contexto::unidade_html(&arvore(&tela.html)).ok()?? != unidade {
                return None;
            }
            let base =
                formulario_do_desempenho(&instalacao, &tela, unidade, periodo, "", None).ok()?;
            for chave in ["infra_sistema", "infra_unidade_atual"] {
                if id_decimal(&tela.url, chave).ok()? != id_decimal(base.url(), chave).ok()? {
                    return None;
                }
            }
            Some(tela)
        },
    )?;
    let (unidade, tela) = if let Some(guardado) = guardado {
        guardado
    } else {
        let controle = ler_tela_via(url_controle, cookie, origem, |url, cookie| {
            envio.get(url, cookie)
        })?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_esperada.is_none_or(|esperada| esperada == unidade),
            "Unidade ativa diferente da solicitada"
        );
        colheita.colher(&controle.html, Some(&controle.mime));
        let url = link_do_menu(&instalacao, &controle.html)?;
        let tela = ler_formulario(&instalacao, &url, cookie, envio)?;
        (unidade, tela)
    };
    let unidade_id = id_decimal(&tela.url, "infra_unidade_atual")
        .ok()
        .map(str::to_owned);
    let orgao_sel = consulta
        .orgao
        .map(|solicitado| filtros::resolver_orgao(&tela.html, FORM, solicitado))
        .transpose()?;
    let tipos_sel = filtros::resolver_tipos(
        &instalacao,
        &tela.url,
        &tela.html,
        &tela.mime,
        cookie.valor()?,
        consulta.tipos,
        envio,
    )?;
    let tipos_hdn = (!tipos_sel.is_empty()).then(|| filtros::codificar_tipos_hdn(&tipos_sel));
    let submissao = formulario_do_desempenho(
        &instalacao,
        &tela,
        &unidade,
        periodo,
        orgao_sel.as_ref().map_or("", |o| o.valor.as_str()),
        tipos_hdn.as_deref(),
    )?;
    let RespostaDoEnvio::Html(html) =
        enviar_submissao_via(submissao, cookie, |post, cookie| envio.post(post, cookie))?
    else {
        anyhow::bail!("A consulta de desempenho retornou um redirecionamento");
    };
    let itens_lidos = ler_resultado(
        &instalacao,
        &html,
        periodo,
        orgao_sel.as_ref(),
        tipos_hdn.as_deref(),
        unidade_id.as_deref(),
    )?;
    let alcance = AlcanceDaLista::de_opcoes(consulta.pagina, consulta.todas);
    let mut itens = Vec::with_capacity(itens_lidos.len());
    for mut item in itens_lidos {
        if consulta.detalhar {
            if let Some(url_detalhe) = item.url_detalhe {
                item.item.detalhes = Some(detalhe::coletar_detalhe(
                    &instalacao,
                    cookie,
                    &unidade,
                    &url_detalhe,
                    alcance,
                    envio,
                )?);
            } else if item.item.quantidade > 0 {
                anyhow::bail!("Linha de desempenho sem link de detalhamento");
            }
        }
        itens.push(item.item);
    }
    Ok(Desempenho {
        unidade,
        de: periodo.de.to_string(),
        ate: periodo.ate.to_string(),
        concluidos: periodo.concluidos,
        orgao: orgao_sel.map(|o| o.sigla),
        tipos: tipos_sel.into_iter().map(|t| t.descricao).collect(),
        total: itens.len(),
        itens,
    })
}

pub(crate) fn executar(
    unidade: Option<&str>,
    json: bool,
    consulta: ConsultaDesempenho<'_>,
) -> anyhow::Result<()> {
    ensure!(
        consulta.periodo.de <= consulta.periodo.ate,
        "A data inicial deve anteceder ou igualar a data final"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let resultado = ler_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        &consulta,
        &colheita,
        &mut EnvioHttps,
    )?;
    if json {
        println!("{}", serde_json::to_string(&resultado)?);
    } else {
        let criterio = if resultado.concluidos {
            "Somente concluídos"
        } else {
            "Sem filtro de concluídos"
        };
        let rotulo = if resultado.total == 1 {
            "tipo de processo retornado"
        } else {
            "tipos de processo retornados"
        };
        println!(
            "Desempenho em {} de {} a {}. {}. {} {}.",
            resultado.unidade, resultado.de, resultado.ate, criterio, resultado.total, rotulo
        );
        if let Some(orgao) = resultado.orgao.as_deref() {
            println!("Órgão: {orgao}");
        }
        if !resultado.tipos.is_empty() {
            println!("Tipos: {}", resultado.tipos.join("; "));
        }
        for item in resultado.itens {
            println!("{} | {} | {}", item.tipo, item.quantidade, item.tempo_medio);
            if let Some(det) = item.detalhes {
                println!(
                    "  Detalhamento: {} registro(s) declarado(s), {} carregado(s)",
                    det.total_declarado,
                    det.processos.len()
                );
                for proc_det in det.processos {
                    println!(
                        "  {} | {} | {} | {}",
                        proc_det.processo, proc_det.abertura, proc_det.conclusao, proc_det.tempo
                    );
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
