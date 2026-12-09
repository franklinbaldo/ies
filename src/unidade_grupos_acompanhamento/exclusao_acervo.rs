//! O ciclo original comprova exclusão individual com o catálogo restante preservado.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::RespostaDoPost;
use crate::tela_html::HtmlServido;
use crate::transporte::{FalhaTransporte, RespostaWeb};
use std::io::Cursor;
use std::path::{Path, PathBuf};

struct Roteiro<'a> {
    passos: &'a [gravacao::Resposta<'a>],
    cursor: std::array::IntoIter<usize, 6>,
    id: &'a str,
}

fn url<'a>(passo: &gravacao::Resposta<'a>) -> &'a str {
    passo.interacao["response"]["url"].as_str().unwrap()
}

impl Roteiro<'_> {
    fn conferir(&mut self, metodo: &str, alvo: &str) -> &gravacao::Resposta<'_> {
        let i = self.cursor.next().expect("requisição fora do roteiro");
        let mut passo = &self.passos[i];
        if metodo == "GET"
            && passo.metodo == "GET"
            && passo.operacao == "acompanhamento_listar"
            && let Some(proximo_indice) = self.cursor.as_slice().first().copied()
        {
            let proximo = &self.passos[proximo_indice];
            if proximo.metodo == "GET"
                && proximo.operacao == "grupo_acompanhamento_listar"
                && url(proximo) == alvo
            {
                // Só admite o degrau pulado quando a URL direta enviada é
                // literalmente a que o cassette registrou em seguida.
                self.cursor.next();
                passo = proximo;
            }
        }
        assert_eq!(passo.metodo, metodo);
        assert!(url(passo) == alvo, "URL divergente no passo {i}");
        passo
    }
}

fn resposta(passo: &gravacao::Resposta<'_>) -> RespostaWeb<Cursor<Vec<u8>>> {
    RespostaWeb {
        status_code: i32::try_from(passo.status).unwrap(),
        mime: gravacao::mime(passo.interacao),
        content_length: None,
        localizacao: None,
        corpo: Cursor::new(gravacao::corpo(passo.interacao)),
    }
}

impl EnvioDoControle for Roteiro<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(
        &mut self,
        alvo: &str,
        _cookie: &str,
    ) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        let passo = self.conferir("GET", alvo);
        assert_eq!(passo.status, 200);
        Ok(resposta(passo))
    }

    fn post(
        &mut self,
        envio: SubmissaoDerivada,
        _cookie: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let escolhido = self.id;
        let passo = self.conferir("POST", envio.url());
        assert_eq!(
            (passo.operacao, passo.status),
            ("grupo_acompanhamento_excluir", 302)
        );
        let corpo = std::str::from_utf8(envio.corpo()).unwrap();
        assert!(
            corpo
                .split('&')
                .any(|par| par.strip_prefix("hdnInfraItemId=") == Some(escolhido))
        );
        assert!(
            corpo
                .split('&')
                .any(|par| par == "hdnInfraItensSelecionados=")
        );
        Ok(RespostaDoPost {
            resposta: resposta(passo),
            localizacao: gravacao::localizacao(passo.interacao).map(str::to_owned),
        })
    }
}

#[test]
#[ignore = "exige os ZIPs públicos conferidos em IES_ACERVO_CACHE"]
fn replay_original_grupo_acompanhamento_excluir() {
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
        let grupos = |i: usize| {
            let original = passos[i].interacao;
            let html = HtmlServido::do_corpo(&gravacao::corpo(original), &gravacao::mime(original))
                .unwrap();
            super::super::ler_pagina(&html).unwrap().1
        };
        let antes = grupos(24);
        let depois = grupos(28);
        let mut removidos = antes
            .iter()
            .filter(|g| depois.iter().all(|relido| relido.id != g.id));
        let removido = removidos.next().expect("um grupo removido");
        assert!(removidos.next().is_none() && antes.len() == depois.len() + 1);
        let alvo = if sigla == "pen1" {
            removido.id.clone()
        } else {
            removido.nome.to_uppercase()
        };
        let mut roteiro = Roteiro {
            passos: &passos,
            cursor: [0, 23, 24, 25, 27, 28].into_iter(),
            id: &removido.id,
        };
        let resultado = excluir_via(
            url(&passos[0]),
            &instalacao.url_base(),
            &CookieDaSessao::sintetico("PHPSESSID=ficticio"),
            None,
            (&alvo, true),
            &crate::colheita_do_controle::Colheita::nenhuma(),
            &mut roteiro,
        )
        .unwrap_or_else(|erro| panic!("{sigla}: {erro:#}"));
        assert!(resultado.excluido && roteiro.cursor.next().is_none());
        assert_eq!(resultado.id, removido.id);
    }
}

#[test]
fn catalogo_sem_tabela_exige_contador_zero_e_area_vazia() {
    let base = "<form id='frmGrupoAcompanhamentoLista'><div id='divInfraAreaTabela'></div>";
    let zero = "<input id='hdnInfraNroItens' name='hdnInfraNroItens' type='hidden' value='0'>";
    let legivel = HtmlServido::de_teste(&format!("{base}{zero}</form>"));
    let (legenda, grupos) = super::super::ler_pagina(&legivel).unwrap();
    assert_eq!(legenda.total, 0);
    assert!(grupos.is_empty());

    let incompleto = HtmlServido::de_teste(&format!("{base}</form>"));
    assert!(super::super::ler_pagina(&incompleto).is_err());
    let contraditorio =
        HtmlServido::de_teste(&format!("{base}{}</form>", zero.replace("'0'", "'1'")));
    assert!(super::super::ler_pagina(&contraditorio).is_err());
}
