use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::formulario_web::{
    ConferenciaDaUnidade, EfeitoAvaliado, EnvioDoFormulario, OperacaoDeFormulario, RespostaDoEnvio,
    ResultadoDoEnvio, TelaServida, derivar_submissao, enviar_submissao_via,
};
use crate::instalacao::Instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::pesquisa_web::fluxo::{SessaoDaBusca, ler_controle};
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::sessao::ReferenciasDaSessao;
use crate::transporte::{RespostaWeb, decodificar_resposta, ler_limitado};
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use crate::{Cli, configuracao};
use serde::Serialize;
use std::io::Read;

#[cfg(test)]
#[path = "base_conhecimento_cli/replay.rs"]
mod replay;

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

#[derive(Debug, clap::Args)]
pub(crate) struct Args {
    #[command(subcommand)]
    acao: Acao,
}

#[derive(Debug, clap::Subcommand)]
enum Acao {
    /// Pesquisa por palavras-chave e lista a primeira página
    Buscar {
        termo: String,
        /// Abre o artigo identificado na página de resultados
        #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
        abrir: Option<u64>,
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
    #[error("O artigo {0} não tem um endereço único na página de resultados")]
    ArtigoNaoEncontrado(u64),
    #[error("O SEI não devolveu o conteúdo esperado para o artigo")]
    ConteudoInvalido,
}

#[derive(Serialize)]
struct Resultado {
    unidade: String,
    total: u32,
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

pub(crate) fn executar(cli: &Cli, args: &Args) -> anyhow::Result<()> {
    let Acao::Buscar { termo, abrir } = &args.acao;
    if termo.trim().is_empty() || termo.chars().count() > 250 || termo.chars().any(char::is_control)
    {
        return Err(Erro::TermoInvalido.into());
    }
    let arquivos = configuracao::arquivos_de_acesso()?;
    let referencias =
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)?;
    let sessao = SessaoDaBusca {
        url_do_controle: referencias.url_do_controle(),
        origem: referencias.origem(),
        cookie: referencias.cookie(),
    };
    let resultado = buscar(
        &sessao,
        cli.unidade.as_deref(),
        termo,
        *abrir,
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
    envio: &mut impl EnvioDoControle,
) -> anyhow::Result<Resultado> {
    let controle = ler_controle(sessao, unidade, envio)?;
    let instalacao = &controle.tela.instalacao;
    let (url, unidade_id) = link_do_menu(instalacao, &controle.tela.html)?;
    let cookie = sessao.cookie.valor()?;
    let formulario = envio.get(&url, cookie)?;
    let codificacao = codificacao_da_tela(&formulario.mime).ok_or(Erro::CodificacaoInvalida)?;
    let html = decodificar_resposta(formulario)?;
    let submissao = derivar_submissao(
        &CONSULTAR,
        instalacao,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao,
        },
        Some(&controle.unidade),
        &[("q", termo)],
    )?;
    let RespostaDoEnvio::Html(html) =
        enviar_submissao_via(submissao, sessao.cookie, |s, c| envio.post(s, c))?
    else {
        return Err(Erro::RespostaInvalida.into());
    };
    let (total, resultados) = ler_resultados(instalacao, &html, &unidade_id)?;
    let artigo = abrir
        .map(|id| abrir_artigo(envio, cookie, &resultados, id))
        .transpose()?;
    Ok(Resultado {
        unidade: controle.unidade,
        total,
        resultados,
        artigo,
    })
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

fn ler_resultados(
    instalacao: &Instalacao,
    html: &HtmlServido,
    unidade: &str,
) -> Result<(u32, Vec<Linha>), Erro> {
    let dom = arvore(html);
    let areas: Vec<_> = dom.com_id("conteudo").collect();
    let [area] = areas.as_slice() else {
        return Err(Erro::RespostaInvalida);
    };
    let mut resultados = Vec::new();
    for repeticao in area
        .descendentes()
        .filter(|e| e.nome() == "tr" && e.atributo("class") == Some("pesquisaTituloRegistro"))
    {
        let links: Vec<_> = repeticao
            .descendentes()
            .filter(|e| {
                e.nome() == "a"
                    && e.atributo("href").is_some_and(|h| {
                        h.starts_with("controlador.php?acao=base_conhecimento_visualizar&")
                    })
            })
            .collect();
        let [link] = links.as_slice() else {
            return Err(Erro::RespostaInvalida);
        };
        let href = link.atributo("href").ok_or(Erro::LinkInvalido)?;
        let consulta =
            ConsultaDoControlador::ler(href.split_once('?').ok_or(Erro::LinkInvalido)?.1)
                .map_err(|_| Erro::LinkInvalido)?;
        if consulta.unico("infra_unidade_atual") != Ok(unidade) {
            return Err(Erro::LinkInvalido);
        }
        let identidade = consulta
            .unico("id_base_conhecimento")
            .map_err(|_| Erro::LinkInvalido)?;
        let id = identidade.parse::<u64>().map_err(|_| Erro::LinkInvalido)?;
        let url = conferir_endereco_relativo_por(
            instalacao,
            href,
            AcaoDoSei::BaseConhecimentoVisualizar,
            "id_base_conhecimento",
            identidade,
        )
        .map_err(|_| Erro::LinkInvalido)?;
        let titulo = link
            .texto()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if titulo.is_empty() || id == 0 {
            return Err(Erro::RespostaInvalida);
        }
        resultados.push(Linha { id, titulo, url });
    }
    if resultados.is_empty() && area.texto().contains("Nenhum resultado encontrado") {
        return Ok((0, resultados));
    }
    let total = area
        .descendentes()
        .find(|e| e.atributo("class") == Some("pesquisaBarraD"))
        .and_then(|barra| barra.texto().split_whitespace().next()?.parse::<u32>().ok())
        .filter(|&total| !resultados.is_empty() && total as usize >= resultados.len())
        .ok_or(Erro::RespostaInvalida)?;
    Ok((total, resultados))
}

fn abrir_artigo(
    envio: &mut impl EnvioDoControle,
    cookie: &str,
    resultados: &[Linha],
    id: u64,
) -> anyhow::Result<Artigo> {
    let mut linhas = resultados.iter().filter(|linha| linha.id == id);
    let primeira = linhas.next().ok_or(Erro::ArtigoNaoEncontrado(id))?;
    if linhas.any(|linha| linha.url != primeira.url) {
        return Err(Erro::ArtigoNaoEncontrado(id).into());
    }
    let html = decodificar_artigo(envio.get(&primeira.url, cookie)?)?;
    let dom = arvore(&html);
    let corpo = dom.elementos("body").next().ok_or(Erro::ConteudoInvalido)?;
    let texto = corpo
        .filhos()
        .filter(|e| !matches!(e.nome(), "script" | "style" | "noscript"))
        .map(|e| e.texto().split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if texto.is_empty() {
        return Err(Erro::ConteudoInvalido.into());
    }
    Ok(Artigo {
        id,
        titulo: primeira.titulo.clone(),
        texto,
    })
}

fn decodificar_artigo<R: Read>(resposta: RespostaWeb<R>) -> anyhow::Result<HtmlServido> {
    if resposta.status_code != 200 || !resposta.mime.is_empty() {
        return Ok(decodificar_resposta(resposta)?);
    }
    // O artigo da UFRJ anuncia ISO-8859-1 no meta e omite o cabeçalho HTTP.
    let bytes = ler_limitado(resposta.corpo, crate::MAX_HTML_BYTES)?;
    let html = HtmlServido::do_corpo(&bytes, "text/html; charset=iso-8859-1")?;
    let dom = arvore(&html);
    if !dom.elementos("meta").any(|meta| {
        meta.atributo("http-equiv")
            .is_some_and(|v| v.eq_ignore_ascii_case("Content-Type"))
            && meta.atributo("content") == Some("text/html; charset=iso-8859-1")
    }) || crate::tela_login::e_tela_login(&html)
    {
        return Err(Erro::ConteudoInvalido.into());
    }
    Ok(html)
}
