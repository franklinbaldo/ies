//! Resolução de interessado na mesma tela da pesquisa (#874).
//! Forma de script, MIME e papel do filtro ainda são contrato sintético;
//! o nome da ação vem dos cards cadastro-busca, não de um URL inventado.
use super::erro_busca::ErroBuscaDeProcesso;
use crate::formulario_web::{
    ConsultaAjax, EfeitoAvaliado, OrigemDaConsultaAjax, TelaServida,
    derivar_consulta_ajax_com_origem, localizar_formulario,
};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::RespostaAjax;
use crate::tela_html::{HtmlServido, arvore, javascript::url_de_autocomplete};
use crate::transporte::{contagem::ContagemDeRequisicoes, ler_limitado, sessao::CookieDaSessao};
use crate::visao_do_controle::EnvioDoControle;

const PREFIXO: &str =
    "objAutoCompletarContato = new infraAjaxAutoCompletar('hdnIdContato','txtContato','";
const PREFIXO_REAL: &str =
    "objAutoCompletarInteressadoRI1225 = new infraAjaxAutoCompletar('hdnIdContato','txtContato','";
const CONSULTA: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::ContatoAutoCompletarPesquisa,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "cards cadastro-busca; consulta sintética, não pesquisa filtrada original",
    },
};
const CONSULTA_REAL: ConsultaAjax = ConsultaAjax {
    campos: &["palavras_pesquisa", "retorno_multiplo"],
    ..CONSULTA
};

fn url_publicada(html: &HtmlServido) -> Result<(String, bool), ErroBuscaDeProcesso> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmPesquisaProtocolo")
        .map_err(|_| ErroBuscaDeProcesso::ContatoNaoDeclarado)?;
    for (nome, tipo) in [("hdnIdContato", "hidden"), ("txtContato", "text")] {
        let campos: Vec<_> = form
            .elementos("input")
            .filter(|campo| campo.atributo("name") == Some(nome))
            .collect();
        let [campo] = campos.as_slice() else {
            return Err(ErroBuscaDeProcesso::ContatoNaoDeclarado);
        };
        if campo.atributo("type") != Some(tipo)
            || campo.presente("disabled")
            || campo.presente("readonly")
        {
            return Err(ErroBuscaDeProcesso::ContatoNaoDeclarado);
        }
    }
    match (
        url_de_autocomplete(&dom, PREFIXO_REAL),
        url_de_autocomplete(&dom, PREFIXO),
    ) {
        (Some(url), None) => Ok((url, publica_retorno_multiplo(html, "txtContato"))),
        (None, Some(url)) => Ok((url, false)),
        _ => Err(ErroBuscaDeProcesso::ContatoNaoDeclarado),
    }
}

/// A UnB 4.0.9 omite esse parâmetro, presente nas outras telas gravadas.
pub(super) fn publica_retorno_multiplo(html: &HtmlServido, campo: &str) -> bool {
    let dom = arvore(html);
    let referencia = format!("document.getElementById('{campo}').value");
    dom.elementos("script")
        .filter(|script| !script.presente("src"))
        .any(|script| {
            script.texto().lines().any(|linha| {
                let linha = linha.trim();
                linha.starts_with("return 'palavras_pesquisa='+")
                    && linha.contains(&referencia)
                    && linha.ends_with("retorno_multiplo=1';")
            })
        })
}

/// O eco sintético de uma resposta HTML deve confirmar a seleção antes de publicar resultados.
pub(super) fn conferir_eco(
    html: &HtmlServido,
    contato: super::filtros::ContatoResolvido<'_>,
) -> Result<(), ErroBuscaDeProcesso> {
    let dom = arvore(html);
    let form = localizar_formulario(&dom, "frmPesquisaProtocolo")
        .map_err(|_| ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida)?;
    super::filtros::campos_do_contato(form, contato, true)
        .map_err(|_| ErroBuscaDeProcesso::ContatoEcoDivergente)?;
    Ok(())
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Sugestao {
    pub(crate) id: String,
    pub(crate) rotulo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) complemento: Option<String>,
}

pub(super) fn itens(xml: &str) -> Result<Vec<Sugestao>, ErroBuscaDeProcesso> {
    let erro = ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida;
    let resposta = RespostaAjax::ler(xml).map_err(|_| erro.clone())?;
    if !resposta.raiz_tem_nome("itens") {
        return Err(erro);
    }
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        return Err(erro);
    };
    raiz.descendentes("item")
        .into_iter()
        .map(|item| {
            let ler = |nome| {
                item.atributo(nome)
                    .filter(|v| !v.trim().is_empty() && !v.chars().any(char::is_control))
                    .map(str::to_owned)
                    .ok_or_else(|| erro.clone())
            };
            Ok(Sugestao {
                id: ler("id")?,
                rotulo: ler("descricao")?,
                complemento: item.atributo("complemento").map(str::to_owned),
            })
        })
        .collect()
}

fn chave(texto: &str) -> String {
    texto
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn designa(alvo: &str, nome: &str) -> bool {
    // Todas as regras exatas têm a mesma precedência no Todos.
    // to_lowercase não reproduz integralmente o casefold do Python.
    chave(nome) == alvo
        || nome
            .split_once(" - ")
            .is_some_and(|(codigo, resto)| chave(codigo) == alvo || chave(resto) == alvo)
        || nome
            .split_once(" (")
            .is_some_and(|(antes, _)| chave(antes) == alvo)
        || nome
            .rsplit_once(" (")
            .is_some_and(|(_, sigla)| sigla.strip_suffix(')').is_some_and(|s| chave(s) == alvo))
}

pub(super) fn escolher(
    pedido: &str,
    candidatos: &[Sugestao],
    pela_sigla: bool,
) -> Result<(String, String), ErroBuscaDeProcesso> {
    let alvo = chave(pedido);
    let identidade = |item: &Sugestao| {
        let visivel = if pela_sigla {
            item.complemento
                .as_deref()
                .filter(|sigla| !sigla.trim().is_empty() && !sigla.chars().any(char::is_control))
                .ok_or(ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida)?
        } else {
            &item.rotulo
        };
        Ok((item.id.clone(), visivel.to_owned()))
    };
    if pela_sigla {
        let mut siglas = candidatos.iter().filter(|item| {
            item.complemento
                .as_deref()
                .is_some_and(|sigla| chave(sigla) == alvo)
        });
        if let Some(item) = siglas.next() {
            return if siglas.next().is_some() {
                Err(ErroBuscaDeProcesso::ContatoAmbiguo)
            } else {
                identidade(item)
            };
        }
    }
    let exatos: Vec<_> = candidatos
        .iter()
        .filter(|item| designa(&alvo, &item.rotulo))
        .collect();
    match exatos.as_slice() {
        [item] => identidade(item),
        [] => match candidatos {
            [item] => identidade(item),
            [] => Err(ErroBuscaDeProcesso::ContatoNaoOferecido),
            _ => Err(ErroBuscaDeProcesso::ContatoAmbiguo),
        },
        _ => Err(ErroBuscaDeProcesso::ContatoAmbiguo),
    }
}

/// Um POST de consulta, contado no mesmo fluxo. Não há fallback nem retry.
/// Um erro aqui impede que o chamador derive ou envie o POST da pesquisa.
pub(super) fn resolver<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &CookieDaSessao,
    pedido: &str,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<(String, String), ErroBuscaDeProcesso> {
    let (url, forma_real) = url_publicada(tela.html)?;
    let (consulta, parametros): (_, &[(&str, &str)]) = if forma_real {
        (CONSULTA_REAL, &[("retorno_multiplo", "1")])
    } else {
        (CONSULTA, &[])
    };
    consultar(
        envio,
        instalacao,
        tela,
        cookie,
        ConsultaPublicada {
            operacao: consulta,
            url: &url,
            pedido,
            parametros,
        },
        requisicoes,
    )
}

pub(super) struct ConsultaPublicada<'a> {
    pub(super) operacao: ConsultaAjax,
    pub(super) url: &'a str,
    pub(super) pedido: &'a str,
    pub(super) parametros: &'a [(&'a str, &'a str)],
}

pub(super) fn consultar<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &CookieDaSessao,
    publicada: ConsultaPublicada<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<(String, String), ErroBuscaDeProcesso> {
    let pedido = publicada.pedido;
    let pela_sigla = publicada.operacao.acao_ajax
        == crate::acao_do_sei::AcaoAjaxDoSei::UsuarioAutoCompletarSigla;
    let sugestoes = consultar_sugestoes(envio, instalacao, tela, cookie, publicada, requisicoes)?;
    escolher(pedido, &sugestoes, pela_sigla)
}

pub(super) fn consultar_sugestoes<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &CookieDaSessao,
    publicada: ConsultaPublicada<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<Vec<Sugestao>, ErroBuscaDeProcesso> {
    consultar_sugestoes_com_origem(
        envio,
        instalacao,
        tela.into(),
        cookie,
        publicada,
        requisicoes,
    )
}

pub(super) fn consultar_sugestoes_com_origem<V: EnvioDoControle>(
    envio: &mut V,
    instalacao: &Instalacao,
    origem: OrigemDaConsultaAjax<'_>,
    cookie: &CookieDaSessao,
    ConsultaPublicada {
        operacao,
        url,
        pedido,
        parametros,
    }: ConsultaPublicada<'_>,
    requisicoes: &mut ContagemDeRequisicoes,
) -> Result<Vec<Sugestao>, ErroBuscaDeProcesso> {
    let mut campos = vec![("palavras_pesquisa", pedido)];
    campos.extend_from_slice(parametros);
    let consulta = derivar_consulta_ajax_com_origem(&operacao, instalacao, origem, url, &campos)
        .map_err(|_| ErroBuscaDeProcesso::ContatoConsultaRecusada)?;
    let cookie = cookie.valor()?;
    requisicoes.registrar();
    let resposta = envio.post(consulta, cookie)?.resposta;
    if resposta.status_code != 200 {
        return Err(crate::transporte::recusar_status(resposta).into());
    }
    if !matches!(
        resposta.mime.split(';').next().unwrap_or_default().trim(),
        "application/xml" | "text/xml"
    ) {
        if crate::mime_web::e_html(&resposta.mime) {
            return match crate::transporte::decodificar_resposta(resposta) {
                Err(crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle) => {
                    Err(crate::transporte::FalhaTransporte::PaginaDeLoginRecebidaNoControle.into())
                }
                _ => Err(ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida),
            };
        }
        return Err(ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida);
    }
    let mime = resposta.mime.clone();
    let bytes = ler_limitado(resposta.corpo, crate::MAX_HTML_BYTES)?;
    let xml = HtmlServido::do_corpo(&bytes, &mime)
        .map_err(|_| ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida)?;
    itens(&xml)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contato_lexical_e_ambiguidade_na_mesma_precedencia() {
        let opcoes = itens("<itens><item id='007' descricao='NOME'/><item id='7' descricao='Outro (NOME)'/></itens>").unwrap();
        assert_eq!(
            escolher("nome", &opcoes, false),
            Err(ErroBuscaDeProcesso::ContatoAmbiguo)
        );
        assert_eq!(
            escolher("Outro", &opcoes, false).unwrap(),
            ("7".into(), "Outro (NOME)".into())
        );
        assert_eq!(escolher("nome", &opcoes[..1], false).unwrap().0, "007");
        assert_eq!(escolher("parcial", &opcoes[..1], false).unwrap().0, "007");
        assert_eq!(
            escolher("parcial", &opcoes, false),
            Err(ErroBuscaDeProcesso::ContatoAmbiguo)
        );
    }

    #[test]
    fn zero_itens_nao_e_html_ou_xml_malformado() {
        assert_eq!(
            escolher("nome", &itens("<itens/>").unwrap(), false),
            Err(ErroBuscaDeProcesso::ContatoNaoOferecido)
        );
        for xml in [
            "<html/>",
            "<itens/><item id='7' descricao='X'/>",
            "<itens><item descricao='X'/></itens>",
        ] {
            assert_eq!(
                itens(xml),
                Err(ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida)
            );
        }
    }

    #[test]
    fn sigla_do_gerador_seleciona_id_e_envia_rotulo_publicado() {
        let opcoes = itens("<itens><item id='007' descricao='Pessoa A' complemento='A10'/><item id='7' descricao='Pessoa B' complemento='A11'/></itens>").unwrap();
        assert_eq!(
            escolher("a10", &opcoes, true).unwrap(),
            ("007".into(), "A10".into())
        );
        assert_eq!(
            escolher("a10", &opcoes, false),
            Err(ErroBuscaDeProcesso::ContatoAmbiguo)
        );
    }

    #[test]
    fn somente_url_literal_unica_da_tela() {
        let url = "controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa";
        let form = "<form id='frmPesquisaProtocolo' name='frmPesquisaProtocolo'><input type='hidden' name='hdnIdContato'><input type='text' name='txtContato'></form>";
        let linha = format!("{PREFIXO}{url}');");
        let html =
            |script: &str| HtmlServido::de_teste(&format!("<script>{script}</script>{form}"));
        assert_eq!(
            url_publicada(&html(&linha)).unwrap(),
            (url.to_owned(), false)
        );
        for script in [
            format!("//{linha}"),
            format!("{linha}\n{linha}"),
            format!("if(false){{\n{linha}\n}}"),
        ] {
            assert_eq!(
                url_publicada(&html(&script)),
                Err(ErroBuscaDeProcesso::ContatoNaoDeclarado)
            );
        }
    }
}
