//! O replay confere estrutura e contagem sem registrar o histórico pessoal.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige ZIP público conferido em IES_ACERVO_CACHE"]
fn replay_original_usuario_acessos() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let zip = ZipDoAcervo::ler(&cache.join("lote-c7a4af8d9d70ddc3.zip")).unwrap();
    for (sigla, revisao) in [("go", "d97cef20928d"), ("unb", "17d664d31986")] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/usuario-listar-acessos-{sigla}--{revisao}.md"
        ));
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, sigla);
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let respostas = gravacao::respostas(&original.json);
        let url_controle = respostas[0].interacao["response"]["url"].as_str().unwrap();
        let mut roteiro = [
            ("procedimento_controlar", &respostas[0]),
            ("infra_acesso_usuario_listar", &respostas[1]),
        ]
        .into_iter();
        let lista = ler_via(
            url_controle,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            |alvo, _| {
                let (acao, resposta) = roteiro.next().expect("dois GETs");
                assert_eq!(
                    (resposta.operacao, resposta.metodo, resposta.status),
                    (acao, "GET", 200)
                );
                assert!(
                    resposta.interacao["response"]["url"].as_str() == Some(alvo),
                    "{sigla}: URL publicada diverge do GET original"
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
        assert_eq!(
            (lista.total_declarado, lista.itens.len()),
            (10, 10),
            "{sigla}"
        );
    }
}
