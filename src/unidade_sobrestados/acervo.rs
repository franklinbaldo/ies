//! Replay de Controle e da lista original dos sete roteiros unidade-listagens.
use super::{ACAO, web};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

const CASOS: [(&str, &str, usize); 7] = [
    ("unb", "c15f49b7d3c8", 0),
    ("pen1", "8e8a0d08f04c", 1),
    ("pen2", "9abf29daa712", 3),
    ("ufrj", "57fa2e52f11a", 2),
    ("pen3", "3b44af03fde1", 1),
    ("pen4", "773bde84df0a", 0),
    ("go", "2ea07a6d26ed", 7),
];

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    assert_eq!(resposta.metodo, "GET");
    assert_eq!(resposta.status, 200);
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("corpo e charset do GET")
}

#[test]
#[ignore = "replay manual: requer os sete ZIPs verificados em IES_ACERVO_CACHE"]
fn replay_listar_sobrestados_original() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for (nome, revisao, total) in CASOS {
        let card = raiz
            .join(nome)
            .join(format!("unidade-listagens-{nome}--{revisao}.md"));
        let zip = archive_filename(&card).expect("card OKF");
        let zip = ZipDoAcervo::ler(&cache.join(zip)).expect("ZIP do acervo em cache");
        let cassette =
            conferir_cassette_ate(&card, &zip, 120_000_000).expect("cassette verificada");
        assert_eq!(cassette.instalacao, nome);
        let instalacao = gravacao::instalacao(&cassette.json).expect("instalação gravada");
        let respostas = gravacao::respostas(&cassette.json);
        let listas: Vec<_> = respostas
            .iter()
            .filter(|r| r.operacao == ACAO.como_na_url())
            .collect();
        let [lista] = listas.as_slice() else {
            panic!("{nome}: GET da lista único");
        };
        let controle = respostas
            .iter()
            .rev()
            .find(|r| {
                r.passo < lista.passo && r.operacao == "procedimento_controlar" && r.status == 200
            })
            .expect("Controle gravado antes da lista");
        let url_controle = controle.interacao["response"]["url"]
            .as_str()
            .expect("URL do Controle");
        let url_lista = lista.interacao["response"]["url"]
            .as_str()
            .expect("URL da lista");
        let (_, lida) = web::ler_com(&instalacao, url_controle, &html(controle), None, |url| {
            assert!(
                url == url_lista,
                "{nome}: o link derivado precisa ser o GET gravado"
            );
            Ok(html(lista))
        })
        .unwrap_or_else(|e| panic!("{nome}: fluxo da CLI recusou a lista: {e:?}"));
        assert_eq!(lida.total_declarado, total, "{nome}");
        assert_eq!(lida.total_observado, total, "{nome}");
        assert_eq!(
            lida.faixa_observada,
            (total > 0).then_some(crate::legenda::Faixa {
                inicio: 1,
                fim: total
            }),
            "{nome}"
        );
        assert!(
            lida.sobrestados.iter().all(|s| {
                s.vinculacao.is_none()
                    && !s.usuario.is_empty()
                    && !s.data_sobrestamento.is_empty()
                    && !s.motivo.is_empty()
            }),
            "{nome}: campos observados e vínculos vazios"
        );
        println!(
            "{nome}: {} linha(s), GET do menu conferido",
            lida.total_observado
        );
    }
}
