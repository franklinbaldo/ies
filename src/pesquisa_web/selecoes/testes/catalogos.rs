use super::{Resposta, cassette, gravacao, html, tem_par};
use crate::formulario_web::{RespostaDoPost, SubmissaoDerivada};
use crate::pesquisa_web::fluxo::{
    CatalogoDaPesquisa, SessaoDaBusca, buscar_sugestoes, tests::cookie,
};
use crate::transporte::{FalhaTransporte, RespostaWeb, sessao::CookieDaSessao, testes_http};
use crate::visao_do_controle::EnvioDoControle;
use std::collections::VecDeque;
use std::io::Cursor;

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
#[ignore = "exige o ZIP público do PEN3 no cache do acervo"]
fn replay_catalogos_reusam_as_duas_ofertas_do_mesmo_formulario() {
    use crate::colheita_do_controle::Colheita;
    use crate::indice_local::IndiceLocal;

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
    let instalacao = gravacao::instalacao(&dados).unwrap();
    let origem = instalacao.url_base();
    let url = controle.interacao["response"]["url"].as_str().unwrap();
    let sessao = SessaoDaBusca {
        url_do_controle: url,
        origem: &origem,
        cookie: &cookie,
        controle_do_relogin: None,
    };
    let indice = IndiceLocal::em(arquivo.parent().unwrap().join("indice/ies.sqlite3"));
    for guardar in [false, true] {
        let colheita = if guardar {
            Colheita::do_cookie(&indice, &instalacao, cookie.valor().unwrap(), url)
        } else {
            Colheita::nenhuma()
        };
        let mut unidade = None;
        let mut total = 0;
        for (catalogo, form, resposta, multiplo, indice_inicial) in [
            (
                CatalogoDaPesquisa::Assunto,
                form_assunto,
                assunto,
                false,
                true,
            ),
            (
                CatalogoDaPesquisa::Contato,
                form_contato,
                contato,
                true,
                false,
            ),
            (CatalogoDaPesquisa::Contato, form_vazio, vazio, true, false),
        ] {
            let quente = guardar && !indice_inicial;
            let respostas = if quente {
                [resposta].into_iter().collect()
            } else {
                [controle, form, resposta].into()
            };
            let mut roteiro = Roteiro {
                respostas,
                multiplo,
            };
            let obtido = buscar_sugestoes(
                &sessao,
                unidade.as_deref(),
                catalogo,
                TERMO,
                &colheita,
                &mut roteiro,
            )
            .unwrap();
            assert!(roteiro.respostas.is_empty());
            assert_eq!(obtido.requisicoes, if quente { 1 } else { 3 });
            assert!(
                obtido.sugestoes == crate::pesquisa_web::contato::itens(&html(resposta)).unwrap()
            );
            total += obtido.requisicoes;
            unidade = Some(obtido.unidade);
        }
        assert_eq!(total, if guardar { 5 } else { 9 });
        eprintln!("indice={guardar}: {total} requisições em assunto, contato e contato");
    }
}
