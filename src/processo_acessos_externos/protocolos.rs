//! Seleção de protocolos para liberação de acesso externo parcial.
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::documento::NumeroDocumento;
use crate::formulario_web::TelaServida;
use crate::instalacao::Instalacao;
use crate::legenda::ler_legenda;
use crate::processo_concluir::escrita::{Contador, obter_tela};
use crate::processo_obter::EnvioDoProcesso;
use crate::tela_html::{Documento, HtmlServido, arvore};
use anyhow::{Context, Result, ensure};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ProtocoloSelecionado {
    pub(super) id_documento: String,
    pub(super) numero_sei: String,
    pub(super) rotulo: String,
}

pub(super) fn url_lupa_protocolos(
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    processo: &str,
) -> Result<String> {
    let dom = arvore(tela.html);
    let formulario = dom
        .elementos("form")
        .find(|f| f.atributo("id") == Some("frmAcessoExternoGerenciar"))
        .context("FormularioDeAcessoExternoAusente")?;
    let opt_parcial = formulario
        .elementos("input")
        .find(|i| i.atributo("name") == Some("rdoTipo") && i.atributo("value") == Some("P"))
        .context("AcessoExternoParcialNaoOferecido")?;
    ensure!(
        !opt_parcial.presente("disabled"),
        "AcessoExternoParcialDesabilitado"
    );
    ensure!(
        formulario
            .elementos("input")
            .any(|i| i.atributo("name") == Some("hdnProtocolos"))
            && formulario
                .elementos("select")
                .any(|s| s.atributo("name") == Some("selProtocolos")),
        "CampoDeProtocolosAusente"
    );
    let mut urls = Vec::new();
    for script in dom.elementos("script") {
        let texto = script.texto();
        for parte in texto.split("new infraLupaSelect(").skip(1) {
            let trimmed = parte.trim_start();
            if let Some(resto) = trimmed
                .strip_prefix("'selProtocolos','hdnProtocolos',")
                .or_else(|| trimmed.strip_prefix("\"selProtocolos\",\"hdnProtocolos\","))
            {
                let resto = resto.trim_start();
                let url = resto
                    .strip_prefix('\'')
                    .and_then(|s| s.split_once('\''))
                    .or_else(|| resto.strip_prefix('"').and_then(|s| s.split_once('"')))
                    .map(|(u, _)| u)
                    .context("UrlLupaProtocolosIlegivel")?;
                urls.push(conferir_endereco_relativo_por(
                    instalacao,
                    url,
                    AcaoDoSei::AcessoExternoProtocoloSelecionar,
                    "id_procedimento",
                    processo,
                )?);
            }
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("LupaDeProtocolosAusenteOuAmbigua");
    };
    Ok(url.clone())
}

fn cabecalho_protocolo(dom: &Documento) -> Result<usize> {
    for tr in dom.elementos("tr") {
        let ths: Vec<_> = tr.elementos("th").collect();
        if ths.is_empty() {
            continue;
        }
        if let Some(pos) = ths.iter().position(|th| th.texto().trim() == "Protocolo") {
            return Ok(pos);
        }
    }
    anyhow::bail!("CabecalhoDeProtocolosSemColunaProtocolo");
}

pub(super) fn analisar_tela_protocolos(html: &HtmlServido) -> Result<Vec<ProtocoloSelecionado>> {
    let dom = arvore(html);
    let Some(tabela) = dom
        .elementos("table")
        .find(|t| t.elementos("th").next().is_some())
    else {
        let sem_itens = dom
            .com_id("hdnInfraNroItens")
            .any(|i| i.atributo("value").map(str::trim) == Some("0"));
        ensure!(sem_itens, "TabelaDeProtocolosAusente");
        return Ok(Vec::new());
    };
    let caption = tabela
        .elementos("caption")
        .next()
        .context("LegendaDeProtocolosAusente")?;
    let legenda = ler_legenda(&caption.texto()).context("LegendaDeProtocolosIlegivel")?;
    let col_protocolo = cabecalho_protocolo(&dom)?;
    let mut protocolos = Vec::new();
    for tr in tabela.elementos("tr") {
        let tds: Vec<_> = tr.elementos("td").collect();
        if tds.is_empty() {
            continue;
        }
        let selecao = tds.first().context("LinhaDeProtocolosSemSelecao")?;
        let caixa = selecao
            .elementos("input")
            .find(|i| i.atributo("type") == Some("checkbox"))
            .context("LinhaDeProtocolosSemCaixa")?;
        let id_documento = caixa
            .atributo("value")
            .map(str::trim)
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .context("IdentidadeDeProtocoloInvalida")?
            .to_owned();
        let td_protocolo = tds
            .get(col_protocolo)
            .context("LinhaDeProtocolosSemNumero")?;
        let numero_texto = td_protocolo.texto();
        let numero = NumeroDocumento::novo(&numero_texto).context("NumeroDeProtocoloIlegivel")?;
        let rotulo = caixa
            .atributo("title")
            .map(str::trim)
            .filter(|t| {
                !t.is_empty() && !t.contains(['±', '¥']) && !t.chars().any(char::is_control)
            })
            .map_or_else(|| numero.as_str().to_owned(), str::to_owned);
        protocolos.push(ProtocoloSelecionado {
            id_documento,
            numero_sei: numero.as_str().to_owned(),
            rotulo,
        });
    }
    ensure!(
        legenda.total == protocolos.len(),
        "TabelaDeProtocolosIncompleta"
    );
    Ok(protocolos)
}

pub(super) fn selecionar_protocolos(
    rede: &mut Contador<'_, impl EnvioDoProcesso>,
    cookie: &str,
    url_lupa: &str,
    pedidos: &[NumeroDocumento],
) -> Result<Vec<ProtocoloSelecionado>> {
    ensure!(!pedidos.is_empty(), "ListaDeDocumentosVazia");
    let mut normalizados = HashSet::new();
    for pedido in pedidos {
        let chave = pedido.as_str().trim_start_matches('0');
        ensure!(
            normalizados.insert(chave.to_owned()),
            "DocumentoDuplicadoNaLiberacao"
        );
    }
    let (html, mime) = obter_tela(rede, cookie, url_lupa)?;
    crate::pagina_do_controle::codificacao_da_tela(&mime)
        .context("CharsetDeProtocolosInesperado")?;
    let disponiveis = analisar_tela_protocolos(&html)?;
    let mut selecionados = Vec::with_capacity(pedidos.len());
    for pedido in pedidos {
        let chave = pedido.as_str().trim_start_matches('0');
        let mut encontrados = disponiveis
            .iter()
            .filter(|p| p.numero_sei.trim_start_matches('0') == chave);
        let escolhido = encontrados
            .next()
            .context("DocumentoNaoOferecidoParaAcessoExterno")?;
        ensure!(
            encontrados.next().is_none(),
            "DocumentoAmbiguoParaAcessoExterno"
        );
        selecionados.push(escolhido.clone());
    }
    Ok(selecionados)
}
