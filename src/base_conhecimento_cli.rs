use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::colheita_do_controle::Colheita;
use crate::consulta_do_controlador::{ConsultaDoControlador, id_decimal};
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, SubmissaoDerivada, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::pesquisa_web::fluxo::{SessaoDaBusca, ler_controle};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::decodificar_resposta;
use crate::transporte::envio_post::decodificar_tela_get;
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, configuracao};
use serde::Serialize;

#[path = "base_conhecimento_cli/leitura.rs"]
mod leitura;
#[cfg(test)]
#[path = "base_conhecimento_cli/replay.rs"]
mod replay;
#[cfg(test)]
#[path = "base_conhecimento_cli/tests_resultados.rs"]
mod tests_resultados;
#[cfg(test)]
use leitura::decodificar_artigo;
use leitura::{abrir_artigo, ler_resultados, tem_link_navegar, tem_paginacao_ativa};

const CONSULTAR: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::BaseConhecimentoPesquisar,
    formulario: "frmPesquisaBaseConhecimento",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "partialfields", "hdnInicio"],
    campos_ocultos_reescritos: &[],
    campos_usuario: &["q"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "Pesquisa da Base de Conhecimento observada na UFRJ e no PEN3",
    },
};

const CONSULTAR_PAGINADO: OperacaoDeFormulario = OperacaoDeFormulario {
    acao: AcaoDoSei::BaseConhecimentoPesquisar,
    formulario: "frmPesquisaBaseConhecimento",
    envio: EnvioDoFormulario::SubmitPorScript,
    campos_ocultos_exigidos: &["hdnInfraTipoPagina", "partialfields"],
    campos_ocultos_reescritos: &["hdnInicio"],
    campos_usuario: &["q"],
    resultado: ResultadoDoEnvio::ConferidoPorLeituraPosterior,
    unidade: ConferenciaDaUnidade::NaTelaDoFormulario,
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "Paginacao de Base de Conhecimento observada na UFRJ",
    },
};

const ITENS_POR_PAGINA: u32 = 10;

#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Debug, clap::Subcommand)]
enum Acao {
    /// Pesquisa por palavras-chave na Base de Conhecimento
    Buscar {
        termo: String,
        /// Abre o artigo identificado nos resultados carregados
        #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
        abrir: Option<u64>,
        /// Número da página de resultados (1-based; 10 itens por página)
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..), conflicts_with = "todas")]
        pagina: Option<u32>,
        /// Percorre todas as páginas da pesquisa
        #[arg(long, conflicts_with = "pagina")]
        todas: bool,
    },
}

#[derive(Debug, thiserror::Error)]
enum Erro {
    #[error("Informe de 1 a 250 caracteres na pesquisa da Base de Conhecimento")]
    TermoInvalido,
    #[error("A unidade não publica um único link para a Base de Conhecimento")]
    MenuIndisponivel,
    #[error("Link da Base de Conhecimento fora da forma observada")]
    LinkInvalido,
    #[error("Codificação do formulário da Base de Conhecimento não reconhecida")]
    CodificacaoInvalida,
    #[error("Resposta da pesquisa da Base de Conhecimento fora da forma observada")]
    RespostaInvalida,
    #[error("A página {0} está fora do intervalo da pesquisa da Base de Conhecimento")]
    PaginaForaDoIntervalo(u32),
    #[error("O artigo {0} não tem um endereço único na página de resultados")]
    ArtigoNaoEncontrado(u64),
    #[error("O SEI não devolveu o conteúdo esperado para o artigo")]
    ConteudoInvalido,
}

#[derive(Serialize)]
struct Resultado {
    unidade: String,
    total: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pagina: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    paginas_lidas: Option<u32>,
    resultados: Vec<Linha>,
    #[serde(skip_serializing_if = "Option::is_none")]
    artigo: Option<Artigo>,
}

#[derive(Serialize)]
struct Linha {
    id: u64,
    titulo: String,
    #[serde(skip)]
    url: String,
}

#[derive(Serialize)]
struct Artigo {
    id: u64,
    titulo: String,
    texto: String,
}

#[derive(Clone, Copy)]
enum Alcance {
    Pagina(Option<u32>),
    Todas,
}

pub(crate) fn executar(cli: &Cli, args: &Args) -> anyhow::Result<()> {
    let Acao::Buscar {
        termo,
        abrir,
        pagina,
        todas,
    } = &args.acao;
    if termo.trim().is_empty() || termo.chars().count() > 250 || termo.chars().any(char::is_control)
    {
        return Err(Erro::TermoInvalido.into());
    }
    let alcance = if *todas {
        Alcance::Todas
    } else {
        Alcance::Pagina(*pagina)
    };
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let sessao = SessaoDaBusca {
        url_do_controle: referencias.url_do_controle(),
        origem: referencias.origem(),
        cookie: referencias.cookie(),
        controle_do_relogin: None,
    };
    let indice = crate::indice_local::IndiceLocal::da_configuracao(&arquivos);
    let colheita = Colheita::das_referencias(&indice, &referencias);
    let resultado = buscar(
        &sessao,
        cli.unidade.as_deref(),
        termo,
        *abrir,
        alcance,
        &colheita,
        &mut EnvioHttps,
    )?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&resultado)?);
    } else if let Some(artigo) = resultado.artigo {
        println!("{}\n\n{}", artigo.titulo, artigo.texto);
    } else if resultado.resultados.is_empty() {
        println!("Nenhum resultado encontrado.");
    } else {
        println!("{} resultados", resultado.total);
        for linha in resultado.resultados {
            println!("{}  {}", linha.id, linha.titulo);
        }
    }
    Ok(())
}

fn buscar(
    sessao: &SessaoDaBusca<'_>,
    unidade: Option<&str>,
    termo: &str,
    abrir: Option<u64>,
    alcance: Alcance,
    colheita: &Colheita<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Resultado> {
    let instalacao = Instalacao::interpretar(sessao.origem).ok_or(Erro::LinkInvalido)?;
    let cookie = sessao.cookie.valor()?;
    let guardada = colheita.tentar_lista(
        CONSULTAR.acao,
        unidade,
        |url| {
            let (html, mime) = decodificar_tela_get(&instalacao, url, envio.get(url, cookie)?)?;
            Ok((url.to_owned(), html, mime))
        },
        |(url, html, mime), sigla| {
            let id = id_decimal(&url, "infra_unidade_atual").ok()?.to_owned();
            let submissao =
                preparar_consulta(&instalacao, &url, &html, &mime, sigla, termo, None).ok()?;
            mesmo_escopo(&url, submissao.url()).then_some((submissao, id, mime))
        },
    )?;
    let (unidade, (submissao, unidade_id, mime)) = if let Some(guardada) = guardada {
        guardada
    } else {
        let controle = ler_controle(sessao, unidade, envio)?;
        colheita.colher(&controle.tela.html, Some(&controle.tela.mime));
        let (url, id) = link_do_menu(&instalacao, &controle.tela.html)?;
        let formulario = envio.get(&url, cookie)?;
        let mime = formulario.mime.clone();
        let html = decodificar_resposta(formulario)?;
        let submissao = preparar_consulta(
            &instalacao,
            &url,
            &html,
            &mime,
            &controle.unidade,
            termo,
            None,
        )?;
        if mesmo_escopo(&url, submissao.url()) {
            colheita.guardar_menu_contextual(CONSULTAR.acao, &url, &controle.unidade);
        }
        (controle.unidade, (submissao, id, mime))
    };
    let mut url_atual = submissao.url().to_owned();
    let RespostaDoEnvio::Html(html_p1) =
        enviar_submissao_via(submissao, sessao.cookie, |s, c| envio.post(s, c))?
    else {
        return Err(Erro::RespostaInvalida.into());
    };
    let (total, resultados_p1) = ler_resultados(&instalacao, &html_p1, &unidade_id)?;
    let (pagina, paginas_lidas, resultados) = match alcance {
        Alcance::Pagina(None) => (None, None, resultados_p1),
        Alcance::Pagina(Some(1)) => (Some(1), None, resultados_p1),
        Alcance::Pagina(Some(alvo)) => {
            let total_paginas = total_de_paginas(total);
            if total == 0 || alvo > total_paginas {
                return Err(Erro::PaginaForaDoIntervalo(alvo).into());
            }
            let inicio = (alvo - 1) * ITENS_POR_PAGINA;
            let pagina_html = avancar_pagina(
                &instalacao,
                &url_atual,
                &html_p1,
                &mime,
                &unidade,
                termo,
                inicio,
                sessao,
                envio,
            )?;
            let (total_p, itens_p) = ler_resultados(&instalacao, &pagina_html, &unidade_id)?;
            if total_p != total || itens_p.is_empty() {
                return Err(Erro::RespostaInvalida.into());
            }
            (Some(alvo), None, itens_p)
        }
        Alcance::Todas => {
            let total_paginas = total_de_paginas(total);
            let mut acumulados = resultados_p1;
            let mut html_anterior = html_p1;
            for pag in 2..=total_paginas {
                let inicio = (pag - 1) * ITENS_POR_PAGINA;
                let sub_pag = preparar_paginacao(
                    &instalacao,
                    &url_atual,
                    &html_anterior,
                    &mime,
                    &unidade,
                    termo,
                    inicio,
                )?;
                url_atual = sub_pag.url().to_owned();
                let RespostaDoEnvio::Html(pagina_html) =
                    enviar_submissao_via(sub_pag, sessao.cookie, |s, c| envio.post(s, c))?
                else {
                    return Err(Erro::RespostaInvalida.into());
                };
                let (total_p, mut itens_p) =
                    ler_resultados(&instalacao, &pagina_html, &unidade_id)?;
                if total_p != total || itens_p.is_empty() {
                    return Err(Erro::RespostaInvalida.into());
                }
                acumulados.append(&mut itens_p);
                html_anterior = pagina_html;
            }
            if acumulados.len() != total as usize {
                return Err(Erro::RespostaInvalida.into());
            }
            let lidas = if total == 0 { 1 } else { total_paginas };
            (None, Some(lidas), acumulados)
        }
    };
    let artigo = abrir
        .map(|id| abrir_artigo(envio, cookie, &resultados, id))
        .transpose()?;
    Ok(Resultado {
        unidade,
        total,
        pagina,
        paginas_lidas,
        resultados,
        artigo,
    })
}

fn total_de_paginas(total: u32) -> u32 {
    if total == 0 {
        1
    } else {
        total.div_ceil(ITENS_POR_PAGINA)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Navegação de página da Base de Conhecimento requer sessão, formulário anterior e termo"
)]
fn avancar_pagina(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    unidade: &str,
    termo: &str,
    inicio: u32,
    sessao: &SessaoDaBusca<'_>,
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<HtmlServido> {
    let submissao = preparar_paginacao(instalacao, url, html, mime, unidade, termo, inicio)?;
    let RespostaDoEnvio::Html(pagina_html) =
        enviar_submissao_via(submissao, sessao.cookie, |s, c| envio.post(s, c))?
    else {
        return Err(Erro::RespostaInvalida.into());
    };
    Ok(pagina_html)
}

fn preparar_paginacao(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    unidade: &str,
    termo: &str,
    inicio: u32,
) -> anyhow::Result<SubmissaoDerivada> {
    if !tem_link_navegar(html, inicio) && !tem_paginacao_ativa(html) {
        return Err(Erro::RespostaInvalida.into());
    }
    let inicio_texto = inicio.to_string();
    preparar_consulta(
        instalacao,
        url,
        html,
        mime,
        unidade,
        termo,
        Some(&inicio_texto),
    )
}

fn preparar_consulta(
    instalacao: &Instalacao,
    url: &str,
    html: &HtmlServido,
    mime: &str,
    unidade: &str,
    termo: &str,
    inicio: Option<&str>,
) -> anyhow::Result<SubmissaoDerivada> {
    let codificacao = codificacao_da_tela(mime).ok_or(Erro::CodificacaoInvalida)?;
    let (operacao, campos): (&OperacaoDeFormulario, Vec<(&str, &str)>) = match inicio {
        Some(valor) => (
            &CONSULTAR_PAGINADO,
            vec![("q", termo), ("hdnInicio", valor)],
        ),
        None => (&CONSULTAR, vec![("q", termo)]),
    };
    Ok(derivar_submissao(
        operacao,
        instalacao,
        &TelaServida {
            url,
            html,
            codificacao,
        },
        Some(unidade),
        &campos,
    )?)
}

fn mesmo_escopo(origem: &str, action: &str) -> bool {
    ["infra_sistema", "infra_unidade_atual"]
        .iter()
        .all(|campo| id_decimal(origem, campo).is_ok_and(|id| id_decimal(action, campo) == Ok(id)))
}

fn link_do_menu(instalacao: &Instalacao, html: &HtmlServido) -> Result<(String, String), Erro> {
    let acao = AcaoDoSei::BaseConhecimentoPesquisar;
    let dom = arvore(html);
    let links: Vec<_> = dom
        .elementos("a")
        .filter(|a| a.atributo("link") == Some(acao.como_na_url()))
        .collect();
    let [link] = links.as_slice() else {
        return Err(Erro::MenuIndisponivel);
    };
    let href = link.atributo("href").ok_or(Erro::LinkInvalido)?;
    let leitura = ConsultaDoControlador::ler(href.split_once('?').ok_or(Erro::LinkInvalido)?.1)
        .map_err(|_| Erro::LinkInvalido)?;
    let unidade = leitura
        .unico("infra_unidade_atual")
        .map_err(|_| Erro::LinkInvalido)?;
    let url =
        conferir_endereco_relativo_por(instalacao, href, acao, "infra_unidade_atual", unidade)
            .map_err(|_| Erro::LinkInvalido)?;
    Ok((url, unidade.to_owned()))
}

pub(crate) fn link_para_colheita(instalacao: &Instalacao, html: &HtmlServido) -> Option<String> {
    link_do_menu(instalacao, html).ok().map(|(url, _)| url)
}
