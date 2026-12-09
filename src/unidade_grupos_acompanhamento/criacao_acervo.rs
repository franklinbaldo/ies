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
        let mut passo = &self.passos[indice];
        if verbo == "GET"
            && passo.metodo == "GET"
            && passo.operacao == "acompanhamento_listar"
            && let Some(proximo_indice) = self.cursor.as_slice().first().copied()
        {
            let proximo = &self.passos[proximo_indice];
            if proximo.metodo == "GET"
                && proximo.operacao == "grupo_acompanhamento_listar"
                && resposta_url(proximo) == url
            {
                // Só admite o degrau pulado quando a URL direta enviada é
                // literalmente a que o cassette registrou em seguida.
                self.cursor.next();
                passo = proximo;
            }
        }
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
        assert_eq!(passo.status, 302);
        let location = gravacao::localizacao(passo.interacao).unwrap();
        let (botao, id) = match passo.operacao {
            "grupo_acompanhamento_cadastrar" => ("sbmCadastrarGrupoAcompanhamento=Salvar", ""),
            "grupo_acompanhamento_alterar" => (
                "sbmAlterarGrupoAcompanhamento=Salvar",
                location.split_once("#ID-").unwrap().1,
            ),
            _ => panic!("operação de edição não prevista"),
        };
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        let campos: Vec<_> = corpo.split('&').collect();
        assert!(
            matches!(campos.as_slice(), ["hdnInfraTipoPagina=1", salvo, nome, identidade]
            if *salvo == botao && nome.starts_with("txtNome=") && *nome != "txtNome="
            && identidade.strip_prefix("hdnIdGrupoAcompanhamento=") == Some(id))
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
    replay(false);
}

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_grupo_acompanhamento_alterar() {
    replay(true);
}

fn replay(alterar: bool) {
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
        let inicial = if alterar { 16 } else { 6 };
        let antes = grupos(inicial);
        let depois = grupos(inicial + 4);
        let mut mudaram = depois.iter().filter(|grupo| {
            antes
                .iter()
                .find(|anterior| anterior.id == grupo.id)
                .is_none_or(|anterior| anterior.nome != grupo.nome)
        });
        let atual = mudaram.next().expect("um grupo criado ou alterado");
        assert!(mudaram.next().is_none());
        assert_eq!(depois.len(), antes.len() + usize::from(!alterar));
        let anterior = antes.iter().find(|g| g.id == atual.id);
        assert_eq!(anterior.is_some(), alterar);
        let alvo = anterior.map(|g| {
            if sigla == "pen1" {
                g.id.clone()
            } else {
                g.nome.to_uppercase()
            }
        });
        let url = resposta_url(&passos[0]);
        let mut roteiro = Roteiro {
            sigla,
            passos: &passos,
            cursor: std::iter::once(0)
                .chain(inicial - 1..=inicial + 4)
                .collect::<Vec<_>>()
                .into_iter(),
        };
        let saida = editar_via(
            url,
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            Pedido {
                grupo: alvo.as_deref(),
                nome: &atual.nome,
                confirmar: true,
            },
            &crate::colheita_do_controle::Colheita::nenhuma(),
            &mut roteiro,
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(roteiro.cursor.next().is_none());
        assert!(saida.confirmado);
        assert_eq!(saida.id.as_deref(), Some(atual.id.as_str()));
        assert!(saida.nome_anterior.as_deref() == anterior.map(|grupo| grupo.nome.as_str()));
    }
}
