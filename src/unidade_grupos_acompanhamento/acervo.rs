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
    let mut aceitam_link = 0;
    let mut aceitam_lista_intermediaria = 0;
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
        let url_lista = respostas[1].interacao["response"]["url"].as_str().unwrap();
        let html_lista = crate::tela_html::HtmlServido::do_corpo(
            &gravacao::corpo(respostas[1].interacao),
            &gravacao::mime(respostas[1].interacao),
        )
        .unwrap();
        let html_controle = crate::tela_html::HtmlServido::do_corpo(
            &gravacao::corpo(respostas[0].interacao),
            &gravacao::mime(respostas[0].interacao),
        )
        .unwrap();
        let unidade = crate::controle_reconhecido::unidade_do_controle(&html_controle).unwrap();
        let link_publicado = crate::cli_unidade_aux::link_de_grupos_na_lista(
            &instalacao,
            url_lista,
            &html_lista,
            &unidade,
        );
        assert!(
            link_publicado.as_deref().is_ok_and(|url| {
                Some(url) == respostas[2].interacao["response"]["url"].as_str()
            }),
            "{sigla}: botão de grupos da lista inicial não corresponde ao GET original"
        );
        let (_pasta, indice) = crate::colheita_do_controle::tests::indice();
        let cookie_valor = "PHPSESSID=ficticio";
        let cookie = CookieDaSessao::sintetico(cookie_valor);
        let colheita = Colheita::do_cookie(&indice, &instalacao, cookie_valor, url_controle);
        let origem = instalacao.url_base();
        let frio = [0, 1, 2];
        let rodar = |passos: &[usize], desmentir: bool| {
            let mut roteiro = passos.iter().copied().enumerate();
            let lista = ler_via(
                url_controle,
                &origem,
                &cookie,
                None,
                &colheita,
                |alvo, _| {
                    let (posicao, indice) = roteiro.next().expect("GET fora do roteiro");
                    let resposta = &respostas[indice];
                    assert_eq!((resposta.metodo, resposta.status), ("GET", 200));
                    assert!(
                        resposta.interacao["response"]["url"].as_str() == Some(alvo),
                        "{sigla}: URL publicada diverge do GET original de {}",
                        resposta.operacao
                    );
                    let corpo = if desmentir && posicao == 0 {
                        respostas[1].interacao
                    } else {
                        resposta.interacao
                    };
                    Ok(RespostaWeb {
                        status_code: i32::try_from(resposta.status).unwrap(),
                        mime: gravacao::mime(corpo),
                        content_length: None,
                        localizacao: None,
                        corpo: Cursor::new(gravacao::corpo(corpo)),
                    })
                },
            )
            .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
            assert!(
                roteiro.next().is_none(),
                "{sigla}: sobraram GETs no roteiro"
            );
            lista
        };
        let lista = rodar(&frio, false);
        let esperada = serde_json::to_value(&lista).unwrap();
        let intermediaria = colheita
            .link_da_unidade(LISTAR_ACOMPANHAMENTOS, None)
            .is_some();
        if colheita.link_da_unidade(LISTAR_GRUPOS, None).is_some() {
            aceitam_link += 1;
            assert_eq!(serde_json::to_value(rodar(&[2], false)).unwrap(), esperada);
            let fallback: &[usize] = if intermediaria {
                &[2, 1, 2]
            } else {
                &[2, 0, 1, 2]
            };
            assert_eq!(
                serde_json::to_value(rodar(fallback, true)).unwrap(),
                esperada
            );
        }
        if intermediaria {
            aceitam_lista_intermediaria += 1;
            if let Some((url, unidade)) = colheita.link_da_unidade(LISTAR_GRUPOS, None) {
                colheita.esquecer_link_lido(LISTAR_GRUPOS, &unidade, &url);
            }
            assert_eq!(
                serde_json::to_value(rodar(&[1, 2], false)).unwrap(),
                esperada,
                "{sigla}: lista intermediária guardada"
            );
        }
        assert!(!lista.unidade.is_empty());
        assert_eq!(
            (lista.total_declarado, lista.itens.len()),
            (total, total),
            "{sigla}"
        );
        assert!(lista.faixa_observada.is_none());
    }
    assert!(
        aceitam_link > 0,
        "nenhuma captura comprovou a oferta reutilizável"
    );
    assert!(
        aceitam_lista_intermediaria > 0,
        "nenhuma captura comprovou o reúso da lista intermediária"
    );
    println!("{aceitam_link} instalações releram o catálogo com um GET");
    println!(
        "{aceitam_lista_intermediaria} instalações abriram o catálogo com dois GETs pela lista intermediária"
    );
}
