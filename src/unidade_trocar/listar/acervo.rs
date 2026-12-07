use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "cassettes públicas verificadas em IES_ACERVO_CACHE"]
fn replay_usuario_listar_unidades_com_permissao() {
    let cards = [
        "unb/unidade-troca-e-volta-unb--c834c505aee4.md",
        "ufrj/unidade-troca-e-volta-ufrj--b2c6346c8f1e.md",
        "go/unidade-troca-e-volta-go--adbfaefa1d78.md",
    ];
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for arquivo in cards {
        let card = raiz.join(arquivo);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let cassette = conferir_cassette_ate(&card, &zip, 150_000_000).unwrap();
        let instalacao = gravacao::instalacao(&cassette.json).unwrap();
        let passos = gravacao::respostas(&cassette.json);
        let (controle, tela) = passos
            .windows(2)
            .find_map(|par| match par {
                [a, b]
                    if (a.operacao, a.metodo, a.status)
                        == ("procedimento_controlar", "GET", 200)
                        && (b.operacao, b.metodo, b.status)
                            == ("infra_trocar_unidade", "GET", 200) =>
                {
                    Some((a, b))
                }
                _ => None,
            })
            .expect("o Controle publica a tela seguinte");
        let url = |p: &gravacao::Resposta<'_>| {
            p.interacao["response"]["url"].as_str().unwrap().to_owned()
        };
        let html = |p: &gravacao::Resposta<'_>| {
            HtmlServido::de_teste(&html_da_resposta(p.interacao).unwrap())
        };
        let lista = listar(
            &instalacao,
            &url(controle),
            &html(controle),
            None,
            |pedida| {
                assert!(
                    pedida == url(tela),
                    "a URL publicada é a tela de unidades gravada"
                );
                Ok(html(tela))
            },
        )
        .unwrap();
        assert_eq!(lista.requisicoes, 2);
        assert!(lista.unidades.len() >= 2);
        assert_eq!(
            lista.unidades.iter().filter(|u| **u == lista.ativa).count(),
            1
        );
    }
}
