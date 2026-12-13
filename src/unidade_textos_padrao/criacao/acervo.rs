use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::RespostaDoPost;
use crate::transporte::testes_http::resposta;
use std::collections::VecDeque;
use std::io::Cursor;
use std::path::Path;

struct Roteiro<'a> {
    passos: VecDeque<&'a gravacao::Resposta<'a>>,
    posts: usize,
    alvo: Option<&'a str>,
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
        let (acao, botao) = if self.alvo.is_some() {
            (ALTERAR, "sbmAlterarTextoPadraoInterno")
        } else {
            (CADASTRAR, "sbmCadastrarTextoPadraoInterno")
        };
        assert_eq!(
            (passo.metodo, passo.operacao, passo.status),
            ("POST", acao.como_na_url(), 302)
        );
        assert!(passo.interacao["request"].get("body_base64").is_none());
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(submissao.url()),
            "POST fora da ação gravada"
        );
        let corpo = String::from_utf8(submissao.corpo().to_vec()).unwrap();
        let campos: Vec<_> = corpo.split('&').filter_map(|p| p.split_once('=')).collect();
        assert_eq!(
            campos.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
            [
                "hdnInfraTipoPagina",
                botao,
                "txtNome",
                "txtDescricao",
                "txaConteudo",
                "hdnIdTextoPadraoInterno"
            ]
        );
        assert!(
            campos
                .iter()
                .any(|(nome, valor)| *nome == "txtNome" && !valor.is_empty()),
            "nome não derivado"
        );
        assert!(
            campos
                .last()
                .is_some_and(|(_, id)| *id == self.alvo.unwrap_or_default())
        );
        self.posts += 1;
        Ok(RespostaDoPost {
            resposta: resposta(302, "", Vec::new(), Some(0)),
            localizacao: gravacao::localizacao(passo.interacao).map(str::to_owned),
        })
    }
}

#[test]
#[ignore = "requer o ZIP original PEN3 conferido em IES_ACERVO_CACHE"]
fn replay_texto_padrao_criar_pen3_formulario_e_releitura() {
    replay_pen3(false);
}

#[test]
#[ignore = "requer o ZIP original PEN3 conferido em IES_ACERVO_CACHE"]
fn replay_texto_padrao_alterar_pen3_formulario_e_releitura() {
    replay_pen3(true);
}

fn replay_pen3(alterar: bool) {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen3/texto-padrao-ciclo-pen3--b80d6dae654e.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let inicio = if alterar { 10 } else { 3 };
    let controle = &passos[0];
    let [antes, formulario, post, depois, detalhe] = &passos[inicio..inicio + 5] else {
        panic!("ciclo de cadastro incompleto");
    };
    let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
    let ids = gravacao::parametro(detalhe.interacao, ID_TEXTO);
    let [id] = ids.as_slice() else {
        panic!("releitura sem identidade");
    };
    let unidade_id = gravacao::parametro(controle.interacao, CHAVE_UNIDADE);
    let [unidade_id] = unidade_id.as_slice() else {
        panic!("Controle sem unidade");
    };
    let ler_html = |passo: &gravacao::Resposta<'_>| {
        HtmlServido::do_corpo(
            &gravacao::corpo(passo.interacao),
            &gravacao::mime(passo.interacao),
        )
        .unwrap()
    };
    let unidade = crate::controle_reconhecido::unidade_do_controle(&ler_html(controle)).unwrap();
    let html = ler_html(depois);
    let lista = ler_lista(&instalacao, &html, unidade_id, unidade).unwrap();
    let catalogo = Catalogo {
        instalacao: instalacao.clone(),
        unidade_id: (*unidade_id).into(),
        lista,
        url: depois.interacao["response"]["url"].as_str().unwrap().into(),
        html,
        mime: gravacao::mime(depois.interacao),
        paginas: Vec::new(),
        pagina_do_item: Vec::new(),
    };
    let item = catalogo.lista.itens.iter().find(|i| i.id == *id).unwrap();
    let corpo = super::detalhe::conteudo(&ler_html(detalhe), &catalogo, item).unwrap();
    assert!(!corpo.is_empty());
    if alterar {
        let anterior = ler_html(&passos[7]);
        let html = ler_html(antes);
        let lista = ler_lista(
            &instalacao,
            &html,
            unidade_id,
            catalogo.lista.unidade.clone(),
        )
        .unwrap();
        let anterior_catalogo = Catalogo {
            instalacao: instalacao.clone(),
            unidade_id: (*unidade_id).into(),
            lista,
            url: antes.interacao["response"]["url"].as_str().unwrap().into(),
            html,
            mime: gravacao::mime(antes.interacao),
            paginas: Vec::new(),
            pagina_do_item: Vec::new(),
        };
        let item_anterior = anterior_catalogo
            .lista
            .itens
            .iter()
            .find(|i| i.id == *id)
            .unwrap();
        assert!(item_anterior.nome == item.nome && item_anterior.descricao != item.descricao);
        let corpo_anterior =
            super::detalhe::conteudo(&anterior, &anterior_catalogo, item_anterior).unwrap();
        assert!(corpo_anterior != corpo);
        let localizacao = gravacao::localizacao(post.interacao).unwrap();
        assert!(id_redirecionado(&anterior_catalogo, localizacao, Some("0")).is_err());
    }
    let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
    for confirmar in [false, true] {
        let pedido = Pedido {
            alvo: alterar.then_some(*id),
            nome: &item.nome,
            descricao: &item.descricao,
            conteudo_html: &corpo,
            confirmar,
        };
        let mut roteiro = Roteiro {
            passos: [controle, antes, formulario]
                .into_iter()
                .chain(
                    confirmar
                        .then_some([post, depois, detalhe])
                        .into_iter()
                        .flatten(),
                )
                .collect(),
            posts: 0,
            alvo: pedido.alvo,
        };
        let resultado = cadastrar_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &pedido,
            &Colheita::nenhuma(),
            &mut roteiro,
        )
        .unwrap();
        assert!(roteiro.passos.is_empty());
        assert_eq!(roteiro.posts, if confirmar { 1 } else { 0 });
        assert!(resultado.id.as_deref() == confirmar.then_some(*id));
    }
}
