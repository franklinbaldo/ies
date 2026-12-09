use super::{Tela, conferir_escopo, publica_todos, tipos_publicados};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::id_decimal;
use crate::formulario_web::{TelaServida, derivar_submissao};
use crate::pagina_do_controle::codificacao_da_tela;
use crate::processo_criar_fluxo::operacoes::FILTRO_TIPOS;
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP verificado em IES_ACERVO_CACHE"]
fn replay_catalogo_tipos_processo_todos_goias() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/cadastro-listas-go--beb707305040.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    let [curta, completa, relida] = [2, 3, 4].map(|passo| &respostas[passo - 1]);
    for (resposta, metodo) in [(curta, "GET"), (completa, "POST"), (relida, "GET")] {
        assert_eq!(
            (resposta.metodo, resposta.operacao, resposta.status),
            (metodo, "procedimento_escolher_tipo", 200)
        );
    }
    let url = curta.interacao["response"]["url"].as_str().unwrap();
    let mime = gravacao::mime(curta.interacao);
    let curta = HtmlServido::do_corpo(&gravacao::corpo(curta.interacao), &mime).unwrap();
    assert!(publica_todos(&curta));
    assert!(tipos_publicados(&curta).is_err());
    let controle = &respostas[0];
    assert_eq!(
        (controle.metodo, controle.operacao, controle.status),
        ("GET", "procedimento_controlar", 200)
    );
    let html_controle = HtmlServido::do_corpo(
        &gravacao::corpo(controle.interacao),
        &gravacao::mime(controle.interacao),
    )
    .unwrap();
    let unidade = crate::controle_reconhecido::unidade_do_controle(&html_controle).unwrap();
    let url_controle = controle.interacao["response"]["url"].as_str().unwrap();
    let oferta = super::link_de_iniciar(&instalacao, url_controle, &html_controle).unwrap();
    for chave in ["infra_sistema", "infra_unidade_atual"] {
        assert_eq!(
            id_decimal(&oferta, chave).ok(),
            Some(id_decimal(url_controle, chave).unwrap()),
        );
    }
    let curta = Tela {
        url: url.to_owned(),
        html: curta,
        mime: mime.clone(),
    };
    assert!(conferir_escopo(&curta, &unidade).is_some());
    assert!(conferir_escopo(&curta, "unidade divergente").is_none());
    let tela = TelaServida {
        url,
        html: &curta.html,
        codificacao: codificacao_da_tela(&mime).unwrap(),
    };
    let derivado = derivar_submissao(
        &FILTRO_TIPOS,
        &instalacao,
        &tela,
        Some(&unidade),
        &[("hdnFiltroTipoProcedimento", "T")],
    )
    .unwrap();
    assert!(completa.interacao["response"]["url"].as_str() == Some(derivado.url()));
    assert!(
        derivado
            .corpo()
            .split(|byte| *byte == b'&')
            .any(|par| par == b"hdnFiltroTipoProcedimento=T")
    );
    let catalogos = [completa, relida].map(|resposta| {
        let mime = gravacao::mime(resposta.interacao);
        let html = HtmlServido::do_corpo(&gravacao::corpo(resposta.interacao), &mime).unwrap();
        tipos_publicados(&html).unwrap()
    });
    assert_eq!(catalogos[0].len(), 866);
    assert!(
        catalogos[0]
            .iter()
            .map(|tipo| (&tipo.id, &tipo.nome))
            .eq(catalogos[1].iter().map(|tipo| (&tipo.id, &tipo.nome)))
    );
}
