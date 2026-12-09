use super::{ACAO, Colheita, CookieDaSessao, catalogo_via};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::transporte::testes_http::resposta;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer os sete ZIPs originais em IES_ACERVO_CACHE"]
fn replay_unidade_textos_padrao_sete_instalacoes() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (inst, hash, total, sem_descricao) in [
        ("unb", "c15f49b7d3c8", 14, 3),
        ("pen1", "8e8a0d08f04c", 7, 1),
        ("pen2", "9abf29daa712", 2, 0),
        ("ufrj", "57fa2e52f11a", 6, 1),
        ("pen3", "3b44af03fde1", 1, 0),
        ("pen4", "773bde84df0a", 1, 0),
        ("go", "2ea07a6d26ed", 94, 26),
    ] {
        let card = raiz
            .join(inst)
            .join(format!("unidade-listagens-{inst}--{hash}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(captura.instalacao, inst);
        let origem = gravacao::instalacao(&captura.json).unwrap().url_base();
        let respostas = gravacao::respostas(&captura.json);
        let localizar = |acao| {
            let mut passos = respostas.iter().filter(|r| r.operacao == acao);
            let passo = passos.next().expect("resposta original ausente");
            assert!(passos.next().is_none());
            assert_eq!((passo.metodo, passo.status), ("GET", 200));
            passo
        };
        let controle = localizar("procedimento_controlar");
        let lista = localizar(ACAO.como_na_url());
        let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
        let mut roteiro = [controle, lista].into_iter();
        let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
        let obtida = catalogo_via(
            url_controle,
            &origem,
            &cookie,
            None,
            &Colheita::nenhuma(),
            |url, _| {
                let passo = roteiro
                    .next()
                    .expect("requisição além da sequência observada");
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
        assert!(roteiro.next().is_none());
        let tela = super::TelaDoControle {
            url: obtida.url,
            html: obtida.html,
            mime: obtida.mime,
            instalacao: obtida.instalacao,
        };
        assert!(
            crate::bloco_cli::conferir_escopo_da_lista(
                &tela,
                &tela.html,
                super::FORMULARIO,
                ACAO,
                &obtida.lista.unidade
            )
            .is_some(),
            "{inst}: a lista gravada precisa confirmar o escopo do link"
        );
        let obtida = obtida.lista;
        assert_eq!(
            (obtida.total_declarado, obtida.itens.len()),
            (total, total),
            "{inst}"
        );
        assert_eq!(
            obtida
                .itens
                .iter()
                .filter(|item| item.descricao.is_empty())
                .count(),
            sem_descricao,
            "{inst}"
        );
    }
}
