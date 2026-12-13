//! Destinatários múltiplos e seleção de documentos anexos em `frmEmail`.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::documento::NumeroDocumento;
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::legenda::ler_legenda;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::{Documento, HtmlServido, arvore};
use anyhow::{Context, Result, ensure};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AnexoSelecionado {
    pub(crate) id_documento: String,
    pub(crate) numero_sei: String,
    pub(crate) rotulo: String,
}

pub(crate) fn juntar_destinatarios(lista: &[String]) -> Result<String> {
    ensure!(!lista.is_empty(), "Informe ao menos um destinatário");
    let mut vistos = HashSet::new();
    let mut limpos = Vec::with_capacity(lista.len());
    for bruto in lista {
        let email = bruto.trim();
        ensure!(
            !email.contains(';') && super::web::endereco_de_email(email),
            "Destinatário inválido"
        );
        ensure!(
            vistos.insert(email.to_ascii_lowercase()),
            "Destinatário duplicado"
        );
        limpos.push(email);
    }
    Ok(limpos.join(";"))
}

pub(crate) fn url_lupa_documentos(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
) -> Result<String> {
    let dom = arvore(tela.html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmEmail")?;
    ensure!(
        form.elementos("input")
            .any(|i| i.atributo("name") == Some("hdnDocumentos"))
            && form
                .elementos("select")
                .any(|s| s.atributo("name") == Some("selDocumentos")),
        "Campo de anexos ausente em frmEmail"
    );
    let mut urls = Vec::new();
    for script in dom.elementos("script") {
        let texto = script.texto();
        for parte in texto.split("new infraLupaSelect(").skip(1) {
            let trimmed = parte.trim_start();
            if let Some(resto) = trimmed
                .strip_prefix("'selDocumentos','hdnDocumentos',")
                .or_else(|| trimmed.strip_prefix("\"selDocumentos\",\"hdnDocumentos\","))
            {
                let resto = resto.trim_start();
                let url = resto
                    .strip_prefix('\'')
                    .and_then(|s| s.split_once('\''))
                    .or_else(|| resto.strip_prefix('"').and_then(|s| s.split_once('"')))
                    .map(|(u, _)| u)
                    .context("UrlLupaDocumentosIlegivel")?;
                urls.push(conferir_endereco_relativo_por(
                    instalacao,
                    url,
                    AcaoDoSei::DocumentoSelecionar,
                    "id_procedimento",
                    processo,
                )?);
            }
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("LupaDeDocumentosAusenteOuAmbigua");
    };
    Ok(url.clone())
}

fn cabecalho_protocolo(dom: &Documento) -> Result<usize> {
    for tr in dom.elementos("tr") {
        let ths: Vec<_> = tr.elementos("th").collect();
        if ths.is_empty() {
            continue;
        }
        if let Some(pos) = ths
            .iter()
            .position(|th| matches!(th.texto().trim(), "Nº SEI" | "Protocolo"))
        {
            return Ok(pos);
        }
    }
    anyhow::bail!("CabecalhoDeDocumentosSemColunaProtocolo");
}

pub(crate) fn analisar_tela_documentos(html: &HtmlServido) -> Result<Vec<AnexoSelecionado>> {
    let dom = arvore(html);
    let Some(tabela) = dom
        .elementos("table")
        .find(|t| t.elementos("th").next().is_some())
    else {
        let sem_itens = dom
            .com_id("hdnInfraNroItens")
            .any(|i| i.atributo("value").map(str::trim) == Some("0"));
        ensure!(sem_itens, "TabelaDeDocumentosAusente");
        return Ok(Vec::new());
    };
    let caption = tabela
        .elementos("caption")
        .next()
        .context("LegendaDeDocumentosAusente")?;
    let legenda = ler_legenda(&caption.texto()).context("LegendaDeDocumentosIlegivel")?;
    let col_protocolo = cabecalho_protocolo(&dom)?;
    let mut documentos = Vec::new();
    for tr in tabela.elementos("tr") {
        let tds: Vec<_> = tr.elementos("td").collect();
        if tds.is_empty() {
            continue;
        }
        let selecao = tds.first().context("LinhaDeDocumentosSemSelecao")?;
        let caixa = selecao
            .elementos("input")
            .find(|i| i.atributo("type") == Some("checkbox"))
            .context("LinhaDeDocumentosSemCaixa")?;
        let id_documento = caixa
            .atributo("value")
            .map(str::trim)
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("IdentidadeDeDocumentoAnexoInvalida")?
            .to_owned();
        let td_protocolo = tds
            .get(col_protocolo)
            .context("LinhaDeDocumentosSemNumero")?;
        let numero_texto = td_protocolo.texto();
        let numero =
            NumeroDocumento::novo(&numero_texto).context("NumeroDeDocumentoAnexoIlegivel")?;
        let rotulo = caixa
            .atributo("title")
            .map(str::trim)
            .filter(|t| {
                !t.is_empty() && !t.contains(['±', '¥']) && !t.chars().any(char::is_control)
            })
            .map_or_else(|| numero.as_str().to_owned(), str::to_owned);
        documentos.push(AnexoSelecionado {
            id_documento,
            numero_sei: numero.as_str().to_owned(),
            rotulo,
        });
    }
    ensure!(
        legenda.total == documentos.len(),
        "TabelaDeDocumentosIncompleta"
    );
    Ok(documentos)
}

pub(crate) fn selecionar_documentos(
    rede: &mut Contador<'_, impl EnvioDoProcesso>,
    cookie: &str,
    url_lupa: &str,
    pedidos: &[NumeroDocumento],
) -> Result<Vec<AnexoSelecionado>> {
    ensure!(!pedidos.is_empty(), "ListaDeDocumentosVazia");
    let mut normalizados = HashSet::new();
    for pedido in pedidos {
        let chave = pedido.as_str().trim_start_matches('0');
        ensure!(
            normalizados.insert(chave.to_owned()),
            "DocumentoDuplicadoNoEnvioDeEmail"
        );
    }
    let (html, mime) = obter_tela(rede, cookie, url_lupa)?;
    codificacao_da_tela(&mime).context("CharsetDeDocumentosInesperado")?;
    let disponiveis = analisar_tela_documentos(&html)?;
    let mut selecionados = Vec::with_capacity(pedidos.len());
    for pedido in pedidos {
        let chave = pedido.as_str().trim_start_matches('0');
        let mut encontrados = disponiveis
            .iter()
            .filter(|p| p.numero_sei.trim_start_matches('0') == chave);
        let escolhido = encontrados
            .next()
            .context("DocumentoNaoOferecidoParaEnvioDeEmail")?;
        ensure!(
            encontrados.next().is_none(),
            "DocumentoAmbiguoParaEnvioDeEmail"
        );
        selecionados.push(escolhido.clone());
    }
    Ok(selecionados)
}
