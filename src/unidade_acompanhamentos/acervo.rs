//! As listagens originais comprovam página integral, parcial e vazia.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use std::io::Cursor;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_acompanhamentos() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, card, passo, total, linhas) in [
        (
            "pen1",
            "grupo-acompanhamento-ciclo-pen1--f00ee38653c1",
            1,
            25,
            25,
        ),
        (
            "go",
            "grupo-acompanhamento-ciclo-go--085eff32edc1",
            1,
            851,
            50,
        ),
        (
            "ufrj",
            "grupo-acompanhamento-ciclo-ufrj--74c25fd954d7",
            1,
            3,
            3,
        ),
        (
            "unb",
            "grupo-acompanhamento-ciclo-unb--059dd5f2d67b",
            1,
            134,
            50,
        ),
        ("pen2", "unidade-listagens-pen2--9abf29daa712", 6, 14, 14),
        ("pen3", "unidade-listagens-pen3--3b44af03fde1", 6, 4, 4),
        ("pen4", "unidade-listagens-pen4--773bde84df0a", 6, 0, 0),
    ] {
        let card =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("cassettes/{sigla}/{card}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, sigla);
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let respostas = gravacao::respostas(&original.json);
        let url_controle = respostas[0].interacao["response"]["url"].as_str().unwrap();
        let mut roteiro = [
            ("procedimento_controlar", &respostas[0]),
            ("acompanhamento_listar", &respostas[passo]),
        ]
        .into_iter();
        let (_, lista, _) = abrir_lista(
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
            (total, linhas),
            "{sigla}"
        );
        assert_eq!(
            lista.faixa_observada,
            (linhas < total).then_some(Faixa {
                inicio: 1,
                fim: linhas
            })
        );
        assert!(
            lista
                .itens
                .iter()
                .all(|item| !item.usuario.is_empty() && !item.data.is_empty())
        );
    }
}

#[test]
#[ignore = "exige os ZIPs públicos GO e UnB conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_acompanhamentos_paginados() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, revisao, primeiro, ultimo, total) in [
        ("go", "2ea07a6d26ed", 147, 164, 850),
        ("unb", "c15f49b7d3c8", 10, 12, 73),
    ] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/unidade-listagens-{sigla}--{revisao}.md"
        ));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let passos = gravacao::respostas(&original.json);
        let url = |r: &gravacao::Resposta<'_>| {
            r.interacao["response"]["url"].as_str().unwrap().to_owned()
        };
        let resposta = |r: &gravacao::Resposta<'_>| RespostaWeb {
            status_code: i32::try_from(r.status).unwrap(),
            mime: gravacao::mime(r.interacao),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(gravacao::corpo(r.interacao)),
        };
        let mut gets = [0, primeiro].into_iter();
        let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
        let (_, lista, tela) = abrir_lista(
            &url(&passos[0]),
            &instalacao.url_base(),
            &cookie,
            None,
            |alvo, _| {
                let passo = &passos[gets.next().expect("dois GETs")];
                assert_eq!(passo.metodo, "GET");
                assert!(
                    alvo == url(passo),
                    "{sigla}: destino do GET difere da gravação"
                );
                Ok(resposta(passo))
            },
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(gets.next().is_none());
        let mut posts = (primeiro + 1..=ultimo).into_iter();
        let lista = paginacao::ler_todas(&instalacao, &cookie, lista, tela, |post, _| {
            let i = posts.next().expect("POST publicado no roteiro");
            let passo = &passos[i];
            assert_eq!(
                (passo.metodo, passo.operacao, passo.status),
                ("POST", "acompanhamento_listar", 200)
            );
            assert!(
                post.url() == url(passo),
                "{sigla}: action diferente do POST gravado no passo {i}"
            );
            let indice = if i == ultimo { 0 } else { i - primeiro };
            let corpo = std::str::from_utf8(post.corpo()).unwrap();
            assert!(
                corpo
                    .split('&')
                    .any(|parte| parte == format!("hdnInfraPaginaAtual={indice}"))
            );
            assert!(
                corpo
                    .split('&')
                    .any(|parte| parte == "selGrupoAcompanhamento=")
            );
            assert!(
                corpo
                    .split('&')
                    .any(|parte| parte == "txtPalavrasPesquisaAcompanhamento=")
            );
            Ok(crate::formulario_web::RespostaDoPost {
                resposta: resposta(passo),
                localizacao: None,
            })
        })
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(posts.next().is_none());
        assert_eq!(
            (lista.total_declarado, lista.itens.len()),
            (total, total),
            "{sigla}"
        );
        assert_eq!(
            lista.faixa_observada,
            Some(Faixa {
                inicio: 1,
                fim: total
            })
        );
    }
}
