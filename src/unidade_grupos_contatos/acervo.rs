//! Replay exclusivo das leituras comprovadas pelo menu do Controle.
use super::{ACAO, web};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

struct Caso {
    instalacao: &'static str,
    card: &'static str,
    tabelas: usize,
    linhas: usize,
    vazias: usize,
}

const CASOS: [Caso; 7] = [
    Caso {
        instalacao: "unb",
        card: "grupo-contato-ciclo-unb--8b63c99ba09a",
        tabelas: 13,
        linhas: 87,
        vazias: 0,
    },
    Caso {
        instalacao: "pen1",
        card: "grupo-contato-ciclo-pen1--bedf3697cd6e",
        tabelas: 13,
        linhas: 22,
        vazias: 0,
    },
    Caso {
        instalacao: "pen1",
        card: "grupo-contato-obter-pen1--4ed412e59d10",
        tabelas: 3,
        linhas: 3,
        vazias: 0,
    },
    Caso {
        instalacao: "pen2",
        card: "grupo-contato-ciclo-pen2--41a81f6551bb",
        tabelas: 9,
        linhas: 9,
        vazias: 4,
    },
    Caso {
        instalacao: "pen3",
        card: "grupo-contato-ciclo-pen3--ef478028ecd9",
        tabelas: 9,
        linhas: 9,
        vazias: 4,
    },
    Caso {
        instalacao: "pen4",
        card: "grupo-contato-ciclo-pen4--c678fbf5b6dc",
        tabelas: 9,
        linhas: 9,
        vazias: 4,
    },
    Caso {
        instalacao: "ufrj",
        card: "grupo-contato-ciclo-ufrj--26ab74662672",
        tabelas: 9,
        linhas: 9,
        vazias: 4,
    },
];

fn url<'a>(resposta: &gravacao::Resposta<'a>) -> &'a str {
    resposta.interacao["response"]["url"]
        .as_str()
        .expect("URL gravada")
}

fn get_da_operacao(resposta: &gravacao::Resposta<'_>, operacao: &str) -> bool {
    resposta.operacao == operacao && resposta.metodo == "GET" && resposta.status == 200
}

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("corpo e charset do GET")
}

fn cassette(cache: &Path, pasta: &str, nome: &str) -> serde_json::Value {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes")
        .join(pasta)
        .join(format!("{nome}.md"));
    let nome_zip = archive_filename(&caminho).expect("card OKF");
    let zip = ZipDoAcervo::ler(&cache.join(nome_zip)).expect("ZIP do acervo em cache");
    let conferida =
        conferir_cassette_ate(&caminho, &zip, 120_000_000).expect("cassette verificada");
    assert_eq!(conferida.instalacao, pasta);
    conferida.json
}

fn conferir_ciclo(cache: &Path, caso: &Caso) {
    let json = cassette(cache, caso.instalacao, caso.card);
    let instalacao = gravacao::instalacao(&json).expect("instalação gravada");
    let respostas = gravacao::respostas(&json);
    let controle = respostas
        .iter()
        .find(|r| get_da_operacao(r, "procedimento_controlar"))
        .expect("GET Controle");
    let url_controle = url(controle);
    let html_controle = html(controle);
    let mut tabelas = 0;
    let mut linhas = 0;
    let mut vazias = 0;
    for resposta in respostas
        .iter()
        .filter(|r| get_da_operacao(r, ACAO.como_na_url()))
    {
        // O retorno após excluir traz `acao_origem`, fora da URL do menu.
        if !gravacao::parametro(resposta.interacao, "acao_origem").is_empty() {
            continue;
        }
        let resultado = web::ler_com(&instalacao, url_controle, &html_controle, None, |alvo| {
            assert!(
                alvo == url(resposta),
                "{}: URL do menu e GET gravado divergem",
                caso.card
            );
            Ok(html(resposta))
        });
        match resultado {
            Ok((_, lida)) => {
                assert_eq!(lida.total_observado, lida.total_declarado);
                if lida.total_observado == 0 {
                    vazias += 1;
                    assert!(lida.grupos.is_empty());
                    assert!(lida.faixa_observada.is_none());
                } else {
                    tabelas += 1;
                    linhas += lida.total_observado;
                    assert!(lida.faixa_observada.is_some());
                }
            }
            Err(erro) => panic!("{} passo {}: {erro:?}", caso.card, resposta.passo),
        }
    }
    assert_eq!(
        (tabelas, linhas, vazias),
        (caso.tabelas, caso.linhas, caso.vazias),
        "{}",
        caso.card
    );
    println!(
        "{}: {tabelas} tabelas, {linhas} linhas, {vazias} catálogos vazios reconhecidos",
        caso.card
    );
}

#[test]
#[ignore = "replay manual: requer ZIPs do acervo verificados em IES_ACERVO_CACHE"]
fn replay_listar_grupos_contatos_original() {
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for caso in &CASOS {
        conferir_ciclo(&cache, caso);
    }
    let go = cassette(&cache, "go", "unidade-listagens-go--2ea07a6d26ed");
    let instalacao = gravacao::instalacao(&go).expect("instalação de Goiás gravada");
    let respostas = gravacao::respostas(&go);
    let mut controles = 0;
    for recuperado in respostas
        .iter()
        .filter(|r| get_da_operacao(r, "procedimento_controlar"))
    {
        controles += 1;
        let resultado = web::ler_com(
            &instalacao,
            url(recuperado),
            &html(recuperado),
            None,
            |_| panic!("a ausência de menu em GO não pode disparar requisição"),
        );
        assert!(matches!(resultado, Err(web::ErroLeitura::MenuNaoOferecido)));
    }
    assert!(controles > 0);
    println!("GO: menu ausente em {controles} Controle(s)");
}

#[test]
#[ignore = "exige ZIP público PEN1 conferido em IES_ACERVO_CACHE"]
fn replay_original_grupo_contato_obter() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let json = cassette(&cache, "pen1", "grupo-contato-obter-pen1--4ed412e59d10");
    let instalacao = gravacao::instalacao(&json).expect("instalação gravada");
    let respostas = gravacao::respostas(&json);
    let controle = &respostas[0];
    assert!(get_da_operacao(controle, "procedimento_controlar"));

    for (passo_lista, passo_detalhes) in [(2, 3), (4, 5)] {
        let detalhe = &respostas[passo_detalhes];
        let id =
            crate::consulta_do_controlador::id_decimal(url(detalhe), "id_grupo_contato").unwrap();
        let html_detalhe = html(detalhe);
        let dom = crate::tela_html::arvore(&html_detalhe);
        let form =
            crate::formulario_web::localizar_formulario(&dom, "frmGrupoContatoCadastro").unwrap();
        let nome = form
            .com_id("txtNome")
            .next()
            .unwrap()
            .atributo("value")
            .unwrap();
        let pedido = if passo_detalhes == 3 {
            nome.to_uppercase()
        } else {
            id.to_owned()
        };
        let mut roteiro = [
            (&respostas[passo_lista], "grupo_contato_listar"),
            (detalhe, "grupo_contato_consultar"),
        ]
        .into_iter();
        let lido = super::consulta::obter_com(
            &instalacao,
            url(controle),
            &html(controle),
            None,
            &pedido,
            |alvo| {
                let (resposta, acao) = roteiro.next().expect("dois GETs após o Controle");
                assert!(get_da_operacao(resposta, acao));
                assert!(
                    alvo == url(resposta),
                    "URL publicada diverge do GET gravado"
                );
                Ok(html(resposta))
            },
        )
        .unwrap();
        assert!(roteiro.next().is_none());
        assert_eq!(lido.id, id);
        assert_eq!(lido.nome, nome);
        assert_eq!(
            serde_json::to_value(lido).unwrap()["contatos"]
                .as_array()
                .unwrap()
                .len(),
            4
        );
    }
}
