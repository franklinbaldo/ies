//! Leitura da consulta de desempenho publicada pelo SEI.
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::unidade_retornos::DataCivil;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, ensure};
use serde::Serialize;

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

#[derive(Clone, Copy)]
pub(crate) struct Periodo {
    pub(crate) de: DataCivil,
    pub(crate) ate: DataCivil,
    pub(crate) concluidos: bool,
}

#[derive(Serialize)]
struct Item {
    tipo: String,
    quantidade: u64,
    tempo_medio: String,
}

#[derive(Serialize)]
struct Desempenho {
    unidade: String,
    de: String,
    ate: String,
    concluidos: bool,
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

fn ler_resultado(html: &HtmlServido, periodo: Periodo) -> anyhow::Result<Vec<Item>> {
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
            Ok(Item {
                tipo: tipo.clone(),
                quantidade,
                tempo_medio: tempo_medio.clone(),
            })
        })
        .collect()
}

fn ler_via(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_esperada: Option<&str>,
    periodo: Periodo,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Desempenho> {
    use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
    use crate::consulta_do_controlador::menciona_acao;
    ensure!(
        periodo.de <= periodo.ate,
        "A data inicial deve anteceder ou igualar a data final"
    );
    let controle = ler_tela_via(url_controle, cookie, origem, |url, cookie| {
        envio.get(url, cookie)
    })?;
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade_esperada.is_none_or(|esperada| esperada == unidade),
        "Unidade ativa diferente da solicitada"
    );
    let dom = arvore(&controle.html);
    let mut links = dom
        .elementos("a")
        .filter_map(|a| a.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO));
    let href = links
        .next()
        .context("Menu de desempenho indisponível na unidade ativa")?;
    ensure!(links.next().is_none(), "Menu de desempenho ambíguo");
    let url = conferir_endereco_relativo_por(
        &controle.instalacao,
        href,
        ACAO,
        "acao",
        ACAO.como_na_url(),
    )
    .context("Endereço inválido no menu de desempenho")?;
    // O link já passou pela conferência da instalação, da ação e do hash.
    let resposta = envio.get(&url, cookie.valor()?)?;
    let mime = resposta.mime.clone();
    let html = crate::transporte::decodificar_resposta(resposta)?;
    let de = periodo.de.to_string();
    let ate = periodo.ate.to_string();
    let mut campos = vec![
        ("txtPeriodoDe", de.as_str()),
        ("txtPeriodoA", ate.as_str()),
        ("selOrgao", ""),
        ("txtTipoProcedimento", ""),
    ];
    if periodo.concluidos {
        campos.push(("chkSinConcluidos", "on"));
    }
    let tela_servida = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
            .context("Codificação do formulário de desempenho não suportada")?,
    };
    let submissao = derivar_submissao(
        &CONSULTA,
        &controle.instalacao,
        &tela_servida,
        Some(&unidade),
        &campos,
    )?;
    let RespostaDoEnvio::Html(html) =
        enviar_submissao_via(submissao, cookie, |post, cookie| envio.post(post, cookie))?
    else {
        anyhow::bail!("A consulta de desempenho retornou um redirecionamento");
    };
    let itens = ler_resultado(&html, periodo)?;
    Ok(Desempenho {
        unidade,
        de,
        ate,
        concluidos: periodo.concluidos,
        total: itens.len(),
        itens,
    })
}

pub(crate) fn executar(unidade: Option<&str>, json: bool, periodo: Periodo) -> anyhow::Result<()> {
    ensure!(
        periodo.de <= periodo.ate,
        "A data inicial deve anteceder ou igualar a data final"
    );
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let resultado = ler_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        periodo,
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
        for item in resultado.itens {
            println!("{} | {} | {}", item.tipo, item.quantidade, item.tempo_medio);
        }
    }
    Ok(())
}

#[cfg(test)]
mod acervo;
