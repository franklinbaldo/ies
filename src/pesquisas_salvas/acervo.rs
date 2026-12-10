use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "cassettes públicas verificadas em IES_ACERVO_CACHE"]
fn replay_usuario_listar_pesquisas_salvas() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let casos = [
        (
            "unb/usuario-listar-pesquisas-salvas-unb--0677a94c3998.md",
            Some(1),
        ),
        (
            "go/usuario-listar-pesquisas-salvas-go--fbd1e22b7b97.md",
            Some(0),
        ),
        (
            "ufrj/usuario-listar-pesquisas-salvas-ufrj--4db317beb1c8.md",
            Some(1),
        ),
        (
            "pen3/usuario-listar-pesquisas-salvas-pen3--8220eb1ac559.md",
            None,
        ),
    ];
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for (arquivo, total) in casos {
        let card = raiz.join(arquivo);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let cassette = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&cassette.json).unwrap();
        let interacoes = gravacao::respostas(&cassette.json);
        let [controle, pesquisa, modal] = interacoes.as_slice() else {
            panic!("a captura contém três GETs");
        };
        for (observado, esperado) in [
            (controle, "procedimento_controlar"),
            (pesquisa, "protocolo_pesquisar"),
            (modal, "pesquisa_selecionar"),
        ] {
            assert_eq!(
                (observado.metodo, observado.operacao, observado.status),
                ("GET", esperado, 200)
            );
        }
        let url = |passo: &gravacao::Resposta<'_>| {
            passo.interacao["response"]["url"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let html = |passo: &gravacao::Resposta<'_>| {
            HtmlServido::de_teste(&html_da_resposta(passo.interacao).unwrap())
        };
        let mut proximos = [pesquisa, modal].into_iter();
        let colheita = Colheita::nenhuma();
        let (_, pesquisas) = listar(
            &instalacao,
            &url(controle),
            &html(controle),
            None,
            &colheita,
            |pedida| {
                let esperado = proximos.next().expect("GET da gravação");
                assert!(
                    pedida == url(esperado),
                    "endereço publicado coincide com a gravação"
                );
                Ok(html(esperado))
            },
        )
        .unwrap();
        assert!(proximos.next().is_none());
        if let Some(total) = total {
            assert_eq!(pesquisas.len(), total);
        }
    }
}

#[test]
#[ignore = "cassettes públicas verificadas em IES_ACERVO_CACHE"]
fn replay_seletor_publicado_nas_buscas_de_processo() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let casos = [
        "go/processo-busca-go--a7182b2ab8d7.md",
        "pen1/processo-busca-pen1--c06d64484496.md",
        "pen2/processo-busca-pen2--d577a6abc93e.md",
        "pen3/processo-busca-pen3--08651f97ae2f.md",
        "pen4/processo-busca-pen4--1538da3f0602.md",
        "ufrj/processo-busca-ufrj--afdd24d769a4.md",
        "unb/processo-busca-unb--67c8f2ed35b6.md",
    ];
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    let mut com_oferta = 0;
    let mut sem_oferta = 0;
    for arquivo in casos {
        let card = raiz.join(arquivo);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let cassette = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&cassette.json).unwrap();
        for resposta in gravacao::respostas(&cassette.json)
            .into_iter()
            .filter(|r| r.metodo == "GET" && r.operacao == "protocolo_pesquisar" && r.status == 200)
        {
            let Some(contexto) = Contexto::ler(
                resposta.interacao["response"]["url"]
                    .as_str()
                    .unwrap_or_default(),
            ) else {
                sem_oferta += 1;
                continue;
            };
            let corpo = html_da_resposta(resposta.interacao).unwrap();
            if link_do_seletor(&instalacao, contexto, &HtmlServido::de_teste(&corpo)).is_ok() {
                com_oferta += 1;
            } else {
                sem_oferta += 1;
            }
        }
    }
    println!("GETs formulario de busca: {com_oferta} com seletor / {sem_oferta} sem oferta valida");
    assert!(
        com_oferta > 0,
        "nenhuma cassette de processo buscar publicou o seletor"
    );
}
