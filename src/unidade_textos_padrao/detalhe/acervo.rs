use super::{ACAO, CHAVE_ID, CONSULTAR, Colheita, CookieDaSessao, obter_via};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::indice_local::IndiceLocal;
use crate::instalacao::Instalacao;
use crate::transporte::testes_http::resposta;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer os ZIPs originais conferidos em IES_ACERVO_CACHE"]
fn replay_obter_texto_padrao_sete_instalacoes() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (inst, revisao, sha_conteudo) in [
        (
            "unb",
            "bbbee1686eb0",
            "91c8887ae1876f13dbdaa3b85d197b569702c1246c9fbb1535bbf807ca6cbe0a",
        ),
        (
            "pen1",
            "618c2a168e86",
            "698b6883221eafcdeb006d91f95ed95223c408808841d5fcec57faa5fc78fa4a",
        ),
        (
            "pen2",
            "da45a232da26",
            "2a1b01e750523de2152a4780a19f31f3101d573cf3a364f07ae73ff2112551cf",
        ),
        (
            "ufrj",
            "c62a6cc38fe0",
            "9fe09498d84f391ec1a7950cc0ded5e01b90b7b8716d2c4e3c0c2da2fa0adff6",
        ),
        (
            "pen3",
            "4ae54eddce83",
            "1c3b21220e014817ddc09eea7dc81f7e9bac2d1305d09fb51327d4e53b0e0e4d",
        ),
        (
            "pen4",
            "4fa246f63754",
            "58109608dc56f4cdbb8d0ab3863605bf4f6f1d6865350fb92a186ed90061db10",
        ),
        (
            "go",
            "6a7f6c1a013a",
            "4040bba576834a7aff01b23dd528dba97f46d26f28b38c14efabe0bc87d18cc1",
        ),
    ] {
        let card = raiz
            .join(inst)
            .join(format!("texto-padrao-obter-{inst}--{revisao}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let origem = gravacao::instalacao(&captura.json).unwrap().url_base();
        let passos = gravacao::respostas(&captura.json);
        let [controle, lista, detalhe, lista_relida, detalhe_relido] = passos.as_slice() else {
            panic!("esperados Controle e dois pares de lista e detalhe");
        };
        let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
        let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
        for (lista, detalhe) in [(lista, detalhe), (lista_relida, detalhe_relido)] {
            assert_eq!(lista.operacao, ACAO.como_na_url());
            assert_eq!(detalhe.operacao, CONSULTAR.como_na_url());
            let ids = gravacao::parametro(detalhe.interacao, CHAVE_ID);
            let [id] = ids.as_slice() else {
                panic!("o GET original precisa identificar exatamente um texto");
            };
            let mut roteiro = [controle, lista, detalhe].into_iter();
            let resultado = obter_via(
                url_controle,
                &origem,
                &cookie,
                None,
                id,
                &Colheita::nenhuma(),
                |url, _| {
                    let passo = roteiro
                        .next()
                        .expect("requisição além da sequência de leitura");
                    assert_eq!((passo.metodo, passo.status), ("GET", 200));
                    assert!(passo.interacao["response"]["url"].as_str() == Some(url));
                    let corpo = gravacao::corpo(passo.interacao);
                    let tamanho = corpo.len();
                    Ok(resposta(
                        200,
                        &gravacao::mime(passo.interacao),
                        corpo,
                        Some(tamanho),
                    ))
                },
            )
            .unwrap_or_else(|erro| panic!("{inst}: {erro}"));
            assert!(roteiro.next().is_none() && resultado.id == *id, "{inst}");
            assert!(!resultado.nome.is_empty(), "{inst}");
            assert_eq!(
                hex::encode(Sha256::digest(resultado.conteudo_html.as_bytes())),
                sha_conteudo,
                "{inst}"
            );
        }

        let pasta = std::env::temp_dir().join(format!(
            "ies-texto-padrao-replay-{}-{inst}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let indice = IndiceLocal::em(pasta.join("indice/links.sqlite3"));
        let instalacao = Instalacao::interpretar(&origem).unwrap();
        let colheita =
            Colheita::do_cookie(&indice, &instalacao, "PHPSESSID=ficticio", url_controle);
        let ids = gravacao::parametro(detalhe.interacao, CHAVE_ID);
        let [id] = ids.as_slice() else {
            panic!("{inst}: detalhe sem ID único");
        };
        let tela_detalhe = crate::tela_html::HtmlServido::do_corpo(
            &gravacao::corpo(detalhe.interacao),
            &gravacao::mime(detalhe.interacao),
        )
        .unwrap();
        let dom_detalhe = crate::tela_html::arvore(&tela_detalhe);
        let formulario = crate::formulario_web::localizar_formulario(
            &dom_detalhe,
            "frmTextoPadraoInternoCadastro",
        )
        .unwrap();
        let (_, action_query) = formulario
            .atributo("action")
            .unwrap()
            .split_once('?')
            .unwrap();
        let action =
            crate::consulta_do_controlador::ConsultaDoControlador::ler(action_query).unwrap();
        let sistema_no_action = action.valores("infra_sistema").next().is_some();
        let id_no_action = action.valores(CHAVE_ID).next().is_some();
        let mut frio = [controle, lista, detalhe].into_iter();
        let mut gets_frios = 0;
        let anterior = obter_via(
            url_controle,
            &origem,
            &cookie,
            None,
            id,
            &colheita,
            |url, _| {
                let passo = frio.next().expect("GET extra na leitura fria");
                assert!(passo.interacao["response"]["url"].as_str() == Some(url));
                gets_frios += 1;
                Ok(resposta(
                    200,
                    &gravacao::mime(passo.interacao),
                    gravacao::corpo(passo.interacao),
                    None,
                ))
            },
        )
        .unwrap_or_else(|erro| panic!("{inst}, leitura fria: {erro}"));
        assert!(frio.next().is_none());
        let mut quente = [detalhe].into_iter();
        let mut gets_quentes = 0;
        let atual = obter_via(
            url_controle,
            &origem,
            &cookie,
            None,
            id,
            &colheita,
            |url, _| {
                let passo = quente.next().expect("GET extra na leitura quente");
                assert!(passo.interacao["response"]["url"].as_str() == Some(url));
                gets_quentes += 1;
                Ok(resposta(
                    200,
                    &gravacao::mime(passo.interacao),
                    gravacao::corpo(passo.interacao),
                    None,
                ))
            },
        )
        .unwrap_or_else(|erro| panic!("{inst}, leitura quente: {erro}"));
        assert!(quente.next().is_none());
        assert_eq!(gets_frios, 3, "{inst}: Controle, lista e detalhe");
        assert_eq!(gets_quentes, 1, "{inst}: detalhe oferecido");
        assert_eq!(
            (atual.id, atual.unidade, atual.nome, atual.descricao),
            (
                anterior.id,
                anterior.unidade,
                anterior.nome,
                anterior.descricao
            )
        );
        assert_eq!(atual.conteudo_html, anterior.conteudo_html);
        eprintln!(
            "{inst}: detalhe por ID com oferta validada, 3→1 GETs; action tem sistema={sistema_no_action}, ID={id_no_action}; conteúdo idêntico"
        );
        let _ = std::fs::remove_dir_all(pasta);
    }
}
