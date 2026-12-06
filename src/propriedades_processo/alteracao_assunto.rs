//! Autocomplete de classificação por assunto exibido no cadastro da UnB.
use crate::formulario_web::{ConsultaAjax, EfeitoAvaliado, TelaServida, derivar_consulta_ajax};
use crate::instalacao::Instalacao;
use crate::resposta_ajax::{ErroXml, RespostaAjax};
use crate::transporte::{FalhaTransporte, decodificar_resposta_xml};
use crate::visao_do_controle::EnvioDoControle;

const PREFIXO: &str =
    "objAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','";
const AUTOCOMPLETAR: ConsultaAjax = ConsultaAjax {
    acao_ajax: crate::acao_do_sei::AcaoAjaxDoSei::AssuntoAutoCompletarRi1223,
    campos: &["palavras_pesquisa"],
    efeito: EfeitoAvaliado::ConsultaSemEfeitoObservado {
        evidencia: "cassette processo-alterar-unb, índices 30 e 33: listas de assuntos",
    },
};

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(super) enum ErroAssunto {
    AutocompletarNaoDeclarado,
    Derivacao(#[from] crate::formulario_web::ErroSubmissaoFormulario),
    Transporte(#[from] FalhaTransporte),
    Xml(#[from] ErroXml),
    RespostaNaoReconhecida,
    CodigoNaoOferecido,
    CodigoAmbiguo,
}

fn url_publicada(html: &crate::tela_html::HtmlServido) -> Result<&str, ErroAssunto> {
    let mut urls = html
        .lines()
        .filter_map(|linha| linha.trim().strip_prefix(PREFIXO))
        .filter_map(|resto| resto.strip_suffix("');"));
    match (urls.next(), urls.next()) {
        (Some(url), None) if url.starts_with("controlador_ajax.php?") => Ok(url),
        _ => Err(ErroAssunto::AutocompletarNaoDeclarado),
    }
}

fn escolher(codigo: &str, xml: &str) -> Result<(String, String), ErroAssunto> {
    let resposta = RespostaAjax::ler(xml)?;
    let raizes = resposta.elementos("itens");
    let [raiz] = raizes.as_slice() else {
        return Err(ErroAssunto::RespostaNaoReconhecida);
    };
    let mut encontrado = None;
    for item in raiz.descendentes("item") {
        let id = item
            .atributo("id")
            .ok_or(ErroAssunto::RespostaNaoReconhecida)?;
        let rotulo = item
            .atributo("descricao")
            .ok_or(ErroAssunto::RespostaNaoReconhecida)?;
        let assunto = super::super::tela::assunto_de_opcao(id, rotulo)
            .map_err(|_| ErroAssunto::RespostaNaoReconhecida)?;
        if assunto.codigo == codigo
            && encontrado
                .replace((id.to_owned(), rotulo.to_owned()))
                .is_some()
        {
            return Err(ErroAssunto::CodigoAmbiguo);
        }
    }
    encontrado.ok_or(ErroAssunto::CodigoNaoOferecido)
}

pub(super) fn resolver(
    envio: &mut impl EnvioDoControle,
    instalacao: &Instalacao,
    tela: &TelaServida<'_>,
    cookie: &str,
    codigo: &str,
) -> Result<(String, String), ErroAssunto> {
    let consulta = derivar_consulta_ajax(
        &AUTOCOMPLETAR,
        instalacao,
        tela,
        url_publicada(tela.html)?,
        &[("palavras_pesquisa", codigo)],
    )?;
    let resposta = envio.post(consulta, cookie)?;
    escolher(codigo, &decodificar_resposta_xml(resposta.resposta)?)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cassette::acervo::gravacao;
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
    use crate::tela_html::HtmlServido;
    use std::path::{Path, PathBuf};

    #[test]
    fn codigo_exato_conserva_id_lexical_e_recusa_ambiguidade() {
        let xml = "<itens><item id='022' descricao='000.02 - Primeiro'/></itens>";
        assert!(matches!(escolher("000.02", xml), Ok((id, _)) if id == "022"));
        assert!(matches!(
            escolher("000.2", xml),
            Err(ErroAssunto::CodigoNaoOferecido)
        ));
        let xml = "<itens><item id='022' descricao='000.02 - Primeiro'/><item id='22' descricao='000.02 - Segundo'/></itens>";
        assert!(matches!(
            escolher("000.02", xml),
            Err(ErroAssunto::CodigoAmbiguo)
        ));
    }

    #[test]
    #[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
    fn replay_assunto_alterar_unb_no_acervo() {
        let raiz = Path::new(env!("CARGO_MANIFEST_DIR"));
        let card = raiz.join("cassettes/unb/processo-alterar-unb--01a51d712e73.md");
        let cache =
            PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("diretório de cassettes"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let mut passos = Vec::new();
        for resposta in gravacao::respostas(&captura.json) {
            match (
                resposta.passo,
                resposta.operacao,
                resposta.metodo,
                resposta.status,
            ) {
                (29 | 32, "procedimento_alterar", "GET", 200) => {
                    let html =
                        HtmlServido::de_teste(&html_da_resposta(resposta.interacao).unwrap());
                    assert!(url_publicada(&html).is_ok());
                    passos.push(resposta.passo);
                }
                (30 | 33, "assunto_auto_completar_RI1223", "POST", 200) => {
                    let xml = HtmlServido::do_corpo(
                        &gravacao::corpo(resposta.interacao),
                        &gravacao::mime(resposta.interacao),
                    )
                    .unwrap();
                    let dados = RespostaAjax::ler(&xml).unwrap();
                    let itens = dados.elementos("item");
                    let [item] = itens.as_slice() else {
                        panic!("esperado exatamente um assunto publicado");
                    };
                    let rotulo = item.atributo("descricao").unwrap();
                    let (codigo, _) = rotulo.split_once(" - ").unwrap();
                    assert!(
                        matches!(escolher(codigo, &xml), Ok((id, _)) if Some(id.as_str()) == item.atributo("id"))
                    );
                    passos.push(resposta.passo);
                }
                _ => {}
            }
        }
        assert_eq!(passos, [29, 30, 32, 33]);
    }
}
