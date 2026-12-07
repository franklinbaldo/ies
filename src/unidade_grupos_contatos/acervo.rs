//! Replay exclusivo das leituras comprovadas pelo menu do Controle.
use super::{ACAO, ErroLista, exclusao, web};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

struct Caso {
    instalacao: &'static str,
    card: &'static str,
    tabelas: usize,
    linhas: usize,
    sem_tabela: usize,
}

const CASOS: [Caso; 7] = [
    Caso {
        instalacao: "unb",
        card: "grupo-contato-ciclo-unb--8b63c99ba09a",
        tabelas: 13,
        linhas: 87,
        sem_tabela: 0,
    },
    Caso {
        instalacao: "pen1",
        card: "grupo-contato-ciclo-pen1--bedf3697cd6e",
        tabelas: 13,
        linhas: 22,
        sem_tabela: 0,
    },
    Caso {
        instalacao: "pen1",
        card: "grupo-contato-obter-pen1--4ed412e59d10",
        tabelas: 3,
        linhas: 3,
        sem_tabela: 0,
    },
    Caso {
        instalacao: "pen2",
        card: "grupo-contato-ciclo-pen2--41a81f6551bb",
        tabelas: 9,
        linhas: 9,
        sem_tabela: 4,
    },
    Caso {
        instalacao: "pen3",
        card: "grupo-contato-ciclo-pen3--ef478028ecd9",
        tabelas: 9,
        linhas: 9,
        sem_tabela: 4,
    },
    Caso {
        instalacao: "pen4",
        card: "grupo-contato-ciclo-pen4--c678fbf5b6dc",
        tabelas: 9,
        linhas: 9,
        sem_tabela: 4,
    },
    Caso {
        instalacao: "ufrj",
        card: "grupo-contato-ciclo-ufrj--26ab74662672",
        tabelas: 9,
        linhas: 9,
        sem_tabela: 4,
    },
];

#[test]
#[ignore = "requer os seis ZIPs de ciclo no cache verificado"]
fn replay_grupo_contato_excluir_original() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache verificado"));
    for (pasta, card, total) in [
        ("unb", "grupo-contato-ciclo-unb--8b63c99ba09a", 7),
        ("pen1", "grupo-contato-ciclo-pen1--bedf3697cd6e", 2),
        ("pen2", "grupo-contato-ciclo-pen2--41a81f6551bb", 1),
        ("pen3", "grupo-contato-ciclo-pen3--ef478028ecd9", 1),
        ("pen4", "grupo-contato-ciclo-pen4--c678fbf5b6dc", 1),
        ("ufrj", "grupo-contato-ciclo-ufrj--26ab74662672", 1),
    ] {
        let original = cassette(&cache, pasta, card);
        let instalacao = gravacao::instalacao(&original).expect("instalação gravada");
        let respostas = gravacao::respostas(&original);
        let controle = respostas
            .iter()
            .find(|r| get_da_operacao(r, "procedimento_controlar"))
            .expect("Controle");
        let (unidade, contexto, menu) =
            web::menu(&instalacao, url(controle), &html(controle), None)
                .expect("menu com contexto publicado");
        let passo = |n: usize| &respostas[n - 1];
        let antes = passo(26);
        let post = passo(27);
        let apos_302 = passo(28);
        let releitura = passo(29);
        assert_eq!(
            (post.operacao, post.metodo, post.status),
            ("grupo_contato_excluir", "POST", 302)
        );
        assert!(
            url(antes) == menu && url(releitura) == menu,
            "mesmo menu na leitura independente"
        );
        let pagina = html(antes);
        let lista = super::ler(&instalacao, &pagina, &unidade, &contexto).expect("lista inicial");
        assert_eq!(lista.grupos.len(), total);
        let ler = |passo: &gravacao::Resposta<'_>| {
            assert!(get_da_operacao(passo, ACAO.como_na_url()));
            exclusao::ler_catalogo(
                &instalacao,
                url(passo),
                &html(passo),
                &unidade,
                &contexto,
                total == 1,
            )
            .expect("catálogo completo ou forma vazia após o último grupo")
        };
        let lida = ler(releitura);
        let excluido = lista
            .grupos
            .iter()
            .find(|g| !lida.iter().any(|d| d.id == g.id))
            .expect("ausência observada na leitura independente");
        assert_eq!(
            gravacao::parametro(apos_302.interacao, "acao_origem"),
            ["grupo_contato_excluir"]
        );
        exclusao::conferir_exclusao(&lista.grupos, &ler(apos_302), &excluido.id)
            .expect("ausência após o 302");
        exclusao::conferir_exclusao(&lista.grupos, &lida, &excluido.id)
            .expect("ausência relida e demais grupos preservados");
        if total == 1 {
            assert!(
                super::ler(&instalacao, &html(releitura), &unidade, &contexto).is_err(),
                "a listagem geral mantém o contrato de vazio sem contador"
            );
        }
        let mime = gravacao::mime(antes.interacao);
        assert_eq!(mime, "text/html; charset=iso-8859-1");
        let tela = crate::formulario_web::TelaServida {
            url: url(antes),
            html: &pagina,
            codificacao: crate::pagina_do_controle::codificacao_da_tela(&mime)
                .expect("charset gravado"),
        };
        let s = exclusao::preparar(&instalacao, &tela, &unidade, &lista.grupos, &excluido.id)
            .expect("submissão individual derivada");
        assert!(s.url() == url(post), "URL exata da ação publicada");
        let corpo = std::str::from_utf8(s.corpo()).expect("corpo codificado");
        let ids = lista
            .grupos
            .iter()
            .map(|g| g.id.as_str())
            .collect::<Vec<_>>()
            .join("%2C");
        let prefixo = format!(
            "hdnInfraTipoPagina=1&hdnInfraNroItens={total}&hdnInfraItemId={}&hdnInfraItens={ids}&hdnInfraItensHash=",
            excluido.id,
        );
        let (hash, fim) = corpo
            .strip_prefix(&prefixo)
            .and_then(|s| s.split_once('&'))
            .expect("identidade individual, IDs publicados e hash");
        assert_eq!(hash.len(), 64);
        assert_eq!(fim, "hdnInfraItensSelecionados=&hdnInfraSelecoes=Infra");
        let retorno = crate::formulario_web::Redirecionamento302::sintetico(
            gravacao::localizacao(post.interacao),
            url(post),
        );
        exclusao::conferir_aceite(&instalacao, &retorno).expect("retorno original");
        assert!(post.interacao["request"].get("body_base64").is_none());
    }
}

pub(super) fn url<'a>(resposta: &gravacao::Resposta<'a>) -> &'a str {
    resposta.interacao["response"]["url"]
        .as_str()
        .expect("URL gravada")
}

pub(super) fn get_da_operacao(resposta: &gravacao::Resposta<'_>, operacao: &str) -> bool {
    resposta.operacao == operacao && resposta.metodo == "GET" && resposta.status == 200
}

pub(super) fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    HtmlServido::do_corpo(
        &gravacao::corpo(resposta.interacao),
        &gravacao::mime(resposta.interacao),
    )
    .expect("corpo e charset do GET")
}

pub(super) fn cassette(cache: &Path, pasta: &str, nome: &str) -> serde_json::Value {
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
    let mut sem_tabela = 0;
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
                tabelas += 1;
                linhas += lida.total_observado;
                assert_eq!(lida.total_observado, lida.total_declarado);
            }
            Err(web::ErroLeitura::Lista(ErroLista::VazioNaoComprovado)) => sem_tabela += 1,
            Err(erro) => panic!("{} passo {}: {erro:?}", caso.card, resposta.passo),
        }
    }
    assert_eq!(
        (tabelas, linhas, sem_tabela),
        (caso.tabelas, caso.linhas, caso.sem_tabela),
        "{}",
        caso.card
    );
    println!(
        "{}: {tabelas} tabelas, {linhas} linhas, {sem_tabela} áreas vazias recusadas",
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
