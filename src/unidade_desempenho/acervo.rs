//! O replay compara a trilha GET/GET/POST e os resultados devolvidos.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::io::Cursor;
use std::path::{Path, PathBuf};

struct Roteiro<'a> {
    passos: std::vec::IntoIter<&'a gravacao::Resposta<'a>>,
    concluidos: bool,
}

impl Roteiro<'_> {
    fn responder(&mut self, verbo: &str, url: &str) -> RespostaWeb<Cursor<Vec<u8>>> {
        let passo = self.passos.next().expect("requisição a mais");
        assert_eq!((passo.metodo, passo.status), (verbo, 200));
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(url),
            "URL de replay divergente: {}",
            passo.operacao
        );
        RespostaWeb {
            status_code: 200,
            mime: gravacao::mime(passo.interacao),
            content_length: None,
            localizacao: None,
            corpo: Cursor::new(gravacao::corpo(passo.interacao)),
        }
    }
}

impl EnvioDoControle for Roteiro<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(
        &mut self,
        url: &str,
        _cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        Ok(self.responder("GET", url))
    }

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        _cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        let campos: std::collections::BTreeSet<_> = corpo.split('&').collect();
        for campo in [
            "txtPeriodoDe=01%2F09%2F2026",
            "txtPeriodoA=30%2F09%2F2026",
            "selOrgao=",
            "txtTipoProcedimento=",
            "sbmPesquisar=Pesquisar",
        ] {
            assert!(campos.contains(campo), "critério do POST ausente: {campo}");
        }
        assert_eq!(campos.contains("chkSinConcluidos=on"), self.concluidos);
        Ok(RespostaDoPost {
            resposta: self.responder("POST", submissao.url()),
            localizacao: None,
        })
    }
}

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_unidade_desempenho() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, hash, totais) in [
        ("pen1", "7a9780d179b2", [19, 10]),
        ("go", "986ad962c93a", [41, 6]),
        ("unb", "6234b0537ee1", [15, 14]),
    ] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/unidade-desempenho-processos-{sigla}--{hash}.md"
        ));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, sigla);
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let passos = gravacao::respostas(&original.json);
        assert_eq!(passos.len(), 5);
        let url = passos[0].interacao["response"]["url"].as_str().unwrap();
        for (concluidos, passo, total) in [(false, 1, totais[0]), (true, 3, totais[1])] {
            let (_pasta, indice) = crate::colheita_do_controle::tests::indice();
            let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
            let colheita = Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), url);
            let mut roteiro = Roteiro {
                passos: vec![&passos[0], &passos[passo], &passos[passo + 1]].into_iter(),
                concluidos,
            };
            let periodo = Periodo {
                de: data_da_cli("2026-09-01").unwrap(),
                ate: data_da_cli("30/09/2026").unwrap(),
                concluidos,
            };
            let consulta = ConsultaDesempenho {
                periodo,
                orgao: None,
                tipos: &[],
                detalhar: false,
                pagina: None,
                todas: false,
            };
            let resultado = ler_via(
                url,
                &instalacao.url_base(),
                &cookie,
                None,
                &consulta,
                &colheita,
                &mut roteiro,
            )
            .unwrap_or_else(|erro| panic!("{sigla}, concluidos={concluidos}: {erro:#}"));
            assert!(roteiro.passos.next().is_none());
            assert_eq!(resultado.total, total, "{sigla}, concluidos={concluidos}");
            assert!(resultado.itens.iter().all(|item| item.quantidade > 0));
            roteiro.passos = vec![&passos[passo], &passos[passo + 1]].into_iter();
            let quente = ler_via(
                url,
                &instalacao.url_base(),
                &cookie,
                None,
                &consulta,
                &colheita,
                &mut roteiro,
            )
            .unwrap_or_else(|_| {
                panic!("{sigla}, concluidos={concluidos}: consulta indexada recusada")
            });
            assert!(roteiro.passos.next().is_none());
            assert!(
                serde_json::to_value(&resultado).unwrap() == serde_json::to_value(&quente).unwrap(),
                "{sigla}, concluidos={concluidos}: os relatórios divergem"
            );
        }
    }
}
