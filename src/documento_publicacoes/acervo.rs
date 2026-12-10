use super::{ler, ler_com_escopo, link};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_publicacoes_documentais_ufrj_no_acervo() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/documento-listar-publicacoes-ufrj--766527cd2023.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&original.json).unwrap();
    let respostas = gravacao::respostas(&original.json);
    let arvore = &respostas[3];
    let lista = &respostas[4];
    assert_eq!(
        (arvore.metodo, arvore.operacao, arvore.status),
        ("GET", "procedimento_visualizar", 200)
    );
    assert_eq!(
        (lista.metodo, lista.operacao, lista.status),
        ("GET", "publicacao_listar", 200)
    );
    let processo = gravacao::id_procedimento(arvore.interacao).unwrap();
    assert!(gravacao::id_procedimento(lista.interacao).as_deref() == Some(processo.as_str()));
    let ids = gravacao::parametro(lista.interacao, "id_documento");
    let [doc] = ids.as_slice() else {
        panic!("documento da lista ausente ou ambíguo");
    };
    let html = html_da_resposta(arvore.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&html).unwrap();
    let lida = ler_arvore(&html, &nup, &processo).unwrap();
    let doc = lida.documentos.iter().find(|d| d.id == *doc).unwrap();
    let numero = doc.numero_sei.as_deref().unwrap();
    let url = link(&instalacao, &html, &doc.id, &processo).expect("oferta original na barra");
    assert!(lista.interacao["response"]["url"].as_str() == Some(url.as_str()));
    let tela = HtmlServido::de_teste(&html_da_resposta(lista.interacao).unwrap());
    let dom = crate::tela_html::arvore(&tela);
    let mut formularios = dom.com_id("frmPublicacaoLista");
    let formulario = formularios.next().unwrap();
    assert!(formulario.nome() == "form" && formularios.next().is_none());
    let action = formulario.atributo("action").unwrap();
    assert!(
        matches!(
            (
                gravacao::unidade_numerica_unica(
                    arvore.interacao["response"]["url"].as_str().unwrap()
                ),
                gravacao::unidade_numerica_unica(&url),
                gravacao::unidade_numerica_unica(
                    lista.interacao["response"]["url"].as_str().unwrap()
                ),
                gravacao::unidade_numerica_unica(action)
            ),
            (Some(arvore), Some(oferta), Some(get), Some(formulario))
                if arvore == oferta && oferta == get && get == formulario
        ),
        "unidade numérica da árvore, oferta, GET e formulário deve coincidir"
    );
    let itens = ler_com_escopo(&instalacao, &tela, (&doc.id, &processo), numero, Some(&url))
        .expect("lista original confirma o escopo");
    let [item] = itens.as_slice() else {
        panic!("uma publicação observada");
    };
    for texto in [
        &item.tipo,
        &item.veiculo,
        &item.data,
        &item.motivo,
        &item.resumo,
    ] {
        assert!(!texto.is_empty());
    }
    assert!(ler(&instalacao, &tela, (&doc.id, &processo), "0").is_err());
    assert!(ler(&instalacao, &tela, ("0", &processo), numero).is_err());
}
