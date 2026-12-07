//! Replay somente de respostas originais a GET, sem rede.
use super::{Erro, Ponto, ler_tela, link_dos_pontos_de_controle};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

pub(super) fn carregar(card: &str) -> serde_json::Value {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes")
        .join(card);
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
        .expect("ZIP verificado no cache");
    conferir_cassette_ate(&card, &zip, 120_000_000)
        .expect("integridade da gravação")
        .json
}

pub(super) fn html(resposta: &Resposta<'_>) -> HtmlServido {
    assert_eq!(resposta.metodo, "GET");
    assert_eq!(resposta.status, 200);
    let mime = gravacao::mime(resposta.interacao);
    assert_eq!(mime, "text/html; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(resposta.interacao), &mime).expect("HTML gravado")
}

#[test]
#[ignore = "ZIP original verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_pontos_de_controle_da_ufrj() {
    let json = carregar("ufrj/processo-ponto-de-controle-ufrj--5fb44c4e6a8b.md");
    let instalacao = gravacao::instalacao(&json).expect("instalação gravada");
    let respostas = gravacao::respostas(&json);
    let opcoes = [
        ("1", "1 - Iniciado"),
        ("2", "2 - inclusão de documentos"),
        ("3", "3 - Conclusão do Processo"),
    ]
    .map(|(id, rotulo)| Ponto {
        id: id.into(),
        rotulo: rotulo.into(),
    });
    for (arvore, tela, atual, historico) in [
        (10, 11, None, None),
        (12, 13, None, None),
        (14, 15, None, None),
        (16, 17, None, None),
        (21, 22, Some("1"), Some(&["1 - Iniciado"][..])),
        (23, 24, Some("1"), Some(&["1 - Iniciado"][..])),
        (
            28,
            27,
            None,
            Some(&["[Ponto de Controle removido]", "1 - Iniciado"][..]),
        ),
    ] {
        let arvore = &respostas[arvore - 1];
        let tela = &respostas[tela - 1];
        let id = gravacao::id_procedimento(arvore.interacao).expect("identidade da árvore");
        assert_eq!(arvore.operacao, "procedimento_visualizar");
        assert_eq!(tela.operacao, "andamento_situacao_gerenciar");
        assert_eq!(
            gravacao::id_procedimento(tela.interacao).as_deref(),
            Some(id.as_str())
        );
        let link = link_dos_pontos_de_controle(&instalacao, html(arvore).as_str(), &id)
            .expect("oferta na barra");
        assert!(
            tela.interacao["response"]["url"].as_str() == Some(link.as_str()),
            "destino da oferta diverge do GET gravado"
        );
        let lido =
            ler_tela(&html(tela), &instalacao, &id, &link).expect("leitura dos pontos de controle");
        assert_eq!(lido.opcoes, opcoes);
        assert_eq!(lido.ponto_atual.as_deref(), atual);
        let rotulos = lido.historico.as_ref().map(|linhas| {
            linhas
                .iter()
                .map(|l| l.ponto_de_controle.as_str())
                .collect::<Vec<_>>()
        });
        assert_eq!(rotulos.as_deref(), historico);
    }
}

#[test]
#[ignore = "ZIP original verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_pontos_de_controle_nao_oferecidos_em_seis_instalacoes() {
    for (card, passos) in [
        (
            "unb/processo-ponto-de-controle-ausente-unb--9edd2a5bbe3b.md",
            [8, 9, 10],
        ),
        (
            "pen1/processo-ponto-de-controle-ausente-pen1--220939b4aaa2.md",
            [8, 9, 10],
        ),
        (
            "pen2/processo-ponto-de-controle-ausente-pen2--9b33ef7994ac.md",
            [10, 11, 12],
        ),
        (
            "pen3/processo-ponto-de-controle-ausente-pen3--3198dc4f8c79.md",
            [10, 11, 12],
        ),
        (
            "pen4/processo-ponto-de-controle-ausente-pen4--05fc88978590.md",
            [10, 11, 12],
        ),
        (
            "go/processo-ponto-de-controle-ausente-go--7bf174f41f2e.md",
            [10, 11, 12],
        ),
    ] {
        let json = carregar(card);
        let instalacao = gravacao::instalacao(&json).expect("instalação gravada");
        let respostas = gravacao::respostas(&json);
        for passo in passos {
            let arvore = &respostas[passo - 1];
            assert_eq!(arvore.operacao, "procedimento_visualizar");
            let id = gravacao::id_procedimento(arvore.interacao).expect("identidade da árvore");
            assert!(
                matches!(
                    link_dos_pontos_de_controle(&instalacao, html(arvore).as_str(), &id),
                    Err(Erro::PontosDeControleNaoOferecidos)
                ),
                "{card}, GET {passo}"
            );
        }
    }
}
