//! Verificação de visibilidade/controles e consultas AJAX de contatos e assuntos.
use super::super::super::ItemCadastroDocumento;
use super::{codigo_do_assunto, norm};
use crate::acao_do_sei::AcaoAjaxDoSei;
use crate::formulario_web::{ConsultaAjax, EfeitoAvaliado, TelaServida, derivar_consulta_ajax};
use crate::instalacao::Instalacao;
use crate::processo_concluir::escrita::Contador;
use crate::resposta_ajax::{Elemento as XmlElemento, RespostaAjax};
use crate::tela_html::{Elemento, HtmlServido};
use crate::transporte::ler_limitado;
use crate::visao_do_controle::{EnvioDoControle, EnvioHttps};
use anyhow::{Context, bail, ensure};

fn inline_oculta(no: Elemento<'_>) -> bool {
    no.atributo("style").is_some_and(|s| {
        let compacta: String = s.chars().filter(|c| !c.is_whitespace()).collect();
        compacta.to_ascii_lowercase().contains("display:none")
    })
}

pub(super) fn verificar_visibilidade_e_select(
    html: &HtmlServido,
    form: Elemento<'_>,
    div_id: &str,
    select_id: &str,
    oculto_name: &str,
    considerar_css: bool,
    erro: &str,
) -> anyhow::Result<()> {
    if (considerar_css
        && (super::super::regra_css_oculta(html.as_str(), &format!("#{div_id}"))
            || super::super::regra_css_oculta(html.as_str(), &format!("#{select_id}"))))
        || form.com_id(div_id).any(inline_oculta)
    {
        bail!("{erro}");
    }
    let selects: Vec<_> = form.com_id(select_id).collect();
    let [select] = selects.as_slice() else {
        bail!("{erro}");
    };
    ensure!(
        select.nome() == "select" && !select.presente("disabled") && !inline_oculta(*select),
        "{erro}"
    );
    let ocultos = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some(oculto_name) && !n.presente("disabled"))
        .count();
    ensure!(ocultos == 1, "{erro}");
    Ok(())
}

pub(super) fn verificar_remetente_editavel(
    acao: crate::acao_do_sei::AcaoDoSei,
    html: &HtmlServido,
    form: Elemento<'_>,
) -> anyhow::Result<()> {
    if acao != crate::acao_do_sei::AcaoDoSei::DocumentoAlterarRecebido
        || form.com_id("divRemetente").any(inline_oculta)
        || super::super::regra_css_oculta(html.as_str(), "#txtRemetente")
    {
        bail!("RemetenteSemEdicao");
    }
    let txts: Vec<_> = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some("txtRemetente") && !n.presente("disabled"))
        .collect();
    let [txt] = txts.as_slice() else {
        bail!("RemetenteSemEdicao");
    };
    ensure!(!inline_oculta(*txt), "RemetenteSemEdicao");
    let hdns = form
        .elementos("input")
        .filter(|n| n.atributo("name") == Some("hdnIdRemetente") && !n.presente("disabled"))
        .count();
    ensure!(hdns == 1, "RemetenteSemEdicao");
    Ok(())
}

fn proximo_arg_js(mut s: &str) -> Option<(&str, &str)> {
    s = s.trim_start();
    let aspa = s.as_bytes().first().copied()?;
    if aspa != b'\'' && aspa != b'"' {
        return None;
    }
    let corpo = &s[1..];
    let fim = corpo.find(aspa as char)?;
    let valor = &corpo[..fim];
    let resto = corpo[fim + 1..].trim_start();
    Some((valor, resto))
}

pub(super) fn url_autocomplete_declarada(
    html: &HtmlServido,
    hdn_id: &str,
    txt_id: &str,
) -> Option<String> {
    let mut urls = Vec::new();
    let mut cursor = html.as_str();
    let marcador = "infraAjaxAutoCompletar(";
    while let Some(pos) = cursor.find(marcador) {
        let apos = &cursor[pos + marcador.len()..];
        cursor = apos;
        let Some((arg1, r1)) = proximo_arg_js(apos) else {
            continue;
        };
        let Some(r1) = r1.strip_prefix(',') else {
            continue;
        };
        let Some((arg2, r2)) = proximo_arg_js(r1) else {
            continue;
        };
        let Some(r2) = r2.strip_prefix(',') else {
            continue;
        };
        let Some((url, _)) = proximo_arg_js(r2) else {
            continue;
        };
        if arg1 == hdn_id && arg2 == txt_id && url.starts_with("controlador_ajax.php?") {
            urls.push(url.to_owned());
        }
    }
    match urls.as_slice() {
        [unica] => Some(unica.clone()),
        _ => None,
    }
}

fn itens_xml(xml: &HtmlServido) -> anyhow::Result<Vec<(String, String)>> {
    let parsed = RespostaAjax::ler(xml).context("RespostaAjaxInvalida")?;
    let raizes = parsed.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        bail!("RespostaAjaxInvalida");
    };
    let ler = |item: &XmlElemento, attr: &str| -> anyhow::Result<String> {
        item.atributo(attr)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .context("RespostaAjaxInvalida")
    };
    raiz.descendentes("item")
        .into_iter()
        .map(|item| Ok((ler(item, "id")?, ler(item, "descricao")?)))
        .collect()
}

fn consultar_autocomplete(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    acao_ajax: AcaoAjaxDoSei,
    url: &str,
    termo: &str,
) -> anyhow::Result<Vec<(String, String)>> {
    let op = ConsultaAjax {
        acao_ajax,
        campos: &["palavras_pesquisa"],
        efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
            evidencia: "documento_alterar autocomplete",
        },
    };
    let consulta =
        derivar_consulta_ajax(&op, instalacao, tela, url, &[("palavras_pesquisa", termo)])?;
    let resposta = rede.post(consulta, cookie)?;
    ensure!(resposta.resposta.status_code == 200, "AutocompleteRecusado");
    let mime = resposta.resposta.mime.clone();
    ensure!(
        matches!(
            mime.split(';').next().unwrap_or_default().trim(),
            "application/xml" | "text/xml"
        ),
        "RespostaAjaxInvalida"
    );
    let bytes = ler_limitado(resposta.resposta.corpo, crate::MAX_HTML_BYTES)?;
    let xml = HtmlServido::do_corpo(&bytes, &mime)?;
    itens_xml(&xml)
}

pub(super) fn resolver_contato(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    url: &str,
    pedido: &str,
) -> anyhow::Result<ItemCadastroDocumento> {
    let alvo = norm(pedido);
    let mut itens = consultar_autocomplete(
        rede,
        instalacao,
        tela,
        cookie,
        AcaoAjaxDoSei::ContatoAutoCompletarContextoRi1225,
        url,
        pedido,
    )?;
    let filtrar = |lista: Vec<(String, String)>| -> Vec<(String, String)> {
        lista
            .into_iter()
            .filter(|(_, rotulo)| norm(rotulo) == alvo)
            .collect()
    };
    let mut encontrados = filtrar(itens);
    if encontrados.is_empty()
        && let Some((prefixo, sufixo)) = pedido.trim().rsplit_once(" (")
        && sufixo.ends_with(')')
        && !prefixo.trim().is_empty()
    {
        itens = consultar_autocomplete(
            rede,
            instalacao,
            tela,
            cookie,
            AcaoAjaxDoSei::ContatoAutoCompletarContextoRi1225,
            url,
            prefixo.trim(),
        )?;
        encontrados = filtrar(itens);
    }
    match encontrados.as_slice() {
        [(id, rotulo)] => Ok(ItemCadastroDocumento {
            id: id.clone(),
            rotulo: rotulo.clone(),
        }),
        [] => bail!("ContatoNaoOferecido"),
        _ => bail!("ContatoAmbiguo"),
    }
}

pub(super) fn resolver_assunto(
    rede: &mut Contador<'_, EnvioHttps>,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    url: &str,
    pedido: &str,
) -> anyhow::Result<ItemCadastroDocumento> {
    let itens = consultar_autocomplete(
        rede,
        instalacao,
        tela,
        cookie,
        AcaoAjaxDoSei::AssuntoAutoCompletarRi1223,
        url,
        pedido,
    )?;
    let alvo_norm = norm(pedido);
    let encontrados: Vec<_> = itens
        .into_iter()
        .filter(|(_, rotulo)| {
            codigo_do_assunto(rotulo) == Some(pedido.trim()) || norm(rotulo) == alvo_norm
        })
        .collect();
    match encontrados.as_slice() {
        [(id, rotulo)] => Ok(ItemCadastroDocumento {
            id: id.clone(),
            rotulo: rotulo.clone(),
        }),
        [] => bail!("AssuntoNaoOferecido"),
        _ => bail!("AssuntoAmbiguo"),
    }
}
