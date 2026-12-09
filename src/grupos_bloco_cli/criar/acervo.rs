//! Replay dos formulários e das releituras originais na UnB, em Goiás e na UFRJ.
use super::{
    PaginaDaLista, TelaServida, conferir_criacao, derivar, id_do_aceite, integral, url_novo,
};
use super::{alterar, excluir};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::Redirecionamento302;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn url<'a>(passo: &Resposta<'a>) -> &'a str {
    passo.interacao["response"]["url"]
        .as_str()
        .expect("URL da gravação")
}

fn html(passo: &Resposta<'_>) -> HtmlServido {
    assert_eq!((passo.metodo, passo.status), ("GET", 200));
    let mime = gravacao::mime(passo.interacao);
    assert_eq!(mime, "text/html; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(passo.interacao), &mime).expect("HTML gravado")
}

#[test]
#[ignore = "exige ZIP público com as cassettes de grupo de blocos em IES_ACERVO_CACHE"]
fn replay_grupo_bloco_criar_unb_go_ufrj() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (card, [antes, cadastro, post, relido], total) in [
        (
            "unb/grupo-bloco-ciclo-unb--4c19b17debc2.md",
            [7, 8, 9, 11],
            24,
        ),
        (
            "go/grupo-bloco-ciclo-go--d36dfa53eaf9.md",
            [9, 10, 11, 13],
            10,
        ),
        (
            "ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md",
            [7, 8, 9, 11],
            0,
        ),
    ] {
        let card = raiz.join(card);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
            .expect("ZIP no cache");
        let gravacao =
            conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade da gravação");
        let instalacao = gravacao::instalacao(&gravacao.json).expect("instalação gravada");
        let respostas = gravacao::respostas(&gravacao.json);
        let passo = |i: usize| &respostas[i - 1];
        let lista_antes = html(passo(antes));
        let unidade = crate::controle_contexto::unidade_html(&arvore(&lista_antes))
            .expect("barra original")
            .expect("unidade publicada");
        let lista = PaginaDaLista {
            instalacao: instalacao.clone(),
            unidade: unidade.clone(),
            url: url(passo(antes)).into(),
            html: lista_antes,
            escopo_conferido: false,
            codificacao: codificacao_da_tela(&gravacao::mime(passo(antes).interacao)),
        };
        let url_cadastro = url_novo(&lista).expect("oferta de cadastro original");
        assert!(
            url_cadastro == url(passo(cadastro)),
            "destino da oferta deve coincidir com o GET gravado"
        );
        assert_eq!(passo(cadastro).operacao, "grupo_bloco_cadastrar");
        let tela_cadastro = html(passo(cadastro));
        let codificacao = codificacao_da_tela(&gravacao::mime(passo(cadastro).interacao))
            .expect("charset original");
        let tela = TelaServida {
            url: &url_cadastro,
            html: &tela_cadastro,
            codificacao,
        };

        let resposta = passo(post);
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            ("POST", "grupo_bloco_cadastrar", 302)
        );
        let retorno = Redirecionamento302::sintetico(
            gravacao::localizacao(resposta.interacao),
            url(resposta),
        );
        let id = id_do_aceite(&retorno).expect("identidade do 302 gravado");
        let grupos_antes = integral(&lista).expect("lista antes do POST");
        assert_eq!(grupos_antes.len(), total);
        let lista_depois = PaginaDaLista {
            instalacao,
            unidade,
            url: url(passo(relido)).into(),
            html: html(passo(relido)),
            escopo_conferido: false,
            codificacao: codificacao_da_tela(&gravacao::mime(passo(relido).interacao)),
        };
        assert_eq!(
            gravacao::parametro(passo(relido).interacao, "acao_origem"),
            ["bloco_assinatura_listar"]
        );
        let grupos_depois = integral(&lista_depois).expect("lista relida pela tela de blocos");
        let criado = grupos_depois
            .iter()
            .find(|g| g.id == id)
            .expect("grupo publicado na releitura");
        conferir_criacao(&grupos_antes, &grupos_depois, id, &criado.nome)
            .expect("um grupo novo, anteriores preservados");

        let submissao = derivar(&lista, &tela, "Revisão & Jurídico")
            .expect("submissão derivada do HTML original");
        assert!(
            submissao.url() == url(resposta),
            "action servida deve coincidir com o POST gravado"
        );
        assert_eq!(submissao.corpo(), b"hdnInfraTipoPagina=1&sbmCadastrarGrupoBloco=Salvar&txtNome=Revis%E3o+%26+Jur%EDdico&hdnIdGrupoBloco=");
        assert!(resposta.interacao["request"].get("body_base64").is_none());
    }
}

#[test]
#[ignore = "exige ZIP público com as cassettes de grupo de blocos em IES_ACERVO_CACHE"]
fn replay_grupo_bloco_alterar_unb_go_ufrj() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (card, [antes, formulario, post, relido]) in [
        (
            "unb/grupo-bloco-ciclo-unb--4c19b17debc2.md",
            [17, 18, 19, 21],
        ),
        ("go/grupo-bloco-ciclo-go--d36dfa53eaf9.md", [19, 20, 21, 23]),
        (
            "ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md",
            [17, 18, 19, 21],
        ),
    ] {
        let card = raiz.join(card);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
            .expect("ZIP no cache");
        let gravacao =
            conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade da gravação");
        let instalacao = gravacao::instalacao(&gravacao.json).expect("instalação gravada");
        let respostas = gravacao::respostas(&gravacao.json);
        let passo = |i: usize| &respostas[i - 1];
        let pagina = |i| {
            let html = html(passo(i));
            let unidade = crate::controle_contexto::unidade_html(&arvore(&html))
                .expect("barra original")
                .expect("unidade publicada");
            PaginaDaLista {
                instalacao: instalacao.clone(),
                unidade,
                url: url(passo(i)).into(),
                html,
                escopo_conferido: false,
                codificacao: codificacao_da_tela(&gravacao::mime(passo(i).interacao)),
            }
        };
        let lista = pagina(antes);
        let lista_depois = pagina(relido);
        assert_eq!(lista.unidade, lista_depois.unidade);
        assert_eq!(passo(formulario).operacao, "grupo_bloco_alterar");
        let ids = gravacao::parametro(passo(formulario).interacao, "id_grupo_bloco");
        let [id] = ids.as_slice() else {
            panic!("identidade singular do formulário");
        };
        let grupos_antes = integral(&lista).expect("catálogo antes do POST");
        let grupos_depois = integral(&lista_depois).expect("catálogo após o POST");
        let grupo_antes = grupos_antes
            .iter()
            .find(|g| g.id == *id)
            .expect("grupo oferecido");
        let grupo_depois = grupos_depois
            .iter()
            .find(|g| g.id == *id)
            .expect("mesmo grupo relido");
        let url_formulario = alterar::url_alterar(&lista, id).expect("link original da linha");
        assert!(
            url_formulario == url(passo(formulario)),
            "link deve coincidir com o GET gravado"
        );
        let tela = html(passo(formulario));
        let codificacao = codificacao_da_tela(&gravacao::mime(passo(formulario).interacao))
            .expect("charset original");
        let submissao = alterar::derivar(
            &lista,
            &TelaServida {
                url: &url_formulario,
                html: &tela,
                codificacao,
            },
            grupo_antes,
            "Revisão & Jurídico",
        )
        .expect("submissão derivada do HTML original");
        let resposta = passo(post);
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            ("POST", "grupo_bloco_alterar", 302)
        );
        assert!(
            submissao.url() == url(resposta),
            "action deve coincidir com o POST gravado"
        );
        assert_eq!(
            gravacao::parametro(passo(relido).interacao, "acao_origem"),
            ["bloco_assinatura_listar"]
        );
        let esperado = format!(
            "hdnInfraTipoPagina=1&sbmAlterarGrupoBloco=Salvar&txtNome=Revis%E3o+%26+Jur%EDdico&hdnIdGrupoBloco={id}"
        );
        assert!(
            submissao.corpo() == esperado.as_bytes(),
            "campos e codificação derivados"
        );
        assert!(resposta.interacao["request"].get("body_base64").is_none());
        let retorno = Redirecionamento302::sintetico(
            gravacao::localizacao(resposta.interacao),
            url(resposta),
        );
        alterar::conferir_aceite(&retorno, id).expect("âncora do mesmo grupo no 302 gravado");
        alterar::conferir_alteracao(&grupos_antes, &grupos_depois, id, &grupo_depois.nome)
            .expect("nome trocado e identidades preservadas na releitura independente");
    }
}

#[test]
#[ignore = "exige ZIP público com as cassettes de grupo de blocos em IES_ACERVO_CACHE"]
fn replay_grupo_bloco_excluir_unb_go_ufrj() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("cache do acervo"));
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    for (card, [edicao, antes, post, retorno, relido], total) in [
        (
            "unb/grupo-bloco-ciclo-unb--4c19b17debc2.md",
            [18, 25, 26, 27, 29],
            25,
        ),
        (
            "go/grupo-bloco-ciclo-go--d36dfa53eaf9.md",
            [20, 27, 28, 29, 31],
            11,
        ),
        (
            "ufrj/grupo-bloco-ciclo-ufrj--80ae9491ceb4.md",
            [18, 25, 26, 27, 29],
            1,
        ),
    ] {
        let card = raiz.join(card);
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
            .expect("ZIP no cache");
        let gravacao =
            conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade da gravação");
        let instalacao = gravacao::instalacao(&gravacao.json).expect("instalação gravada");
        let respostas = gravacao::respostas(&gravacao.json);
        let passo = |i: usize| &respostas[i - 1];
        let pagina = |i| {
            let html = html(passo(i));
            let unidade = crate::controle_contexto::unidade_html(&arvore(&html))
                .expect("barra original")
                .expect("unidade publicada");
            PaginaDaLista {
                instalacao: instalacao.clone(),
                unidade,
                url: url(passo(i)).into(),
                html,
                escopo_conferido: false,
                codificacao: codificacao_da_tela(&gravacao::mime(passo(i).interacao)),
            }
        };
        let lista = pagina(antes);
        let grupos_antes = integral(&lista).expect("catálogo antes da exclusão");
        assert_eq!(grupos_antes.len(), total);
        let ids = gravacao::parametro(passo(edicao).interacao, "id_grupo_bloco");
        let [id] = ids.as_slice() else {
            panic!("identidade singular do grupo antes da exclusão");
        };
        let submissao =
            excluir::derivar(&lista, &grupos_antes, id).expect("oferta individual original");
        let resposta = passo(post);
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            ("POST", "grupo_bloco_excluir", 302)
        );
        assert!(
            submissao.url() == url(resposta),
            "action deve coincidir com o POST gravado"
        );
        let corpo = std::str::from_utf8(submissao.corpo()).expect("corpo codificado");
        let ordem = grupos_antes
            .iter()
            .map(|g| g.id.as_str())
            .collect::<Vec<_>>()
            .join("%2C");
        let prefixo = format!(
            "hdnInfraTipoPagina=1&hdnInfraNroItens={total}&hdnInfraItemId={id}&hdnInfraItens={ordem}&hdnInfraItensHash="
        );
        let hash_e_restante = corpo
            .strip_prefix(&prefixo)
            .expect("controles preservados no corpo");
        let (hash, restante) = hash_e_restante
            .split_once('&')
            .expect("hash seguido dos demais controles");
        assert_eq!(hash.len(), 64);
        assert_eq!(
            restante,
            "hdnInfraItensSelecionados=&hdnInfraSelecoes=Infra&hdnInfraCampoOrd=Nome&hdnInfraTipoOrd=ASC"
        );
        assert!(resposta.interacao["request"].get("body_base64").is_none());
        excluir::conferir_aceite(&Redirecionamento302::sintetico(
            gravacao::localizacao(resposta.interacao),
            url(resposta),
        ))
        .expect("302 do controlador após a exclusão");
        for (passo_lista, origem) in [
            (retorno, "grupo_bloco_excluir"),
            (relido, "bloco_assinatura_listar"),
        ] {
            assert_eq!(
                gravacao::parametro(passo(passo_lista).interacao, "acao_origem"),
                [origem]
            );
            let lista_depois = pagina(passo_lista);
            assert_eq!(lista.unidade, lista_depois.unidade);
            excluir::conferir_exclusao(
                &grupos_antes,
                &integral(&lista_depois).expect("catálogo posterior"),
                id,
            )
            .expect("ausência do mesmo grupo e preservação dos outros");
        }
    }
}
