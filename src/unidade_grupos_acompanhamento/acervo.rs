//! As respostas iniciais do ciclo comprovam a navegação sem as escritas gravadas.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_grupos_acompanhamento() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, revisao, total) in [
        ("pen1", "f00ee38653c1", 8),
        ("go", "085eff32edc1", 239),
        ("ufrj", "74c25fd954d7", 2),
        ("unb", "059dd5f2d67b", 87),
    ] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/grupo-acompanhamento-ciclo-{sigla}--{revisao}.md"
        ));
        let arquivo = archive_filename(&card).unwrap();
        let zip = ZipDoAcervo::ler(&cache.join(arquivo)).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, sigla);
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let respostas = gravacao::respostas(&original.json);
        let url_controle = respostas[0].interacao["response"]["url"].as_str().unwrap();
        let mut roteiro = [
            ("procedimento_controlar", &respostas[0]),
            ("acompanhamento_listar", &respostas[1]),
            ("grupo_acompanhamento_listar", &respostas[2]),
        ]
        .into_iter();
        let lista = ler_via(
            url_controle,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            |alvo, _| {
                let (acao, resposta) = roteiro.next().expect("três GETs");
                assert_eq!(
                    (resposta.operacao, resposta.metodo, resposta.status),
                    (acao, "GET", 200)
                );
                assert!(
                    resposta.interacao["response"]["url"].as_str() == Some(alvo),
                    "{sigla}: URL publicada diverge do GET original de {acao}"
                );
                Ok(RespostaWeb {
                    status_code: i32::try_from(resposta.status).unwrap(),
                    mime: gravacao::mime(resposta.interacao),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(gravacao::corpo(resposta.interacao)),
                })
            },
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(roteiro.next().is_none());
        assert!(!lista.unidade.is_empty());
        assert_eq!(
            (lista.total_declarado, lista.itens.len()),
            (total, total),
            "{sigla}"
        );
        assert!(lista.faixa_observada.is_none());
    }
}
