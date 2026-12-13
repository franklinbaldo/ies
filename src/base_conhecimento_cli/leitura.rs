use super::{Artigo, Erro, Linha};
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use crate::transporte::{RespostaWeb, decodificar_resposta, ler_limitado};
use crate::visao_do_controle::EnvioDoControle;
use std::io::Read;

pub(super) fn ler_resultados(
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
    let total = area
        .descendentes()
        .find(|e| e.atributo("class") == Some("pesquisaBarraD"))
        .map(|barra| ler_total_barra(&barra.texto()).ok_or(Erro::RespostaInvalida))
        .transpose()?;
    if resultados.is_empty() && area.texto().contains("Nenhum resultado encontrado") {
        return match total {
            None | Some(0) => Ok((0, resultados)),
            Some(_) => Err(Erro::RespostaInvalida),
        };
    }
    let total = total
        .filter(|&total| !resultados.is_empty() && total as usize >= resultados.len())
        .ok_or(Erro::RespostaInvalida)?;
    Ok((total, resultados))
}

pub(super) fn ler_total_barra(texto: &str) -> Option<u32> {
    let partes: Vec<_> = texto.split_whitespace().collect();
    match partes.as_slice() {
        [num, palavra]
            if palavra.eq_ignore_ascii_case("resultado")
                || palavra.eq_ignore_ascii_case("resultados") =>
        {
            num.parse::<u32>().ok()
        }
        ["Exibindo", ini, "-", fim, "de", total] => {
            let ini = ini.parse::<u32>().ok()?;
            let fim = fim.parse::<u32>().ok()?;
            let total = total.parse::<u32>().ok()?;
            (ini >= 1 && fim >= ini && total >= fim).then_some(total)
        }
        _ => None,
    }
}

pub(super) fn tem_link_navegar(html: &HtmlServido, inicio: u32) -> bool {
    let dom = arvore(html);
    let esperado = format!("javascript:navegar('{inicio}')");
    let esperado_duplo = format!("javascript:navegar(\"{inicio}\")");
    dom.elementos("a").any(|a| {
        a.atributo("href")
            .is_some_and(|h| h == esperado || h == esperado_duplo)
    })
}

pub(super) fn tem_paginacao_ativa(html: &HtmlServido) -> bool {
    let dom = arvore(html);
    dom.elementos("div")
        .any(|d| d.atributo("class") == Some("pesquisaPaginacao"))
}

pub(super) fn abrir_artigo(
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

pub(super) fn decodificar_artigo<R: Read>(resposta: RespostaWeb<R>) -> anyhow::Result<HtmlServido> {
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
