use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::RespostaDoPost;
use crate::transporte::testes_http::resposta;
use std::{
    collections::VecDeque,
    io::Cursor,
    path::{Path, PathBuf},
};

struct Roteiro<'a> {
    passos: VecDeque<&'a gravacao::Resposta<'a>>,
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
            ("POST", ACAO.como_na_url(), 302)
        );
        assert!(passo.interacao["request"].get("body_base64").is_none());
        assert!(
            passo.interacao["response"]["url"].as_str() == Some(submissao.url()),
            "POST fora da ação gravada"
        );
        let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
        let campos: Vec<_> = corpo.split('&').filter_map(|p| p.split_once('=')).collect();
        assert_eq!(
            campos.iter().map(|(nome, _)| *nome).collect::<Vec<_>>(),
            [
                "hdnInfraTipoPagina",
                "sbmCadastrarGrupoEmail",
                "txtNome",
                "txaDescricao",
                "txtEmail",
                "txtDescricaoEmail",
                "hdnIdGrupoEmail",
                "hdnIdEmail",
                MEMBROS
            ]
        );
        let (_, membros) = campos.last().unwrap();
        let registros: Vec<_> = membros.split("%A5").collect();
        assert_eq!(registros.len(), 2);
        let ids: Vec<_> =
            registros
                .iter()
                .map(|registro| {
                    let colunas: Vec<_> = registro.split("%B1").collect();
                    assert_eq!(colunas.len(), 3);
                    assert!(colunas[0].strip_prefix("NOVO")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())));
                    assert!(colunas[1].contains("%40") && !colunas[2].is_empty());
                    colunas[0]
                })
                .collect();
        assert!(ids[0] != ids[1]);
        self.posts += 1;
        Ok(RespostaDoPost {
            resposta: resposta(302, "", vec![], Some(0)),
            localizacao: gravacao::localizacao(passo.interacao).map(str::to_owned),
        })
    }
}

#[test]
#[ignore = "exige ZIP público PEN3 conferido em IES_ACERVO_CACHE"]
fn replay_original_grupo_email_criar_formulario_e_releitura() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/pen3/grupo-email-ciclo-pen3--d8c7dfa800fc.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let passos = gravacao::respostas(&captura.json);
    let [controle, _, _, antes, formulario, post, depois, detalhe, ..] = passos.as_slice() else {
        panic!("ciclo de cadastro incompleto");
    };
    let ids = gravacao::parametro(detalhe.interacao, consulta::CHAVE);
    let [id] = ids.as_slice() else {
        panic!("detalhe sem identidade");
    };
    let id = *id;
    let html = |passo: &gravacao::Resposta<'_>| {
        HtmlServido::do_corpo(
            &gravacao::corpo(passo.interacao),
            &gravacao::mime(passo.interacao),
        )
        .unwrap()
    };
    let unidade = crate::controle_reconhecido::unidade_do_controle(&html(controle)).unwrap();
    let lista = lista_na_unidade(&html(depois), unidade).unwrap();
    let item = lista.itens.iter().find(|g| g.id == id).unwrap();
    let observado = consulta::ler_detalhes(&html(detalhe), &lista.unidade, item).unwrap();
    assert_eq!(observado.emails.len(), 2);
    let membros: Vec<_> = observado
        .emails
        .iter()
        .map(|m| Membro {
            email: m.email.clone(),
            descricao: m.descricao.clone(),
        })
        .collect();
    let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
    let cookie = CookieDaSessao::sintetico("PHPSESSID=ficticio");
    for confirmar in [false, true] {
        let pedido = Pedido {
            nome: &item.nome,
            descricao: &item.descricao,
            membros: &membros,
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
        };
        let r = cadastrar_via(
            url_controle,
            &instalacao.url_base(),
            &cookie,
            None,
            &pedido,
            &mut roteiro,
        )
        .unwrap();
        assert!(roteiro.passos.is_empty());
        assert_eq!(roteiro.posts, usize::from(confirmar));
        assert!(r.id.as_deref() == confirmar.then_some(id));
        assert_eq!(r.quantidade_membros, 2);
    }
}
