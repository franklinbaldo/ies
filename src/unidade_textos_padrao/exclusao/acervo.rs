use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::RespostaDoPost;
use crate::transporte::testes_http::resposta;
use std::collections::VecDeque;
use std::io::Cursor;
use std::path::{Path, PathBuf};

struct Roteiro<'a> {
    passos: VecDeque<&'a gravacao::Resposta<'a>>,
    id: &'a str,
    posts: usize,
}

impl EnvioDoControle for Roteiro<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(&mut self, url: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        let passo = self.passos.pop_front().expect("GET além do roteiro");
        assert_eq!((passo.metodo, passo.status), ("GET", 200));
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(url),
            "GET fora da sequência gravada"
        );
        let corpo = gravacao::corpo(passo.interacao);
        let tamanho = corpo.len();
        Ok(resposta(
            200,
            &gravacao::mime(passo.interacao),
            corpo,
            Some(tamanho),
        ))
    }

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        _: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let passo = self.passos.pop_front().expect("POST além do roteiro");
        assert_eq!(
            (passo.metodo, passo.operacao, passo.status),
            ("POST", EXCLUIR.como_na_url(), 302)
        );
        assert!(passo.interacao["request"].get("body_base64").is_none());
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(submissao.url()),
            "POST fora da ação gravada"
        );
        let campos: Vec<_> = form_urlencoded::parse(submissao.corpo()).collect();
        let valor_unico = |nome: &str, esperado: &str| {
            let valores: Vec<_> = campos
                .iter()
                .filter(|(n, _)| n == nome)
                .map(|(_, v)| v.as_ref())
                .collect();
            valores == [esperado]
        };
        assert!(valor_unico(ID, self.id) && valor_unico(SELECIONADOS, ""));
        assert!(
            campos
                .iter()
                .all(|(nome, _)| !nome.starts_with("chkInfraItem"))
        );
        self.posts += 1;
        Ok(RespostaDoPost {
            resposta: resposta(302, "", vec![], Some(0)),
            localizacao: gravacao::localizacao(passo.interacao).map(str::to_owned),
        })
    }
}

#[test]
#[ignore = "requer o ZIP original PEN3 conferido em IES_ACERVO_CACHE"]
fn replay_texto_padrao_excluir_pen3_oferta_e_lista_independente() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let (controle, antes, post, volta, depois) = (
        &passos[0],
        &passos[18],
        &passos[19],
        &passos[20],
        &passos[21],
    );
    assert_eq!(
        (volta.metodo, volta.operacao, volta.status),
        ("GET", ACAO.como_na_url(), 200)
    );
    let id = gravacao::parametro(passos[14].interacao, "id_texto_padrao_interno");
    let [id] = id.as_slice() else {
        panic!("detalhe anterior sem ID");
    };
    let url = controle.interacao["response"]["url"].as_str().unwrap();
    let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
    for confirmar in [false, true] {
        let mut roteiro = Roteiro {
            passos: [controle, antes]
                .into_iter()
                .chain(confirmar.then_some([post, depois]).into_iter().flatten())
                .collect(),
            id,
            posts: 0,
        };
        let resultado = excluir_via(
            url,
            &instalacao.url_base(),
            &cookie,
            None,
            (id, confirmar),
            &Colheita::nenhuma(),
            &mut roteiro,
        )
        .unwrap();
        assert!(resultado.id == *id && resultado.excluido == confirmar);
        assert!(roteiro.passos.is_empty());
        assert_eq!(roteiro.posts, usize::from(confirmar));
    }
}
