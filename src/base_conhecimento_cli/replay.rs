use super::*;
use crate::transporte::RespostaWeb;
use std::{fs, io::Cursor, path::Path};

fn tela(pasta: &Path, arquivo: &str) -> HtmlServido {
    let bytes = fs::read(pasta.join(arquivo)).unwrap();
    HtmlServido::do_corpo(&bytes, "text/html; charset=iso-8859-1").unwrap()
}

#[test]
#[ignore = "requer capturas privadas da UFRJ e PEN3"]
fn replay_base_conhecimento_ufrj_e_pen3() {
    let raiz = std::env::var_os("IES_CAPTURAS_BASE_CONHECIMENTO").unwrap();
    let raiz = Path::new(&raiz);
    let pasta = raiz.join("2026-12-08-ufrj-base-conhecimento");
    let instalacao = Instalacao::interpretar("https://teste.sei.tic.ufrj.br/sei").unwrap();
    let controle = tela(&pasta, "controle-original.html");
    let (url, unidade) = link_do_menu(&instalacao, &controle).unwrap();
    let html = tela(&pasta, "base-pesquisar-original.html");
    let corpo = fs::read_to_string(pasta.join("busca-palavra-post.txt")).unwrap();
    let termo = corpo
        .strip_prefix("hdnInfraTipoPagina=1&q=")
        .unwrap()
        .strip_suffix("&partialfields=&hdnInicio=0")
        .unwrap();
    let submissao = derivar_submissao(
        &CONSULTAR,
        &instalacao,
        &TelaServida {
            url: &url,
            html: &html,
            codificacao: crate::formulario_web::CodificacaoDaTela::Iso88591,
        },
        Some("FCC"),
        &[("q", termo)],
    )
    .unwrap();
    assert_eq!(submissao.corpo(), corpo.as_bytes());
    let html = tela(&pasta, "busca-palavra-resposta.html");
    let (total, resultados) = ler_resultados(&instalacao, &html, &unidade).unwrap();
    assert_eq!(total, 6);
    assert_eq!(resultados.len(), 6);
    assert_eq!(
        resultados
            .iter()
            .map(|l| l.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        5
    );
    let artigo = fs::read(pasta.join("artigo-resultado-resposta.html")).unwrap();
    let tamanho = artigo.len();
    let html = decodificar_artigo(RespostaWeb {
        status_code: 200,
        mime: String::new(),
        content_length: Some(tamanho),
        localizacao: None,
        corpo: Cursor::new(artigo),
    })
    .unwrap();
    assert!(arvore(&html).elementos("body").next().is_some());

    let pasta = raiz.join("2026-12-08-pen3-base-conhecimento");
    let instalacao =
        Instalacao::interpretar("https://sei.orgao3.tramita.processoeletronico.gov.br/sei")
            .unwrap();
    let controle = tela(&pasta, "controle-original.html");
    let (_, unidade) = link_do_menu(&instalacao, &controle).unwrap();
    let vazia = tela(&pasta, "busca-vazia-resposta.html");
    let (total, resultados) = ler_resultados(&instalacao, &vazia, &unidade).unwrap();
    assert_eq!(total, 0);
    assert!(resultados.is_empty());
}
