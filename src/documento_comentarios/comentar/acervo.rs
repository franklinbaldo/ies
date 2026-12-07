use super::{
    RELACAO, conferir_comentarios, derivar, id_do_aceite, ler, ler_cadastro_vazio, url_do_cadastro,
};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::TelaServida;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_cadastro_de_comentario_documental_goias() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/comentarios-ciclo-go--76c984b41a29.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [primeira, cadastro, envio, releitura] = [26, 27, 28, 29].map(|p| &respostas[p - 1]);
    for (r, esperado) in [
        (primeira, ("GET", "comentario_listar", 302)),
        (cadastro, ("GET", "comentario_cadastrar", 200)),
        (envio, ("POST", "comentario_cadastrar", 302)),
        (releitura, ("GET", "comentario_listar", 200)),
    ] {
        assert_eq!((r.metodo, r.operacao, r.status), esperado);
    }
    let id = gravacao::id_procedimento(primeira.interacao).unwrap();
    let relacoes = gravacao::parametro(primeira.interacao, RELACAO);
    let [relacao] = relacoes.as_slice() else {
        panic!("relação documental única")
    };
    let alvo = (id.as_str(), *relacao);
    let url_lista = primeira.interacao["response"]["url"].as_str().unwrap();
    let url = url_do_cadastro(
        &instalacao,
        gravacao::localizacao(primeira.interacao),
        url_lista,
        &id,
        relacao,
    )
    .unwrap();
    assert!(cadastro.interacao["response"]["url"].as_str() == Some(url.as_str()));
    let mime = gravacao::mime(cadastro.interacao);
    let html = HtmlServido::do_corpo(&gravacao::corpo(cadastro.interacao), &mime).unwrap();
    let antes = ler_cadastro_vazio(&instalacao, &html, &id, relacao).unwrap();
    let depois = HtmlServido::do_corpo(
        &gravacao::corpo(releitura.interacao),
        &gravacao::mime(releitura.interacao),
    )
    .unwrap();
    let depois = ler(&instalacao, &depois, &id, relacao).unwrap();
    assert_eq!(depois.itens.len(), 1);
    let texto = depois.itens[0].texto.as_str();
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: codificacao_da_tela(&mime).unwrap(),
    };
    let post = derivar(&instalacao, &tela, alvo, texto).unwrap();
    assert!(envio.interacao["response"]["url"].as_str() == Some(post.url()));
    assert!(
        post.nomes_dos_campos()
            .iter()
            .any(|nome| nome == "txaDescricao")
    );
    let aceito = id_do_aceite(
        &instalacao,
        gravacao::localizacao(envio.interacao),
        post.url(),
        alvo,
    )
    .unwrap();
    conferir_comentarios(&antes, &depois, aceito, texto).unwrap();
}
