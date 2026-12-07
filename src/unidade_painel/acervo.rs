use super::{ler, link};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use iesei::unidade_painel::Quadro;
use std::path::{Path, PathBuf};

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("HTML original")
}

fn quadros_da_cassette(caminho: &str) -> Vec<Quadro> {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes")
        .join(caminho);
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let mut fluxos = respostas.windows(2).filter_map(|passos| match passos {
        [controle, painel]
            if controle.operacao == "procedimento_controlar"
                && painel.operacao == "painel_controle_visualizar" =>
        {
            Some((controle, painel))
        }
        _ => None,
    });
    let (controle, painel) = fluxos
        .next()
        .unwrap_or_else(|| panic!("Controle e Painel em {caminho}"));
    assert!(fluxos.next().is_none(), "Mais de um painel em {caminho}");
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
    let quadros = ler(&painel, &unidade).unwrap_or_else(|erro| panic!("{caminho}: {erro:#}"));
    assert!(ler(&painel, "OUTRA").is_err());
    quadros
}

#[test]
#[ignore = "ZIP verificado em IES_ACERVO_CACHE"]
fn replay_painel_de_controle_goias() {
    let quadros = quadros_da_cassette("go/unidade-painel-controle-go--501a577214db.md");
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
}

#[test]
#[ignore = "ZIPs verificados em IES_ACERVO_CACHE"]
fn replay_painel_de_controle_seis_instalacoes() {
    for caminho in [
        "unb/unidade-painel-controle-unb--3008a3943807.md",
        "ufrj/unidade-painel-controle-ufrj--e2c2142516e0.md",
        "pen1/unidade-painel-controle-pen1--5a4b1d4eb87d.md",
        "pen2/unidade-painel-controle-pen2--093f089b33ce.md",
        "pen3/unidade-painel-controle-pen3--057576108a41.md",
        "pen4/unidade-painel-controle-pen4--2f8828067704.md",
    ] {
        let quadros = quadros_da_cassette(caminho);
        assert!(
            quadros.iter().any(|quadro| !quadro.linhas.is_empty()),
            "{caminho}"
        );
    }
}
