//! Consulta de texto padrão publicado no cadastro; não cria documento.
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, ErroSubmissaoFormulario, TelaServida, derivar_consulta_ajax,
    localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::{ErroXml, RespostaAjax};
use crate::tela_html::HtmlServido;
use crate::transporte::{FalhaTransporte, ler_limitado};
use crate::visao_do_controle::EnvioDoControle;

const PREFIXO: &str = "objAutoCompletarTextoPadrao = new infraAjaxAutoCompletar('hdnIdTextoPadrao','txtTextoPadrao','";
const CONSULTA: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::TextoPadraoAutoCompletar,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "Hipótese experimental R270: só treinamento/bancada; efeito externo não comprovado",
    },
};

#[derive(Debug, serde::Serialize)]
pub(crate) struct TextoPadrao {
    pub(crate) id: String,
    pub(crate) nome: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroTextoPadrao {
    ControlesNaoOferecidos,
    AutocompletarNaoDeclarado,
    Formulario(#[from] ErroSubmissaoFormulario),
    Transporte(#[from] FalhaTransporte),
    Corpo(#[from] crate::transporte::corpo::ErroCorpoHttp),
    Xml(#[from] ErroXml),
    RespostaNaoReconhecida,
    NaoOferecido,
    Ambiguo,
}

#[cfg(test)]
pub(super) fn url_publicada(html: &HtmlServido) -> Result<String, ErroTextoPadrao> {
    url_publicada_no_formulario(html, "frmDocumentoCadastro")
}

fn url_publicada_no_formulario(
    html: &HtmlServido,
    formulario: &str,
) -> Result<String, ErroTextoPadrao> {
    let dom = crate::tela_html::arvore(html);
    let form = localizar_formulario(&dom, formulario)?;
    for (nome, tipo, valor) in [
        ("rdoTextoInicial", "radio", Some("T")),
        ("txtTextoPadrao", "text", None),
        ("hdnIdTextoPadrao", "hidden", None),
    ] {
        let controles: Vec<_> = form
            .elementos("input")
            .filter(|campo| {
                campo.atributo("name") == Some(nome)
                    && campo.atributo("type") == Some(tipo)
                    && valor.is_none_or(|v| campo.atributo("value") == Some(v))
            })
            .collect();
        if !matches!(controles.as_slice(), [campo] if !campo.presente("disabled")) {
            return Err(ErroTextoPadrao::ControlesNaoOferecidos);
        }
    }
    crate::tela_html::javascript::url_de_autocomplete(&dom, PREFIXO)
        .ok_or(ErroTextoPadrao::AutocompletarNaoDeclarado)
}

/// Nome exato, não busca parcial; mantém o ID e a descrição da mesma opção.
fn selecionar(xml: &str, nome: &str) -> Result<TextoPadrao, ErroTextoPadrao> {
    let resposta = RespostaAjax::ler(xml)?;
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        return Err(ErroTextoPadrao::RespostaNaoReconhecida);
    };
    let mut selecionado = None;
    for item in raiz.descendentes("item") {
        let (Some(id), Some(descricao)) = (item.atributo("id"), item.atributo("descricao")) else {
            return Err(ErroTextoPadrao::RespostaNaoReconhecida);
        };
        if id.is_empty() || descricao.is_empty() {
            return Err(ErroTextoPadrao::RespostaNaoReconhecida);
        }
        if descricao == nome {
            if selecionado.is_some() {
                return Err(ErroTextoPadrao::Ambiguo);
            }
            selecionado = Some(TextoPadrao {
                id: id.to_owned(),
                nome: descricao.to_owned(),
            });
        }
    }
    selecionado.ok_or(ErroTextoPadrao::NaoOferecido)
}

fn trecho_ascii_pesquisa(nome: &str) -> Option<&str> {
    if nome.is_ascii() {
        return None;
    }
    nome.split(|c: char| !c.is_ascii_alphanumeric() && c != ' ')
        .map(str::trim)
        .filter(|s| s.len() >= 3)
        .max_by_key(|s| s.len())
}

fn sem_diacriticos(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            'ñ' => 'n',
            'Ñ' => 'N',
            outro => outro,
        })
        .collect()
}

fn consultar_nome<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    url: &str,
    pesquisa: &str,
    nome_exato: &str,
) -> Result<TextoPadrao, ErroTextoPadrao> {
    let consulta = derivar_consulta_ajax(
        &CONSULTA,
        instalacao,
        tela,
        url,
        &[("palavras_pesquisa", pesquisa)],
    )?;
    let resposta = envio.post(consulta, cookie)?.resposta;
    if resposta.status_code != 200 {
        return Err(crate::transporte::recusar_status(resposta).into());
    }
    if !matches!(
        resposta.mime.split(';').next().unwrap_or_default().trim(),
        "application/xml" | "text/xml"
    ) {
        return Err(ErroTextoPadrao::RespostaNaoReconhecida);
    }
    let bytes = ler_limitado(resposta.corpo, crate::MAX_HTML_BYTES)?;
    let xml = HtmlServido::do_corpo(&bytes, &resposta.mime)?;
    selecionar(&xml, nome_exato)
}

pub(super) fn resolver<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    nome: &str,
) -> Result<TextoPadrao, ErroTextoPadrao> {
    resolver_no_formulario(
        envio,
        instalacao,
        tela,
        cookie,
        nome,
        "frmDocumentoCadastro",
    )
}

pub(crate) fn resolver_no_formulario<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    nome: &str,
    formulario: &str,
) -> Result<TextoPadrao, ErroTextoPadrao> {
    let url = url_publicada_no_formulario(tela.html, formulario)?;
    let mut tentativa = consultar_nome(envio, instalacao, tela, cookie, &url, nome, nome);
    let trecho = trecho_ascii_pesquisa(nome);
    if matches!(tentativa, Err(ErroTextoPadrao::NaoOferecido))
        && let Some(t) = trecho
    {
        tentativa = consultar_nome(envio, instalacao, tela, cookie, &url, t, nome);
    }
    if matches!(tentativa, Err(ErroTextoPadrao::NaoOferecido)) {
        let ascii = sem_diacriticos(nome);
        if ascii != nome && Some(ascii.as_str()) != trecho {
            tentativa = consultar_nome(envio, instalacao, tela, cookie, &url, &ascii, nome);
        }
    }
    tentativa
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_exato_preserva_id_opaco_e_entidades() {
        let xml =
            "<itens><item id='007' descricao='A &amp; B'/><item id='8' descricao='A'/></itens>";
        let texto = selecionar(xml, "A & B").unwrap();
        assert_eq!(texto.id, "007");
        assert_eq!(texto.nome, "A & B");
        assert!(matches!(
            selecionar(xml, "B"),
            Err(ErroTextoPadrao::NaoOferecido)
        ));
    }

    #[test]
    fn homonimos_e_resposta_sem_id_sao_recusados() {
        let xml = "<itens><item id='1' descricao='A'/><item id='2' descricao='A'/></itens>";
        assert!(matches!(
            selecionar(xml, "A"),
            Err(ErroTextoPadrao::Ambiguo)
        ));
        assert!(matches!(
            selecionar("<itens><item descricao='A'/></itens>", "A"),
            Err(ErroTextoPadrao::RespostaNaoReconhecida)
        ));
    }
    #[test]
    fn declaracao_de_autocomplete_inerte_nao_publica_url() {
        let url = "controlador_ajax.php?acao_ajax=texto_padrao_auto_completar";
        let declaracao = format!("{PREFIXO}{url}');");
        let cadastro = |script: &str| {
            HtmlServido::de_teste(&format!(
                r#"<form id="frmDocumentoCadastro">
                <input name="rdoTextoInicial" type="radio" value="T">
                <input name="txtTextoPadrao" type="text">
                <input name="hdnIdTextoPadrao" type="hidden">
                </form><script>{script}</script>"#
            ))
        };
        assert_eq!(url_publicada(&cadastro(&declaracao)).unwrap(), url);
        // Sintético: uma declaração literal dentro de um callback continua
        // candidata; o replay original é o oráculo de compatibilidade.
        let callback = format!("function inicializar() {{\n{declaracao}\n}}\ninicializar();");
        assert_eq!(url_publicada(&cadastro(&callback)).unwrap(), url);
        for inerte in [
            format!("/*\n{declaracao}\n*/"),
            format!("const exemplo = `\n{declaracao}\n`;"),
            format!("if (false) {{\n{declaracao}\n}}"),
            format!("function inicializar() {{\n{declaracao}\n}}"),
            format!(
                "function inicializar() {{\nif (false) {{\n{declaracao}\n}}\n}}\ninicializar();"
            ),
        ] {
            assert!(matches!(
                url_publicada(&cadastro(&inerte)),
                Err(ErroTextoPadrao::AutocompletarNaoDeclarado)
            ));
        }
    }
}
