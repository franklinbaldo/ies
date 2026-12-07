use super::{ler, link};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("HTML original")
}

#[test]
#[ignore = "ZIP verificado em IES_ACERVO_CACHE"]
fn replay_painel_de_controle_goias() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/unidade-painel-controle-go--501a577214db.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [controle, painel] = respostas.as_slice() else {
        panic!("Controle e Painel")
    };
    assert_eq!(
        (controle.operacao, controle.metodo, controle.status),
        ("procedimento_controlar", "GET", 200)
    );
    assert_eq!(
        (painel.operacao, painel.metodo, painel.status),
        ("painel_controle_visualizar", "GET", 200)
    );
    let url = controle.interacao["response"]["url"].as_str().unwrap();
    let controle = html(controle);
    let unidade = crate::controle_reconhecido::unidade_do_controle(&controle).unwrap();
    let publicado = link(&instalacao, url, &controle).unwrap();
    assert!(painel.interacao["response"]["url"].as_str() == Some(publicado.as_str()));
    let painel = html(painel);
    let quadros = ler(&painel, &unidade).unwrap();
    assert_eq!(quadros.len(), 7);
    assert_eq!(quadros[0].titulo, "Controles de Prazos");
    assert_eq!(quadros[0].colunas, ["Processos", ""]);
    assert_eq!(
        quadros[0]
            .linhas
            .iter()
            .map(|linha| linha.rotulo.as_str())
            .collect::<Vec<_>>(),
        ["Em andamento", "Atrasados", "Concluídos"]
    );
    assert!(quadros[1].linhas.iter().any(|linha| linha.rotulo
        == "Aguardando retorno de outras unidades"
        && linha.valores.is_empty()));
    assert!(quadros[4].linhas.len() >= 240);
    assert!(ler(&painel, "OUTRA").is_err());
}
