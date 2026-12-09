//! Histórico de acessos publicado para o usuário da sessão.
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::indice_local::IndiceLocal;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::transporte::envio_post::ler_tela_via;
use crate::transporte::sessao::{CookieDaSessao, ReferenciasDaSessao};
use crate::transporte::{self, FalhaTransporte, RespostaWeb};
use anyhow::{Context, ensure};
use serde::Serialize;
use std::io::Read;
use std::net::IpAddr;

#[derive(Serialize)]
struct Acesso {
    data_hora: String,
    navegador: String,
    ip: String,
}

#[derive(Serialize)]
struct Lista {
    total_declarado: usize,
    itens: Vec<Acesso>,
}

fn texto(no: Elemento<'_>) -> String {
    no.texto().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn ler_pagina(html: &HtmlServido) -> anyhow::Result<Lista> {
    let dom = arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmInfraAcessoUsuarioLista")?;
    let mut tabelas = form.elementos("table");
    let tabela = tabelas.next().context("Tabela de acessos ausente")?;
    ensure!(
        tabelas.next().is_none() && tabela.atributo("summary") == Some("Tabela de Acessos."),
        "Tabela de acessos inesperada"
    );
    let mut legendas = tabela.elementos("caption");
    let legenda = texto(legendas.next().context("Legenda de acessos ausente")?);
    ensure!(
        legendas.next().is_none() && legenda.starts_with("Lista de acessos ("),
        "Legenda de acessos inesperada"
    );
    let legenda = crate::legenda::ler_legenda(&legenda)?;
    ensure!(
        legenda.faixa.is_none(),
        "Consulta de acessos exige uma tabela em uma página"
    );
    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("Cabeçalho de acessos ausente")?;
    ensure!(
        cabecalho.filhos().map(|no| (no.nome(), texto(no))).eq([
            ("th", "Data/Hora".into()),
            ("th", "Navegador".into()),
            ("th", "IP".into()),
        ]),
        "Colunas de acessos inesperadas"
    );
    let mut itens = Vec::new();
    for linha in linhas {
        let celulas: Vec<_> = linha.filhos().collect();
        let [data_hora, navegador, ip] = celulas.as_slice() else {
            anyhow::bail!("Linha de acesso incompleta");
        };
        ensure!(
            celulas.iter().all(|no| no.nome() == "td"),
            "Células de acesso inesperadas"
        );
        let (data_hora, navegador, ip) = (texto(*data_hora), texto(*navegador), texto(*ip));
        ensure!(
            !data_hora.is_empty() && !navegador.is_empty() && ip.parse::<IpAddr>().is_ok(),
            "Campos de acesso inválidos"
        );
        itens.push(Acesso {
            data_hora,
            navegador,
            ip,
        });
    }
    ensure!(
        itens.len() == legenda.total,
        "Contagem de acessos divergente"
    );
    Ok(Lista {
        total_declarado: legenda.total,
        itens,
    })
}

fn ler_via<R: Read>(
    url_controle: &str,
    origem: &str,
    cookie: &CookieDaSessao,
    unidade: Option<&str>,
    colheita: &Colheita<'_>,
    mut get: impl FnMut(&str, &str) -> Result<RespostaWeb<R>, FalhaTransporte>,
) -> anyhow::Result<Lista> {
    let instalacao = crate::instalacao::Instalacao::interpretar(origem)
        .context("Origem do SEI não reconhecida")?;
    if let Some((_, lista)) = colheita.tentar_lista(
        AcaoDoSei::InfraAcessoUsuarioListar,
        unidade,
        |url| {
            transporte::envio_post::decodificar_tela_get(
                &instalacao,
                url,
                get(url, cookie.valor()?)?,
            )
            .map(|(html, _)| html)
        },
        |html, _| ler_pagina(&html).ok(),
    )? {
        return Ok(lista);
    }
    let controle = ler_tela_via(url_controle, cookie, origem, &mut get)?;
    let nome_unidade = crate::controle_reconhecido::unidade_do_controle(&controle.html)?;
    ensure!(
        unidade.is_none_or(|esperada| esperada == nome_unidade),
        "Unidade inesperada"
    );
    let url = crate::unidade_lupa::destino(
        &controle.html,
        &controle.url,
        origem,
        AcaoDoSei::InfraAcessoUsuarioListar,
    )?;
    colheita.colher(&controle.html, Some(&controle.mime));
    colheita.guardar_menu_contextual(AcaoDoSei::InfraAcessoUsuarioListar, &url, &nome_unidade);
    let html = transporte::decodificar_resposta(get(&url, cookie.valor()?)?)?;
    ler_pagina(&html)
}

pub(crate) fn executar(cli: &crate::Cli) -> anyhow::Result<()> {
    let arquivos = crate::configuracao::arquivos_de_acesso()?;
    let sessao =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let indice = IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &sessao);
    let lista = ler_via(
        sessao.url_do_controle(),
        sessao.origem(),
        sessao.cookie(),
        cli.unidade.as_deref(),
        &colheita,
        transporte::get_https,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string(&lista)?);
    } else {
        println!("Acessos ({})", lista.total_declarado);
        for acesso in lista.itens {
            println!(
                "{} | {} | {}",
                acesso.data_hora, acesso.navegador, acesso.ip
            );
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "usuario_acessos/acervo.rs"]
mod acervo;
