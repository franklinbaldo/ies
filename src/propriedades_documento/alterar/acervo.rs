use super::{FLAG, conferir_releitura, derivar, ler_formulario, retorno_confere};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::TelaServida;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .unwrap()
}

#[test]
#[ignore = "ZIP original verificado em IES_ACERVO_CACHE"]
fn replay_alterar_descricao_documental_goias() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/documento-escritas-go--16f83179ecaa.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [get, envio, relida] = [37, 38, 40].map(|passo| &respostas[passo - 1]);
    for (r, metodo, estado) in [
        (get, "GET", 200),
        (envio, "POST", 302),
        (relida, "GET", 200),
    ] {
        assert_eq!(
            (r.metodo, r.operacao, r.status),
            (metodo, "documento_alterar", estado)
        );
    }
    let processo = gravacao::id_procedimento(get.interacao).unwrap();
    let documentos = gravacao::parametro(get.interacao, "id_documento");
    let [documento] = documentos.as_slice() else {
        panic!("identidade do documento")
    };
    assert!(gravacao::parametro(relida.interacao, "id_documento") == [*documento]);
    let alvo = (processo.as_str(), *documento);
    let fonte = html(get);
    let antes = ler_formulario(&fonte, documento, &processo).unwrap();
    let depois = ler_formulario(&html(relida), documento, &processo).unwrap();
    assert!(antes.descricao.is_empty());
    assert!(!depois.descricao.is_empty());
    let descricao = depois.descricao.clone();
    let mime = gravacao::mime(get.interacao);
    let tela = TelaServida {
        url: get.interacao["response"]["url"].as_str().unwrap(),
        html: &fonte,
        codificacao: codificacao_da_tela(&mime).unwrap(),
    };
    let unidade = crate::controle_contexto::unidade_html(&arvore(&fonte)).unwrap();
    let corpo = derivar(&instalacao, &tela, alvo, unidade.as_deref(), &descricao).unwrap();
    assert!(envio.interacao["response"]["url"].as_str() == Some(corpo.url()));
    assert!(
        corpo
            .corpo()
            .split(|byte| *byte == b'&')
            .any(|par| { par.strip_prefix(FLAG.as_bytes()) == Some(b"=2") })
    );
    assert!(
        corpo
            .nomes_dos_campos()
            .iter()
            .any(|nome| nome == "txtDescricao")
    );
    retorno_confere(
        &instalacao,
        crate::acao_do_sei::AcaoDoSei::DocumentoAlterar,
        alvo,
        corpo.url(),
        gravacao::localizacao(envio.interacao),
    )
    .unwrap();
    conferir_releitura(antes, depois, &descricao).unwrap();
}
