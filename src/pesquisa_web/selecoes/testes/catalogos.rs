use super::{Resposta, cassette, gravacao, html, tem_par};
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::pesquisa_web::fluxo::{
    CatalogoDaPesquisa, SessaoDaBusca, buscar_sugestoes, tests::cookie,
};
use crate::transporte::{FalhaTransporte, RespostaWeb, sessao::CookieDaSessao, testes_http};
use crate::visao_do_controle::EnvioDoControle;
use std::collections::VecDeque;
use std::io::Cursor;

#[path = "catalogos_reuso.rs"]
mod reuso;

const TERMO: &str = "Consulta de ensaio";

struct Roteiro<'a> {
    respostas: VecDeque<&'a Resposta<'a>>,
    multiplo: bool,
}

impl Roteiro<'_> {
    fn responder(&mut self, metodo: &str, url: &str) -> RespostaWeb<Cursor<Vec<u8>>> {
        let passo = self
            .respostas
            .pop_front()
            .expect("requisição além do replay");
        assert!(passo.metodo == metodo && passo.status == 200);
        let campo = if metodo == "GET" { "acao" } else { "acao_ajax" };
        let consulta = url.split_once('?').unwrap().1;
        assert!(tem_par(consulta.as_bytes(), campo, passo.operacao));
        let mime = gravacao::mime(passo.interacao);
        let corpo = gravacao::corpo(passo.interacao);
        let tamanho = corpo.len();
        testes_http::resposta(200, &mime, corpo, Some(tamanho))
    }
}

impl EnvioDoControle for Roteiro<'_> {
    type Corpo = Cursor<Vec<u8>>;

    fn get(&mut self, url: &str, _: &str) -> Result<RespostaWeb<Self::Corpo>, FalhaTransporte> {
        Ok(self.responder("GET", url))
    }

    fn post(
        &mut self,
        submissao: SubmissaoDerivada,
        _: &str,
    ) -> Result<RespostaDoPost<Self::Corpo>, FalhaTransporte> {
        let corpo = submissao.corpo();
        assert!(tem_par(corpo, "palavras_pesquisa", TERMO));
        assert_eq!(
            form_urlencoded::parse(corpo).count(),
            1 + usize::from(self.multiplo)
        );
        if self.multiplo {
            assert!(tem_par(corpo, "retorno_multiplo", "1"));
        }
        Ok(RespostaDoPost {
            resposta: self.responder("POST", submissao.url()),
            localizacao: None,
        })
    }
}

#[test]
#[ignore = "exige o ZIP público do PEN3 no cache do acervo"]
fn replay_pen3_catalogos_autonomos() {
    let dados = cassette(
        "pen3",
        "cassettes/pen3/cadastro-busca-pen3--ed36615e4ba4.md",
    );
    let passos = gravacao::respostas(&dados);
    let [
        controle,
        form_assunto,
        assunto,
        form_contato,
        contato,
        form_vazio,
        vazio,
    ] = passos.as_slice()
    else {
        panic!("sequência do cadastro de pesquisa");
    };
    let (_pasta, arquivo) = cookie();
    let cookie = CookieDaSessao::ler(&arquivo);
    let url = format!(
        "{}?acao=procedimento_controlar&infra_hash={}",
        gravacao::url_sem_consulta(&dados, controle.interacao),
        "a".repeat(64)
    );
    let instalacao = gravacao::instalacao(&dados).unwrap();
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: &instalacao.url_base(),
        cookie: &cookie,
        controle_do_relogin: None,
    };
    for (catalogo, form, resposta, quantidade, multiplo) in [
        (CatalogoDaPesquisa::Assunto, form_assunto, assunto, 8, false),
        (CatalogoDaPesquisa::Contato, form_contato, contato, 7, true),
        (CatalogoDaPesquisa::Contato, form_vazio, vazio, 0, true),
    ] {
        let mut roteiro = Roteiro {
            respostas: [controle, form, resposta].into(),
            multiplo,
        };
        let obtido = buscar_sugestoes(
            &sessao,
            None,
            catalogo,
            TERMO,
            &crate::colheita_do_controle::Colheita::nenhuma(),
            &mut roteiro,
        )
        .unwrap();
        assert!(roteiro.respostas.is_empty());
        assert_eq!(obtido.requisicoes, 3);
        assert_eq!(obtido.sugestoes.len(), quantidade);
        assert!(obtido.sugestoes == crate::pesquisa_web::contato::itens(&html(resposta)).unwrap());
    }
}

#[test]
#[ignore = "exige os ZIPs verificados dos catálogos no cache do acervo"]
fn replay_catalogos_publicam_ofertas_ajax_com_escopo_da_sessao() {
    use super::{ASSUNTO, CONTATO, ler_url};
    use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
    use crate::consulta_do_controlador::id_decimal;
    use std::path::PathBuf;

    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (origem, nome) in [
        ("go", "cadastro-busca-go--1685d7572554.md"),
        ("pen1", "cadastro-busca-pen1--96121bea9c2a.md"),
        ("pen2", "cadastro-busca-pen2--246c6fcc8230.md"),
        ("pen3", "cadastro-busca-pen3--ed36615e4ba4.md"),
        ("pen4", "cadastro-busca-pen4--058973888301.md"),
        ("ufrj", "cadastro-busca-ufrj--57951c447aa2.md"),
        ("unb", "cadastro-busca-unb--f93ca43f2978.md"),
    ] {
        let card = raiz.join(origem).join(nome);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let dados = conferir_cassette_ate(&card, &zip, 120_000_000)
            .unwrap()
            .json;
        let passos = gravacao::respostas(&dados);
        let [
            controle,
            form_assunto,
            assunto,
            form_contato,
            contato,
            form_vazio,
            vazio,
        ] = passos.as_slice()
        else {
            panic!("{origem}: sequência do cadastro de pesquisa");
        };
        let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
        for (campo, form, ajax) in [
            (ASSUNTO, form_assunto, assunto),
            (CONTATO, form_contato, contato),
            (CONTATO, form_vazio, vazio),
        ] {
            assert_eq!(
                (form.metodo, form.operacao, form.status),
                ("GET", "protocolo_pesquisar", 200)
            );
            assert_eq!(
                (ajax.metodo, ajax.operacao, ajax.status),
                ("POST", campo.acao.como_na_url(), 200)
            );
            let declarada = ler_url(&html(form), campo).unwrap();
            let servida = ajax.interacao["response"]["url"].as_str().unwrap();
            assert!(
                servida.ends_with(&format!("/{declarada}")),
                "{origem}: URL do autocomplete difere da oferta do formulário"
            );
            for chave in ["infra_sistema", "infra_unidade_atual"] {
                let esperado = id_decimal(url_controle, chave).expect("escopo do Controle");
                assert!(
                    id_decimal(servida, chave) == Ok(esperado),
                    "{origem}: escopo do autocomplete diverge do Controle"
                );
            }
            let hashes = gravacao::parametro(ajax.interacao, "infra_hash");
            assert!(
                matches!(hashes.as_slice(), [hash] if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())),
                "{origem}: a resposta do autocomplete deve ter assinatura"
            );
        }
        assert!(
            contato.interacao["response"]["url"] == vazio.interacao["response"]["url"],
            "{origem}: as duas consultas de contato mudaram de endereço"
        );
    }
}
