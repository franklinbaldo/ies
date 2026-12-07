//! A criação original comprova oferta, 302 e o novo grupo relido.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::RespostaDoPost;
use crate::tela_html::HtmlServido;
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::io::Cursor;
use std::path::{Path, PathBuf};

struct Roteiro<'a> {
    sigla: &'a str,
    passos: &'a [gravacao::Resposta<'a>],
    cursor: std::vec::IntoIter<usize>,
}

fn resposta_url<'a>(passo: &gravacao::Resposta<'a>) -> &'a str {
    passo.interacao["response"]["url"].as_str().unwrap()
}

fn resposta_original(passo: &gravacao::Resposta<'_>) -> RespostaWeb<Cursor<Vec<u8>>> {
    RespostaWeb {
        status_code: i32::try_from(passo.status).unwrap(),
        mime: gravacao::mime(passo.interacao),
        content_length: None,
        localizacao: None,
        corpo: Cursor::new(gravacao::corpo(passo.interacao)),
    }
}

impl Roteiro<'_> {
    fn conferir(&mut self, verbo: &str, url: &str) -> &gravacao::Resposta<'_> {
        let indice = self
            .cursor
            .next()
            .expect("requisição fora do roteiro de criação");
        let passo = &self.passos[indice];
        assert_eq!(passo.metodo, verbo);
        assert!(
            resposta_url(passo) == url,
            "{}: URL divergente no passo {indice}",
            self.sigla
        );
        passo
    }
}

impl EnvioDoControle for Roteiro<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(
        &mut self,
        url: &str,
        _cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        let passo = self.conferir("GET", url);
        assert_eq!(passo.status, 200);
        Ok(resposta_original(passo))
    }

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        _cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let passo = self.conferir("POST", submissao.url());
        assert_eq!(
            (passo.operacao, passo.status),
            ("grupo_acompanhamento_cadastrar", 302)
        );
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        let campos: Vec<_> = corpo.split('&').collect();
        assert!(
            matches!(campos.as_slice(), ["hdnInfraTipoPagina=1", "sbmCadastrarGrupoAcompanhamento=Salvar", nome, "hdnIdGrupoAcompanhamento="] if nome.starts_with("txtNome=") && *nome != "txtNome=")
        );
        Ok(RespostaDoPost {
            resposta: resposta_original(passo),
            localizacao: gravacao::localizacao(passo.interacao).map(str::to_owned),
        })
    }
}

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_grupo_acompanhamento_criar() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    for (sigla, revisao) in [
        ("pen1", "f00ee38653c1"),
        ("go", "085eff32edc1"),
        ("ufrj", "74c25fd954d7"),
        ("unb", "059dd5f2d67b"),
    ] {
        let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "cassettes/{sigla}/grupo-acompanhamento-ciclo-{sigla}--{revisao}.md"
        ));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        assert_eq!(original.instalacao, sigla);
        let instalacao = gravacao::instalacao(&original.json).unwrap();
        let passos = gravacao::respostas(&original.json);
        let grupos = |passo: usize| {
            let original = &passos[passo].interacao;
            let html = HtmlServido::do_corpo(&gravacao::corpo(original), &gravacao::mime(original))
                .unwrap();
            super::super::ler_pagina(&html).unwrap().1
        };
        let antes = grupos(6);
        let depois = grupos(10);
        let mut novos = depois
            .iter()
            .filter(|grupo| antes.iter().all(|anterior| anterior.id != grupo.id));
        let novo = novos.next().expect("um novo grupo");
        assert!(novos.next().is_none() && depois.len() == antes.len() + 1);
        let url = resposta_url(&passos[0]);
        let mut roteiro = Roteiro {
            sigla,
            passos: &passos,
            cursor: vec![0, 5, 6, 7, 8, 9, 10].into_iter(),
        };
        let saida = cadastrar_via(
            url,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            &novo.nome,
            true,
            &mut roteiro,
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(roteiro.cursor.next().is_none());
        assert!(saida.confirmado);
        assert_eq!(saida.id.as_deref(), Some(novo.id.as_str()));
    }
}
