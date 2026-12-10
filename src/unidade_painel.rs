//! Quadros publicados no Painel de Controle da unidade ativa.
use crate::Cli;
use crate::acao_do_sei::AcaoDoSei;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, menciona_acao};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::{Contador, FalhaDaTela, obter_tela};
use crate::processo_concluir_cli::com_sessao;
use crate::tela_html::{Elemento, HtmlServido, arvore};
use crate::url_observada::UrlHttps;
use crate::visao_do_controle::EnvioHttps;
use anyhow::{Context, ensure};
use iesei::unidade_painel::{Linha, Quadro};
use serde_json::json;

const ACAO: AcaoDoSei = AcaoDoSei::PainelControleVisualizar;

fn texto(elemento: Elemento<'_>) -> String {
    elemento
        .texto()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn oculta(celula: Elemento<'_>) -> bool {
    celula.atributo("style").is_some_and(|estilo| {
        estilo
            .split(';')
            .filter_map(|regra| regra.split_once(':'))
            .any(|(nome, valor)| {
                nome.trim().eq_ignore_ascii_case("display")
                    && valor.trim().eq_ignore_ascii_case("none")
            })
    })
}

fn quadro(tabela: Elemento<'_>) -> anyhow::Result<Quadro> {
    let mut legendas = tabela.filhos().filter(|no| no.nome() == "caption");
    let legenda = texto(legendas.next().context("LegendaDoPainelAusente")?);
    let titulo = legenda
        .strip_suffix("Ver Minha Seleção")
        .unwrap_or(&legenda)
        .trim()
        .trim_end_matches(':')
        .trim()
        .to_owned();
    ensure!(
        legendas.next().is_none() && !titulo.is_empty(),
        "LegendaDoPainelInvalida"
    );

    let mut linhas = tabela.elementos("tr");
    let cabecalho = linhas.next().context("CabecalhoDoPainelAusente")?;
    let celulas = cabecalho.filhos().collect::<Vec<_>>();
    ensure!(
        celulas.iter().all(|c| c.nome() == "th"),
        "CabecalhoDoPainelInvalido"
    );
    let visiveis: Vec<_> = celulas
        .iter()
        .enumerate()
        .filter_map(|(i, c)| (!oculta(*c)).then_some(i))
        .collect();
    let [rotulo, colunas @ ..] = visiveis.as_slice() else {
        anyhow::bail!("CabecalhoDoPainelSemColunas");
    };
    let rotulo = texto(celulas[*rotulo]);
    ensure!(
        !rotulo.is_empty() && !colunas.is_empty(),
        "CabecalhoDoPainelInvalido"
    );
    let colunas: Vec<_> = colunas.iter().map(|&i| texto(celulas[i])).collect();
    let linhas = linhas
        .map(|linha| ler_linha(linha, &visiveis, celulas.len()))
        .collect::<anyhow::Result<_>>()?;
    Ok(Quadro {
        titulo,
        rotulo,
        colunas,
        linhas,
    })
}

fn ler_linha(linha: Elemento<'_>, visiveis: &[usize], largura: usize) -> anyhow::Result<Linha> {
    let celulas: Vec<_> = linha.filhos().collect();
    ensure!(
        celulas.iter().all(|c| c.nome() == "td"),
        "LinhaDoPainelInvalida"
    );
    if let [aviso] = celulas.as_slice() {
        let rotulo = texto(*aviso);
        ensure!(
            !rotulo.is_empty()
                && aviso
                    .atributo("colspan")
                    .and_then(|v| v.parse::<usize>().ok())
                    == Some(visiveis.len()),
            "AvisoDoPainelInvalido"
        );
        return Ok(Linha {
            rotulo,
            valores: Vec::new(),
        });
    }
    let mut conteudo: Vec<_> = if celulas.len() == largura {
        visiveis.iter().map(|&i| texto(celulas[i])).collect()
    } else {
        ensure!(
            celulas.len() == visiveis.len(),
            "LarguraDaLinhaDoPainelDivergente"
        );
        celulas.into_iter().map(texto).collect()
    };
    let rotulo = conteudo.remove(0);
    ensure!(!rotulo.is_empty(), "LinhaDoPainelSemRotulo");
    Ok(Linha {
        rotulo,
        valores: conteudo,
    })
}

fn ler(html: &HtmlServido, unidade: &str) -> anyhow::Result<Vec<Quadro>> {
    let dom = arvore(html);
    ensure!(
        crate::controle_contexto::unidade_html(&dom)?.as_deref() == Some(unidade),
        "UnidadeDoPainelDivergente"
    );
    let quadros = dom
        .elementos("table")
        .filter(|no| no.tem_classe("tabelaPainel"))
        .map(quadro)
        .collect::<anyhow::Result<Vec<_>>>()?;
    ensure!(!quadros.is_empty(), "QuadrosDoPainelAusentes");
    Ok(quadros)
}

pub(crate) fn link(
    instalacao: &Instalacao,
    controle: &str,
    html: &HtmlServido,
) -> anyhow::Result<String> {
    let servido = UrlHttps::interpretar(controle).context("ControleInvalido")?;
    ensure!(
        instalacao.autoriza_controlador(servido.host, servido.caminho),
        "ControleForaDaOrigem"
    );
    let atual = ConsultaDoControlador::da_url(servido.consulta)?;
    let dom = arvore(html);
    let mut destino = None;
    for href in dom
        .elementos("a")
        .filter_map(|no| no.atributo("href"))
        .filter(|href| menciona_acao(href, ACAO))
    {
        let query = href
            .strip_prefix("controlador.php?")
            .context("LinkDoPainelInvalido")?;
        let consulta = ConsultaDoControlador::ler(query)?;
        if consulta.valores("infra_item_menu").next().is_some() {
            continue;
        }
        let hash = consulta.unico("infra_hash")?;
        ensure!(
            consulta.sem_chaves_repetidas()
                && consulta.acao() == Ok(ACAO.como_na_url())
                && consulta.valores("acao_ajax").next().is_none()
                && hash.len() == 64
                && hash.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "LinkDoPainelInvalido"
        );
        for campo in ["infra_sistema", "infra_unidade_atual"] {
            let valor = consulta.unico(campo)?;
            ensure!(
                !valor.is_empty()
                    && valor.bytes().all(|b| b.is_ascii_digit())
                    && atual.unico(campo)? == valor,
                "LinkDoPainelDeOutraUnidade"
            );
        }
        ensure!(
            destino.is_none_or(|anterior| anterior == href),
            "LinksDoPainelAmbiguos"
        );
        destino = Some(href);
    }
    let url = format!(
        "{}/{}",
        instalacao.url_base(),
        destino.context("PainelNaoOferecido")?
    );
    UrlHttps::interpretar(&url).context("LinkDoPainelInvalido")?;
    Ok(url)
}

fn ler_link_guardado(
    colheita: &Colheita<'_>,
    unidade_pedida: Option<&str>,
    rede: &mut Contador<'_, EnvioHttps>,
    cookie: &str,
) -> Result<Option<(String, Vec<Quadro>)>, FalhaDaTela> {
    let Some((url, unidade)) = colheita.link_da_unidade(ACAO, unidade_pedida) else {
        return Ok(None);
    };
    match obter_tela(rede, cookie, &url) {
        Ok((html, _)) => {
            if let Ok(quadros) = ler(&html, &unidade) {
                return Ok(Some((unidade, quadros)));
            }
        }
        Err(FalhaDaTela::Transporte(ref erro))
            if erro
                .status_http()
                .is_some_and(|recusa| matches!(recusa.status, 404 | 410)) => {}
        Err(erro) => {
            if matches!(
                erro,
                FalhaDaTela::Redirecionada | FalhaDaTela::SessaoEncerrada(_)
            ) {
                colheita.esquecer_link_lido(ACAO, &unidade, &url);
            }
            return Err(erro);
        }
    }
    colheita.esquecer_link_lido(ACAO, &unidade, &url);
    Ok(None)
}

pub(crate) fn executar(cli: &Cli) -> anyhow::Result<()> {
    let resultado = com_sessao(cli, |sessao, indice| {
        let instalacao = Instalacao::interpretar(sessao.origem).context("InstalacaoInvalida")?;
        let cookie = sessao.cookie.lido()?;
        let mut envio = EnvioHttps;
        let mut rede = Contador::novo(&mut envio);
        let colheita = Colheita::do_cookie(indice, &instalacao, &cookie, sessao.url_do_controle);
        let (unidade, quadros) =
            match ler_link_guardado(&colheita, cli.unidade.as_deref(), &mut rede, &cookie)? {
                Some(lido) => lido,
                None => {
                    let (controle, mime) = obter_tela(&mut rede, &cookie, sessao.url_do_controle)?;
                    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle)?;
                    ensure!(
                        cli.unidade
                            .as_deref()
                            .is_none_or(|esperada| esperada == unidade),
                        "UnidadeDiferente"
                    );
                    let url = link(&instalacao, sessao.url_do_controle, &controle)?;
                    colheita.colher(&controle, Some(&mime));
                    let (html, _) = obter_tela(&mut rede, &cookie, &url)?;
                    let quadros = ler(&html, &unidade)?;
                    (unidade, quadros)
                }
            };
        if cli.json {
            let mut valor =
                json!({"unidade": unidade, "quadros": quadros, "requisicoes": rede.feitas()});
            crate::indice_local::anexar_avisos(&mut valor, indice);
            println!("{valor}");
        } else {
            println!(
                "{}",
                crate::saida::painel_unidade::quadros(&instalacao, &unidade, &quadros)
            );
        }
        Ok(())
    });
    if cli.json {
        resultado
    } else {
        resultado.context("Painel de controle indisponível para esta consulta")
    }
}

#[cfg(test)]
mod acervo;
