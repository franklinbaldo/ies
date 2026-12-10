use super::*;
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige o ZIP original em IES_ACERVO_CACHE"]
fn replay_original_cancelamento_de_publicacao_unb() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/documento-publicacao-unb--5ea56c71de51.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&original.json).unwrap();
    let respostas = gravacao::respostas(&original.json);
    let [antes, lista, post, depois] = &respostas[33..37] else {
        panic!("ciclo original de cancelamento incompleto");
    };
    for (passo, esperado) in [
        (antes, ("GET", "procedimento_visualizar", 200)),
        (lista, ("GET", LISTA.como_na_url(), 200)),
        (post, ("POST", CANCELAR.como_na_url(), 302)),
        (depois, ("GET", "procedimento_visualizar", 200)),
    ] {
        assert_eq!((passo.metodo, passo.operacao, passo.status), esperado);
    }
    let processo = gravacao::id_procedimento(antes.interacao).unwrap();
    let ids = gravacao::parametro(lista.interacao, "id_documento");
    let [documento] = ids.as_slice() else {
        panic!("identidade do documento ambígua")
    };
    let arvore_antes = HtmlServido::de_teste(&html_da_resposta(antes.interacao).unwrap());
    let nup = nup_declarado_na_arvore(&arvore_antes).unwrap();
    let estrutura = ler_arvore(&arvore_antes, &nup, &processo).unwrap();
    let numero = estrutura
        .documentos
        .iter()
        .find(|d| d.id == *documento)
        .unwrap()
        .numero_sei
        .as_deref()
        .unwrap();
    let url = link(&instalacao, &arvore_antes, documento, &processo).expect("oferta original");
    assert!(lista.interacao["response"]["url"].as_str() == Some(url.as_str()));
    let html = HtmlServido::de_teste(&html_da_resposta(lista.interacao).unwrap());
    let dom = arvore(&html);
    let form = localizar_formulario(&dom, FORM).unwrap();
    let action_lista = form.atributo("action").unwrap();
    let action_cancelamento =
        decodificar_atributo(&url_da_acao_individual_inline(&dom, FORM, "acaoCancelar").unwrap());
    assert!(
        matches!(
            (
                gravacao::unidade_numerica_unica(
                    antes.interacao["response"]["url"].as_str().unwrap()
                ),
                gravacao::unidade_numerica_unica(action_lista),
                gravacao::unidade_numerica_unica(lista.interacao["response"]["url"].as_str().unwrap()),
                gravacao::unidade_numerica_unica(&action_cancelamento)
            ),
            (Some(arvore), Some(formulario), Some(get), Some(cancelar))
                if arvore == formulario && formulario == get && get == cancelar
        ),
        "unidade numérica da árvore, formulário, GET e cancelamento deve coincidir"
    );
    let publicacao = form
        .com_id("hdnInfraItens")
        .next()
        .unwrap()
        .atributo("value")
        .unwrap();
    let alvo = Alvo {
        documento,
        processo: &processo,
        numero,
        publicacao,
    };
    let mime = gravacao::mime(lista.interacao);
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime).unwrap(),
    };
    let submissao = preparar(&instalacao, &tela, None, alvo).unwrap();
    assert!(post.interacao["response"]["url"].as_str() == Some(submissao.url()));
    let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
    assert!(
        corpo
            .split('&')
            .any(|p| p.strip_prefix("hdnInfraItemId=") == Some(publicacao))
    );
    assert!(corpo.split('&').any(|p| p == "hdnInfraItensSelecionados="));
    assert!(
        preparar(
            &instalacao,
            &tela,
            None,
            Alvo {
                publicacao: "0",
                ..alvo
            }
        )
        .is_err()
    );
    aceite(
        gravacao::localizacao(post.interacao).unwrap(),
        submissao.url(),
        alvo,
    )
    .unwrap();
    let arvore_depois = HtmlServido::de_teste(&html_da_resposta(depois.interacao).unwrap());
    let estrutura = ler_arvore(&arvore_depois, &nup, &processo).unwrap();
    assert!(
        estrutura
            .documentos
            .iter()
            .any(|d| d.id == *documento && d.numero_sei.as_deref() == Some(numero))
    );
    assert!(verificar(&instalacao, &arvore_antes, alvo).is_err());
    verificar(&instalacao, &arvore_depois, alvo).unwrap();
}
