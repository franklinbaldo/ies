//! Interessados do cadastro de processo: autocomplete que a tela publicou.
//! Cada pedido faz uma consulta sem efeito de escrita, por URL assinada
//! observada, e exige identidade unívoca; nenhum nome vira ID inventado.
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, TelaServida, derivar_consulta_ajax, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::{Elemento, ErroXml, RespostaAjax};
use crate::transporte::ler_limitado;
use crate::visao_do_controle::EnvioDoControle;

const PREFIXO: &str = "objAutoCompletarInteressadoRI1225 = new infraAjaxAutoCompletar('hdnIdInteressadoProcedimento','txtInteressadoProcedimento','";
const PREFIXO_DUPLICAR: &str = "objAutoCompletarInteressado = new infraAjaxAutoCompletar('hdnIdInteressado','txtInteressado','";
const AUTOCOMPLETAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::ContatoAutoCompletarContextoRi1225,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "docs/como-o-sei-funciona/inicio-do-processo.md: autocomplete do contato",
    },
};

#[derive(Debug, Clone, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroInteressado {
    AutocompletarNaoDeclarado,
    DerivacaoRecusada(#[source] crate::formulario_web::ErroSubmissaoFormulario),
    NaoOferecido,
    Ambiguo,
    InteressadoControlesAusentes,
    FormularioDosControlesRecusado(#[source] crate::formulario_web::ErroSubmissaoFormulario),
    InteressadoRespostaNaoReconhecida,
    Xml(#[from] ErroXml),
    CorpoDaRespostaIlegivel(#[source] crate::transporte::corpo::ErroCorpoHttp),
    /// Falha observada no transporte do AJAX consultivo, antes da escrita.
    Transporte(#[from] crate::transporte::FalhaTransporte),
}

impl ErroInteressado {
    #[cfg(test)]
    pub(crate) fn status_http(&self) -> Option<&crate::transporte::StatusHttpRecusado> {
        match self {
            Self::Transporte(falha) => falha.status_http(),
            Self::AutocompletarNaoDeclarado
            | Self::DerivacaoRecusada(_)
            | Self::NaoOferecido
            | Self::Ambiguo
            | Self::InteressadoControlesAusentes
            | Self::FormularioDosControlesRecusado(_)
            | Self::InteressadoRespostaNaoReconhecida
            | Self::Xml(_)
            | Self::CorpoDaRespostaIlegivel(_) => None,
        }
    }
}

fn campo_unico(
    form: crate::tela_html::Elemento<'_>,
    elemento: &str,
    nome: &str,
) -> Result<(), ErroInteressado> {
    let mut achados = 0;
    for handle in form.elementos(elemento) {
        let lido = handle.atributo("name");
        if lido == Some(nome) {
            if handle.presente("disabled") {
                return Err(ErroInteressado::InteressadoControlesAusentes);
            }
            achados += 1;
        }
    }
    if achados == 1 {
        Ok(())
    } else {
        Err(ErroInteressado::InteressadoControlesAusentes)
    }
}

/// URL declarada na inicialização do autocomplete, sem executar o script.
/// Também confere os campos reais do formulário que receberá os IDs.
fn url_publicada(html: &crate::tela_html::HtmlServido) -> Result<String, ErroInteressado> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, "frmProcedimentoCadastro")
        .map_err(ErroInteressado::FormularioDosControlesRecusado)?;
    campo_unico(form, "input", "hdnInteressadosProcedimento")?;
    campo_unico(form, "input", "txtInteressadoProcedimento")?;
    campo_unico(form, "select", "selInteressadosProcedimento")?;
    let urls: Vec<&str> = html
        .lines()
        .filter_map(|linha| linha.trim().strip_prefix(PREFIXO))
        .filter_map(|resto| resto.strip_suffix("');"))
        .collect();
    match urls.as_slice() {
        [url] if url.starts_with("controlador_ajax.php?") => Ok((*url).to_owned()),
        _ => Err(ErroInteressado::AutocompletarNaoDeclarado),
    }
}

fn url_publicada_duplicar(html: &crate::tela_html::HtmlServido) -> Result<String, ErroInteressado> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, "frmProcedimentoDuplicar")
        .map_err(ErroInteressado::FormularioDosControlesRecusado)?;
    campo_unico(form, "input", "hdnIdInteressado")?;
    campo_unico(form, "input", "txtInteressado")?;
    let urls: Vec<&str> = html
        .split(PREFIXO_DUPLICAR)
        .skip(1)
        .filter_map(|resto| resto.split("');").next())
        .filter(|url| !url.contains('\'') && !url.contains('\n'))
        .collect();
    match urls.as_slice() {
        [url] if url.starts_with("controlador_ajax.php?") => Ok((*url).to_owned()),
        _ => Err(ErroInteressado::AutocompletarNaoDeclarado),
    }
}

fn itens_da_resposta(xml: &str) -> Result<Vec<(String, String)>, ErroInteressado> {
    let resposta = RespostaAjax::ler(xml)?;
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        return Err(ErroInteressado::InteressadoRespostaNaoReconhecida);
    };
    // Só itens subordinados à raiz oferecida no XML são selecionáveis;
    // outros elementos do documento não são candidatos de interessado.
    let ler = |item: &Elemento, nome: &str| {
        item.atributo(nome)
            .filter(|valor| !valor.is_empty())
            .map(str::to_owned)
            .ok_or(ErroInteressado::InteressadoRespostaNaoReconhecida)
    };
    raiz.descendentes("item")
        .into_iter()
        .map(|item| Ok((ler(item, "id")?, ler(item, "descricao")?)))
        .collect()
}

fn escolher(pedido: &str, itens: &[(String, String)]) -> Result<(String, String), ErroInteressado> {
    let normalizar = |texto: &str| {
        texto
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let pedido = normalizar(pedido);
    let encontrados: Vec<_> = itens
        .iter()
        .filter(|(_, nome)| normalizar(nome) == pedido)
        .collect();
    match encontrados.as_slice() {
        [(id, nome)] => Ok((id.clone(), nome.clone())),
        [] => Err(ErroInteressado::NaoOferecido),
        _ => Err(ErroInteressado::Ambiguo),
    }
}

fn consultar_unico<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    url: &str,
    pedido: &str,
    requisicoes: &mut u32,
) -> Result<(String, String), ErroInteressado> {
    let consulta = derivar_consulta_ajax(
        &AUTOCOMPLETAR,
        instalacao,
        tela,
        url,
        &[("palavras_pesquisa", pedido)],
    )
    .map_err(ErroInteressado::DerivacaoRecusada)?;
    *requisicoes += 1;
    let resposta = envio.post(consulta, cookie)?;
    if resposta.resposta.status_code != 200 {
        return Err(ErroInteressado::Transporte(
            crate::transporte::recusar_status(resposta.resposta),
        ));
    }
    if !matches!(
        resposta
            .resposta
            .mime
            .split(';')
            .next()
            .unwrap_or_default()
            .trim(),
        "application/xml" | "text/xml"
    ) {
        return Err(ErroInteressado::InteressadoRespostaNaoReconhecida);
    }
    let mime = resposta.resposta.mime.clone();
    let bytes = ler_limitado(resposta.resposta.corpo, crate::MAX_HTML_BYTES)?;
    let xml = crate::tela_html::HtmlServido::do_corpo(&bytes, &mime)
        .map_err(ErroInteressado::CorpoDaRespostaIlegivel)?;
    escolher(pedido, &itens_da_resposta(&xml)?)
}

/// Resolve um único interessado na tela `procedimento_duplicar`, antes de confirmar.
pub(crate) fn resolver_duplicar<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    pedido: &str,
) -> Result<(String, String), ErroInteressado> {
    let url = url_publicada_duplicar(tela.html)?;
    let mut dummy = 0;
    consultar_unico(envio, instalacao, tela, cookie, &url, pedido, &mut dummy)
}

/// Resolve um interessado por POST de consulta, sem retry e sem GET extra.
/// A resposta XML informa o ID, não o texto digitado pelo usuário.
pub(crate) fn resolver<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    pedidos: &[String],
    requisicoes: &mut u32,
) -> Result<Vec<(String, String)>, ErroInteressado> {
    if pedidos.is_empty() {
        return Ok(Vec::new());
    }
    let url = url_publicada(tela.html)?;
    let mut resultados = Vec::new();
    for pedido in pedidos {
        let escolhido =
            consultar_unico(envio, instalacao, tela, cookie, &url, pedido, requisicoes)?;
        if !resultados
            .iter()
            .any(|(id, _): &(String, String)| *id == escolhido.0)
        {
            resultados.push(escolhido);
        }
    }
    Ok(resultados)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xml_sem_correspondencia_exata_eh_recusado() {
        let xml =
            "<itens><item id='1' descricao='Pessoa A'/><item id='2' descricao='Pessoa B'/></itens>";
        let itens = itens_da_resposta(xml).unwrap();
        assert!(matches!(
            escolher("Pessoa C", &itens),
            Err(ErroInteressado::NaoOferecido)
        ));
        assert_eq!(
            escolher("Pessoa A", &itens).ok(),
            Some(("1".into(), "Pessoa A".into()))
        );
    }
    #[test]
    fn duplicados_com_nome_igual_sao_ambiguos() {
        let xml =
            "<itens><item id='1' descricao='Pessoa A'/><item id='2' descricao='Pessoa A'/></itens>";
        assert!(matches!(
            escolher("Pessoa A", &itens_da_resposta(xml).unwrap()),
            Err(ErroInteressado::Ambiguo)
        ));
    }
    /// Resposta AJAX sintética adversarial: somente `item` sob a única
    /// raiz `itens` representa interessado oferecido pelo SEI. Um item
    /// alheio à raiz não pode virar ID selecionável na criação #245.
    #[test]
    fn autocomplete_nao_aceita_item_fora_da_raiz_xml() {
        // Estrutura dos itens: autocomplete de interessado publicado no
        // cadastro; o segundo `item` é uma mutação sintética negativa.
        let xml = "<itens><item id='1' descricao='Pessoa A'></item></itens><item id='2' descricao='Pessoa B'></item>";
        // Dois elementos raiz não são XML bem formado: recusado, não filtrado.
        assert!(matches!(
            itens_da_resposta(xml),
            Err(ErroInteressado::Xml(
                crate::resposta_ajax::ErroXml::VariosElementosRaiz
            ))
        ));
        let itens =
            itens_da_resposta("<itens><item id='1' descricao='Pessoa A'></item></itens>").unwrap();
        assert!(matches!(
            escolher("Pessoa B", &itens),
            Err(ErroInteressado::NaoOferecido)
        ));
    }

    #[test]
    fn codificacao_da_lupa_preserva_ids_e_nomes() {
        assert_eq!(
            crate::formulario_web::valor_da_lupa([("1", "Pessoa A"), ("2", "Pessoa B")]),
            "1±Pessoa A¥2±Pessoa B"
        );
    }
}
