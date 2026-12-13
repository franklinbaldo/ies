//! Confere oferta, destino, 302 e releitura da retirada original na UnB.
use super::{conferir_retorno, ler_oferta};
use crate::bloco_detalhe::ler_detalhe_anotacoes_literais;
use crate::bloco_estado::EstadoDoBloco;
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::formulario_web::{Redirecionamento302, RespostaDoEnvio};
use crate::tela_html::{HtmlServido, arvore};
use crate::{bloco, controle_contexto};
use std::path::{Path, PathBuf};

fn url<'a>(resposta: &Resposta<'a>) -> &'a str {
    resposta.interacao["response"]["url"]
        .as_str()
        .expect("URL da resposta")
}

fn html(resposta: &Resposta<'_>) -> HtmlServido {
    assert_eq!((resposta.metodo, resposta.status), ("GET", 200));
    let mime = gravacao::mime(resposta.interacao);
    assert_eq!(mime, "text/html; charset=iso-8859-1");
    HtmlServido::do_corpo(&gravacao::corpo(resposta.interacao), &mime).expect("HTML gravado")
}

#[test]
#[ignore = "ZIP UnB verificado em IES_ACERVO_CACHE, somente offline"]
fn replay_retirada_singular_de_documento_no_bloco_unb() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/bloco-incluir-anotar-retirar-unb--c3232a87e814.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
        .expect("ZIP no cache");
    let gravada = conferir_cassette_ate(&card, &zip, 120_000_000).expect("integridade da gravação");
    let instalacao = gravacao::instalacao(&gravada.json).expect("instalação gravada");
    let respostas = gravacao::respostas(&gravada.json);
    let passo = |i: usize| &respostas[i - 1];
    let bloco = gravacao::parametro(passo(138).interacao, "id_bloco");
    let [bloco] = bloco.as_slice() else {
        panic!("identidade da lista gravada")
    };
    let leitura = |i| {
        let tela = html(passo(i));
        let lista = ler_detalhe_anotacoes_literais(
            &tela,
            bloco,
            bloco::TipoBloco::Assinatura,
            EstadoDoBloco::Gerado,
        )
        .expect("leitura do bloco gravado");
        let unidade = controle_contexto::unidade_html(&arvore(&tela))
            .expect("barra gravada")
            .expect("unidade gravada");
        (tela, lista, unidade)
    };
    let (tela, antes, unidade) = leitura(138);
    let [alvo] = antes.itens.as_slice() else {
        panic!("um documento antes da retirada")
    };
    let documento = alvo.documento.as_deref().expect("número do documento");
    let oferta = ler_oferta(
        &instalacao,
        &tela,
        bloco,
        super::documentos::AlvoDoBloco::Documento(documento),
        0,
        1,
    )
    .expect("retirada publicada na linha");

    let post = passo(139);
    assert_eq!(
        (post.metodo, post.operacao, post.status),
        ("POST", "rel_bloco_protocolo_excluir", 302)
    );
    assert!(url(post) == format!("{}/{}", instalacao.url_base(), oferta.destino));
    let retorno = gravacao::localizacao(post.interacao).expect("Location do POST");
    conferir_retorno(
        RespostaDoEnvio::Redirecionamento(Redirecionamento302::sintetico(Some(retorno), url(post))),
        &instalacao,
        bloco,
        &oferta,
    )
    .expect("retorno ao bloco e unidade originais");
    assert!(post.interacao["request"].get("body_base64").is_none());
    for (i, origem) in [
        (140, "rel_bloco_protocolo_excluir"),
        (146, "bloco_assinatura_listar"),
    ] {
        let (tela, lista, depois) = leitura(i);
        assert_eq!(depois, unidade);
        assert_eq!(
            gravacao::parametro(passo(i).interacao, "id_bloco"),
            [*bloco]
        );
        assert_eq!(
            gravacao::parametro(passo(i).interacao, "acao_origem"),
            [origem]
        );
        assert_eq!(lista.total_declarado, 0);
        assert!(lista.itens.is_empty());
        let formulario = arvore(&tela);
        assert!(formulario.com_id("tblProtocolosBlocos").next().is_none());
        assert!(
            formulario
                .com_id("hdnInfraNroItens")
                .next()
                .is_some_and(|e| e.atributo("value") == Some("0"))
        );
    }
}
