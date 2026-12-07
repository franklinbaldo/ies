//! Replay do cadastro derivado e da releitura original na UnB e em Goiás.
use super::{
    PaginaDaLista, TelaServida, conferir_criacao, derivar, id_do_aceite, integral, url_novo,
};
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
