use super::{id_da_unidade, ler, link};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer os ZIPs originais conferidos em IES_ACERVO_CACHE"]
fn replay_lixeira_pen3_pen4_no_acervo() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (inst, nome, qtd) in [
        ("pen3", "unidade-listar-lixeira-pen3--5c1966732efc.md", 8),
        ("pen4", "unidade-listar-lixeira-pen4--9ce2efefabca.md", 6),
    ] {
        let card = raiz.join(inst).join(nome);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let [controle, lista] = respostas.as_slice() else {
            panic!("duas respostas de leitura esperadas");
        };
        assert_eq!(
            (controle.metodo, controle.operacao, controle.status),
            ("GET", "procedimento_controlar", 200)
        );
        assert_eq!(
            (lista.metodo, lista.operacao, lista.status),
            ("GET", "lixeira_listar", 200)
        );
        let html = |r: &gravacao::Resposta<'_>| {
            HtmlServido::de_teste(&html_da_resposta(r.interacao).unwrap())
        };
        let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
        let id = id_da_unidade(url_controle).unwrap();
        let controle = html(controle);
        let unidade = crate::controle_reconhecido::unidade_do_controle(&controle).unwrap();
        let url = link(&instalacao, &controle, id).unwrap();
        assert!(lista.interacao["response"]["url"].as_str() == Some(url.as_str()));
        let lista = html(lista);
        let itens = ler(&instalacao, &lista, id, &unidade).expect("lixeira original legível");
        assert_eq!(itens.len(), qtd);
        assert!(
            itens
                .iter()
                .all(|i| !i.data.is_empty() && !i.operacao.is_empty())
        );
        assert!(ler(&instalacao, &lista, "0", &unidade).is_err());
        assert!(ler(&instalacao, &lista, id, "UNIDADE-DIVERGENTE").is_err());
    }
}
