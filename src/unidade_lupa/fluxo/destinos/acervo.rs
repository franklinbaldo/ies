//! Compara a navegação e a resposta filtrada com o ciclo original da UnB.
use super::{BuscaDeDestinos, Colheita, ParaDestino, TransporteLupa, ler_destinos};
use crate::cassette::{ZipDoAcervo, acervo::gravacao, conferir_cassette_ate, html_da_resposta};
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::collections::VecDeque;
use std::io::Cursor;
use std::path::{Path, PathBuf};

struct Replay<'a> {
    passos: VecDeque<&'a gravacao::Resposta<'a>>,
    sigla: &'a str,
}

impl Replay<'_> {
    fn proxima(&mut self, metodo: &str, url: &str) -> RespostaDoPost<Cursor<Vec<u8>>> {
        let passo = self
            .passos
            .pop_front()
            .expect("requisição além da gravação");
        let acao = crate::consulta_do_controlador::ConsultaDoControlador::ler(
            url.split_once('?').expect("URL do controlador").1,
        )
        .expect("consulta do controlador");
        assert!(
            acao.acao() == Ok(passo.operacao),
            "ação divergiu no passo {}",
            passo.passo
        );
        assert_eq!(metodo, passo.metodo);
        assert_eq!(passo.status, 200);
        RespostaDoPost {
            resposta: RespostaWeb {
                status_code: 200,
                mime: "text/html; charset=utf-8".into(),
                content_length: None,
                localizacao: None,
                corpo: Cursor::new(
                    html_da_resposta(passo.interacao)
                        .expect("HTML do acervo")
                        .into_bytes(),
                ),
            },
            localizacao: None,
        }
    }
}

impl TransporteLupa for Replay<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(&mut self, url: &str, _: &str) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        Ok(self.proxima("GET", url))
    }

    fn post(
        &mut self,
        post: SubmissaoDerivada,
        _: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let corpo = std::str::from_utf8(post.corpo()).expect("destinos UnB em UTF-8");
        assert!(
            corpo
                .split('&')
                .any(|par| par == format!("txtSiglaUnidade={}", self.sigla))
        );
        Ok(self.proxima("POST", post.url()))
    }
}

#[test]
#[ignore = "exige lote original em IES_ACERVO_CACHE"]
fn replay_listar_destinos_filtrados_e_origem_bloco_na_unb() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("acervo verificado"));
    let zip = ZipDoAcervo::ler(&cache.join("lote-e01c45d573ff1591.zip")).expect("lote UnB");
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/unidade-listar-destinos-unb--fc00b97f5488.md");
    let gravacao = conferir_cassette_ate(&card, &zip, 120_000_000).expect("hashes do acervo");
    let respostas = gravacao::respostas(&gravacao.json);
    let instalacao = gravacao::instalacao(&gravacao.json).expect("instalação verificada");
    let origem = instalacao.url_base();
    let url = respostas[0].interacao["response"]["url"]
        .as_str()
        .expect("Controle gravado");
    let cookie = "PHPSESSID=SINTETICO";

    for (para, inicio, sigla, total, consultas) in [
        (ParaDestino::Envio, 1, "", 14, 1),
        (ParaDestino::Envio, 5, "Unidade", 3, 2),
        (ParaDestino::Envio, 9, "ZZZ-INEXISTENTE-TODOS", 0, 2),
        (ParaDestino::Bloco, 13, "", 14, 2),
    ] {
        let (_pasta, indice) = crate::colheita_do_controle::tests::indice();
        let colheita = Colheita::do_cookie(&indice, &instalacao, cookie, url);
        let passos = std::iter::once(0)
            .chain(inicio..inicio + 2 + consultas)
            .map(|passo| respostas.get(passo).expect("passo do roteiro"))
            .collect();
        let mut replay = Replay { passos, sigla };
        let busca = BuscaDeDestinos {
            para,
            orgao: "",
            sigla,
            descricao: "",
            pagina: 1,
            unidade_esperada: None,
        };
        let lida = ler_destinos(&mut replay, url, &origem, cookie, &busca, &colheita)
            .unwrap_or_else(|erro| panic!("sequência {inicio}: {erro}"));
        assert_eq!((lida.pagina, lida.paginas, lida.total), (1, 1, total));
        assert_eq!(lida.unidades.len(), total);
        assert_eq!(lida.orgaos, ["UnB"]);
        assert_eq!(lida.requisicoes, 3 + consultas);
        assert!(replay.passos.is_empty());
        let post_original =
            html_da_resposta(respostas[inicio + 3].interacao).expect("resposta do POST no acervo");
        let original = crate::unidade_lupa::ler_pagina(&crate::tela_html::HtmlServido::de_teste(
            &post_original,
        ))
        .expect("página publicada após o POST");
        assert_eq!(
            (original.pagina + 1, original.paginas, original.total),
            (lida.pagina, lida.paginas, lida.total)
        );
        assert!(
            original.unidades == lida.unidades,
            "a página divergiu da resposta original do POST"
        );
        replay.passos = respostas[inicio + 2..inicio + 2 + consultas]
            .iter()
            .collect();
        let quente = ler_destinos(&mut replay, url, &origem, cookie, &busca, &colheita)
            .unwrap_or_else(|erro| panic!("sequência indexada {inicio}: {erro}"));
        assert!(replay.passos.is_empty());
        assert_eq!(quente.requisicoes, consultas);
        assert_eq!((quente.pagina, quente.paginas, quente.total), (1, 1, total));
        assert_eq!(quente.orgaos, lida.orgaos);
        assert!(
            quente.unidades == lida.unidades,
            "resultados gravados divergentes"
        );
    }
}
