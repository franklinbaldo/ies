//! Lista de controles de prazo publicada pelo SEI para a unidade ativa.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::id_decimal;
use crate::instalacao::Instalacao;
use crate::legenda::{Faixa, Legenda, ler_legenda};
use crate::paginacao_infra::{AlcanceDaLista, PAGINA_ATUAL, TelaPaginavel, coletar_alcance};
use crate::tela_html::{Elemento, HtmlServido, arvore, lista_vazia_sem_tabela};
use crate::transporte::contagem::ContagemDeRequisicoes;
use crate::transporte::envio_post::{decodificar_tela_get, enviar_post, ler_tela_via};
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use crate::unidade_retornos::DataCivil;
use anyhow::{Context, ensure};
use serde::Serialize;
use std::collections::HashSet;
use std::io::Read;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Prazo {
    id: String,
    processo: String,
    usuario: String,
    data_programada: String,
    prazo_restante: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_conclusao: Option<String>,
}

#[derive(Serialize)]
struct Lista {
    unidade: String,
    requisicoes: usize,
    total_declarado: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    faixa_observada: Option<Faixa>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina_atual: Option<usize>,
    itens: Vec<Prazo>,
}

const LISTAR: AcaoDoSei = AcaoDoSei::ControlePrazoListar;
const FORMULARIO: &str = "frmControlePrazoLista";
const PAGINAR: crate::formulario_web::OperacaoDeFormulario =
    crate::formulario_web::OperacaoDeFormulario {
        acao: LISTAR,
        formulario: FORMULARIO,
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

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<(Legenda, Vec<Prazo>)> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO)?;
    let mut tabelas = form.elementos("table").filter(|tabela| {
        tabela
            .elementos("caption")
            .any(|c| texto(c).starts_with("Lista de Controles de Prazos ("))
    });
    let tabela = match tabelas.next() {
        Some(tabela) => tabela,
        None if lista_vazia_sem_tabela(form) => {
            return Ok((
                Legenda {
                    total: 0,
                    faixa: None,
                },
                Vec::new(),
            ));
        }
        None => anyhow::bail!("Tabela de prazos ausente"),
    };
    ensure!(tabelas.next().is_none(), "Tabela de prazos ambígua");
    let mut captions = tabela.elementos("caption");
    let legenda = ler_legenda(&texto(
        captions.next().context("Legenda de prazos ausente")?,
    ))?;
    ensure!(captions.next().is_none(), "Legenda de prazos ambígua");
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
    let nomes = colunas.next().context("Cabeçalho de prazos ausente")?;
    ensure!(colunas.next().is_none(), "Cabeçalho de prazos ambíguo");
    let posicao = |esperado| {
        let mut achados = nomes
            .iter()
            .enumerate()
            .filter(|(_, nome)| nome.as_str() == esperado);
        let (posicao, _) = achados
            .next()
            .with_context(|| format!("Coluna ausente: {esperado}"))?;
        ensure!(achados.next().is_none(), "Coluna repetida: {esperado}");
        Ok(posicao)
    };
    let processo = posicao("Processo")?;
    let usuario = posicao("Usuário")?;
    let data = posicao("Data Programada")?;
    let restante = posicao("Prazo Restante")?;
    let conclusao = posicao("Data Conclusão")?;
    let mut itens = Vec::new();
    let mut ids = HashSet::new();
    for linha in tabela.elementos("tr") {
        let celulas: Vec<_> = linha.filhos().filter(|n| n.nome() == "td").collect();
        if celulas.is_empty() {
            continue;
        }
        ensure!(celulas.len() == nomes.len(), "Linha de prazo incompleta");
        let mut caixas = linha
            .elementos("input")
            .filter(|n| n.atributo("type") == Some("checkbox"));
        let id = caixas
            .next()
            .and_then(|n| n.atributo("value"))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("Identidade do prazo ausente")?;
        ensure!(
            caixas.next().is_none() && ids.insert(id.to_owned()),
            "Identidade de prazo ambígua"
        );
        let celula = |pos| {
            celulas
                .get(pos)
                .copied()
                .map(texto)
                .context("Célula do prazo ausente")
        };
        let numero = celula(processo)?;
        let responsavel = celula(usuario)?;
        let programada = celula(data)?;
        let data_conclusao = celula(conclusao)?;
        ensure!(
            !numero.is_empty() && !responsavel.is_empty(),
            "Processo ou usuário ausente no prazo"
        );
        ensure!(
            DataCivil::ler(&programada).is_some(),
            "Data programada inválida"
        );
        ensure!(
            data_conclusao.is_empty() || DataCivil::ler(&data_conclusao).is_some(),
            "Data de conclusão inválida"
        );
        itens.push(Prazo {
            id: id.to_owned(),
            processo: numero,
            usuario: responsavel,
            data_programada: programada,
            prazo_restante: celula(restante)?
                .parse()
                .context("Prazo restante inválido")?,
            data_conclusao: (!data_conclusao.is_empty()).then_some(data_conclusao),
        });
    }
    let quantidade = match &legenda.faixa {
        Some(f) if f.inicio > 0 && f.fim >= f.inicio && f.fim <= legenda.total => {
            f.fim - f.inicio + 1
        }
        Some(_) => anyhow::bail!("Faixa de prazos inválida"),
        None => legenda.total,
    };
    ensure!(itens.len() == quantidade, "Contagem de prazos divergente");
    Ok((legenda, itens))
}

fn ler_guardada(
    instalacao: &Instalacao,
    html: &HtmlServido,
    url: &str,
    esperada: &str,
) -> Option<(Legenda, Vec<Prazo>)> {
    let dom = arvore(html);
    if crate::controle_contexto::unidade_html(&dom).ok()?? != esperada {
        return None;
    }
    let form = crate::formulario_web::localizar_formulario(&dom, FORMULARIO).ok()?;
    let action = form.atributo("action")?;
    let unidade = id_decimal(url, "infra_unidade_atual").ok()?;
    let sistema = id_decimal(url, "infra_sistema").ok()?;
    let endereco =
        conferir_endereco_relativo_por(instalacao, action, LISTAR, "infra_unidade_atual", unidade)
            .ok()?;
    if id_decimal(&endereco, "infra_sistema") != Ok(sistema) {
        return None;
    }
    ler_pagina(html).ok()
}

#[cfg(test)]
fn ler_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    colheita: &Colheita<'_>,
    get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    ler_via_com_alcance(
        url_controle,
        origem,
        cookie,
        unidade_pedida,
        AlcanceDaLista::Padrao,
        colheita,
        get,
        enviar_post,
    )
}

#[allow(clippy::too_many_arguments)]
fn ler_via_com_alcance<R: Read, P: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade_pedida: Option<&str>,
    alcance: AlcanceDaLista,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
    mut post: impl FnMut(
        crate::formulario_web::SubmissaoDerivada,
        &str,
    ) -> Result<crate::formulario_web::RespostaDoPost<P>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let instalacao = Instalacao::interpretar(origem).ok_or(FalhaTransporte::OrigemNaoAutorizada)?;
    let mut requisicoes = ContagemDeRequisicoes::default();
    let mut get = |url: &str, cookie: &str| {
        requisicoes.registrar();
        get(url, cookie)
    };
    let guardada = colheita.tentar_lista(
        LISTAR,
        unidade_pedida,
        |url| {
            let (html, mime) = decodificar_tela_get(&instalacao, url, get(url, cookie.valor()?)?)?;
            Ok((url.to_owned(), mime, html))
        },
        |(url, mime, html), unidade| {
            ler_guardada(&instalacao, &html, &url, unidade)
                .map(|(legenda, itens)| (TelaPaginavel { url, mime, html }, legenda, itens))
        },
    )?;
    let (unidade, tela, legenda, itens) = if let Some((unidade, guardada)) = guardada {
        (unidade, guardada.0, guardada.1, guardada.2)
    } else {
        let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
        ensure!(
            unidade_pedida.is_none_or(|u| u == unidade),
            "Unidade inesperada"
        );
        colheita.colher(&controle.html, Some(&controle.mime));
        let url = crate::processo_prazo_cli::link_da_lista(&controle.html, origem)?;
        let (html, mime) = decodificar_tela_get(&instalacao, &url, get(&url, cookie.valor()?)?)?;
        ensure!(
            crate::controle_contexto::unidade_publicada_compativel(&arvore(&html), &unidade)?,
            "Unidade inesperada na lista de prazos"
        );
        let (legenda, itens) = ler_pagina(&html)?;
        (unidade, TelaPaginavel { url, mime, html }, legenda, itens)
    };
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
        |submissao, c| {
            requisicoes.registrar();
            post(submissao, c)
        },
        Some(|p: &Prazo| p.id.as_str()),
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

pub(super) fn executar(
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
    let lista = ler_via_com_alcance(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        unidade,
        alcance,
        &colheita,
        transporte::get_https,
        enviar_post,
    )?;
    if json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        if let Some(pagina_atual) = lista.pagina_atual {
            println!(
                "Prazos em {} (página {pagina_atual}): {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        } else {
            println!(
                "Prazos em {}: {} na página de {} declarados. {} requisição(ões).",
                lista.unidade,
                lista.itens.len(),
                lista.total_declarado,
                lista.requisicoes,
            );
        }
        for prazo in lista.itens {
            let conclusao = prazo.data_conclusao.as_deref().unwrap_or("—");
            println!(
                "{} | {} | {} | prazo restante: {} | conclusão: {conclusao}",
                prazo.processo, prazo.usuario, prazo.data_programada, prazo.prazo_restante
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "unidade_prazos_cli/acervo.rs"]
mod acervo;
