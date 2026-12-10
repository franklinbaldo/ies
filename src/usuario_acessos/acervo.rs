//! O replay confere estrutura e contagem sem registrar o histórico pessoal.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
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
        let pasta = std::env::temp_dir().join(format!(
            "ies-usuario-acessos-{sigla}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let indice = IndiceLocal::em(pasta.join("indice/links.sqlite3"));
        let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
        let colheita =
            Colheita::do_cookie(&indice, &instalacao, "PHPSESSID=ficticio", url_controle);
        let mut gets_frios = 0;
        let mut roteiro = [
            ("procedimento_controlar", &respostas[0]),
            ("infra_acesso_usuario_listar", &respostas[1]),
        ]
        .into_iter();
        let lista = ler_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &colheita,
            |alvo, _| {
                gets_frios += 1;
                let (acao, resposta) = roteiro.next().expect("dois GETs");
                assert_eq!(
                    (resposta.operacao, resposta.metodo, resposta.status),
                    (acao, "GET", 200)
                );
                assert!(resposta.interacao["response"]["url"].as_str() == Some(alvo));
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
        let acesso_original = respostas[1].interacao["response"]["url"].as_str().unwrap();
        let pasta_com_colheita = pasta.with_file_name(format!(
            "ies-usuario-acessos-reuso-{sigla}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&pasta_com_colheita);
        let indice_com_colheita = IndiceLocal::em(pasta_com_colheita.join("indice/links.sqlite3"));
        let colheita_comum = Colheita::do_cookie(
            &indice_com_colheita,
            &instalacao,
            "PHPSESSID=ficticio",
            url_controle,
        );
        assert!(
            colheita_comum
                .link_da_unidade(AcaoDoSei::InfraAcessoUsuarioListar, None)
                .is_none(),
            "{sigla}: índice inicial não vazio"
        );
        let controle_html = HtmlServido::do_corpo(
            &gravacao::corpo(&respostas[0].interacao),
            &gravacao::mime(&respostas[0].interacao),
        )
        .unwrap();
        colheita_comum.colher(&controle_html, None);
        assert!(
            colheita_comum
                .link_da_unidade(AcaoDoSei::InfraAcessoUsuarioListar, None)
                .is_some_and(|(url, _)| url == acesso_original),
            "{sigla}: menu colhido não corresponde à lista original"
        );
        let mut gets_com_colheita = 0;
        let lista_com_colheita = ler_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &colheita_comum,
            |alvo, _| {
                gets_com_colheita += 1;
                assert!(alvo == acesso_original);
                Ok(RespostaWeb {
                    status_code: i32::try_from(respostas[1].status).unwrap(),
                    mime: gravacao::mime(&respostas[1].interacao),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(gravacao::corpo(&respostas[1].interacao)),
                })
            },
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert_eq!(gets_com_colheita, 1, "{sigla}: oferta do Controle");
        assert_eq!(
            [1 + gets_frios, 1 + gets_com_colheita],
            [3, 2],
            "{sigla}: jornada Controle→lista"
        );
        assert_eq!(
            (
                lista_com_colheita.total_declarado,
                lista_com_colheita.itens.len()
            ),
            (10, 10),
            "{sigla}"
        );
        let _ = std::fs::remove_dir_all(pasta_com_colheita);
        assert!(
            colheita
                .link_da_unidade(AcaoDoSei::InfraAcessoUsuarioListar, None)
                .is_some()
        );
        let mut gets_quentes = 0;
        let quente = ler_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &colheita,
            |alvo, _| {
                gets_quentes += 1;
                assert!(alvo == acesso_original);
                Ok(RespostaWeb {
                    status_code: i32::try_from(respostas[1].status).unwrap(),
                    mime: gravacao::mime(respostas[1].interacao),
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(gravacao::corpo(respostas[1].interacao)),
                })
            },
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert_eq!(gets_quentes, 1, "{sigla}: oferta aquecida");
        assert_eq!((quente.total_declarado, quente.itens.len()), (10, 10));

        let mut gets_fallback = 0;
        let fallback = ler_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &colheita,
            |alvo, _| {
                let (status, mime, corpo) = match gets_fallback {
                    0 => {
                        assert!(alvo == acesso_original);
                        (
                            200,
                            "text/html; charset=utf-8".into(),
                            b"<html></html>".to_vec(),
                        )
                    }
                    1 => {
                        assert!(alvo == url_controle);
                        (
                            i32::try_from(respostas[0].status).unwrap(),
                            gravacao::mime(respostas[0].interacao),
                            gravacao::corpo(respostas[0].interacao),
                        )
                    }
                    2 => {
                        assert!(alvo == acesso_original);
                        (
                            i32::try_from(respostas[1].status).unwrap(),
                            gravacao::mime(respostas[1].interacao),
                            gravacao::corpo(respostas[1].interacao),
                        )
                    }
                    _ => panic!("GET inesperado na releitura"),
                };
                gets_fallback += 1;
                Ok(RespostaWeb {
                    status_code: status,
                    mime,
                    content_length: None,
                    localizacao: None,
                    corpo: Cursor::new(corpo),
                })
            },
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert_eq!(gets_fallback, 3, "{sigla}: fallback de oferta inválida");
        assert_eq!((fallback.total_declarado, fallback.itens.len()), (10, 10));
        let _ = std::fs::remove_dir_all(pasta);
    }
}
