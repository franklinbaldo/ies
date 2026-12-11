mod formulario;

use super::{ErroCatalogo, EscopoTotalCatalogo, Estado, Selecao, ler_para_listagem};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::legenda::Faixa;
use crate::tela_html::{HtmlServido, arvore};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn ler_cassette(caminho: &str) -> serde_json::Value {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR")).join(caminho);
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).expect("ZIP do card")))
        .expect("ZIP no cache do acervo");
    conferir_cassette_ate(&card, &zip, 20_000_000)
        .expect("integridade do card")
        .json
}

fn catalogo_get(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    assert_eq!(
        (resposta.metodo, resposta.operacao, resposta.status),
        ("GET", "marcador_listar", 200)
    );
    HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML original do catálogo"))
}

fn testemunhas(html: &HtmlServido, estado: Estado, total: usize) -> Selecao {
    let lista = ler_para_listagem(html, estado).expect("vista original do catálogo");
    assert_eq!(lista.escopo_total, Some(EscopoTotalCatalogo::VistaFiltrada));
    assert_eq!(lista.estado, estado);
    assert_eq!(lista.total_declarado, total);
    assert_eq!(lista.total_observado, total);
    assert_eq!(lista.itens.len(), total);
    assert_eq!(
        lista.faixa_observada,
        Some(Faixa {
            inicio: 1,
            fim: total
        })
    );

    let summary = match estado {
        Estado::Ativo => "Tabela de Marcadores.",
        Estado::Inativo => "Tabela de Marcadores Inativos.",
    };
    let dom = arvore(html);
    let area = dom
        .com_id("divInfraAreaTabela")
        .next()
        .expect("área do catálogo");
    let tabela = area
        .elementos("table")
        .find(|no| no.atributo("summary") == Some(summary))
        .expect("tabela publicada na vista");
    let ids = tabela.elementos("tr").skip(1).map(|linha| {
        linha
            .elementos("input")
            .find(|e| e.atributo("type") == Some("checkbox"))
            .and_then(|e| e.atributo("value"))
            .expect("identidade da caixa de seleção")
    });
    assert!(
        lista.itens.iter().map(|item| item.id.as_str()).eq(ids),
        "o leitor conserva as identidades publicadas e a ordem original"
    );
    assert!(lista.itens.iter().all(|item| item.estado == estado));
    lista
}

#[test]
#[ignore = "ZIPs de Goiás e PEN4 no IES_ACERVO_CACHE, somente offline"]
fn replay_catalogo_s_n_original_go_pen4() {
    for (card, ativos, inativos) in [
        (
            "cassettes/go/marcador-listar-estados-go--dccec894637f.md",
            63,
            810,
        ),
        (
            "cassettes/pen4/marcador-listar-estados-pen4--96cf765a9c69.md",
            3,
            1,
        ),
    ] {
        let entrada = ler_cassette(card);
        let respostas = gravacao::respostas(&entrada);
        // Nos passos 3, 6 e 8 a sessão publica S, N e S, por GET.
        let inicial = testemunhas(&catalogo_get(&respostas[2]), Estado::Ativo, ativos);
        let inativa = testemunhas(&catalogo_get(&respostas[5]), Estado::Inativo, inativos);
        let restaurada = testemunhas(&catalogo_get(&respostas[7]), Estado::Ativo, ativos);
        let ids_ativos: HashSet<_> = inicial.itens.iter().map(|e| e.id.as_str()).collect();
        assert!(
            inativa
                .itens
                .iter()
                .all(|e| !ids_ativos.contains(e.id.as_str()))
        );
        assert!(
            restaurada.itens == inicial.itens,
            "mesmos itens após a restauração"
        );
    }
}

#[test]
#[ignore = "ZIP do PEN3 no IES_ACERVO_CACHE, somente offline"]
fn replay_catalogo_n_get_sem_tabela_pen3() {
    let entrada = ler_cassette("cassettes/pen3/marcador-listar-estados-pen3--bec8c23594cc.md");
    let respostas = gravacao::respostas(&entrada);
    let html = catalogo_get(&respostas[5]);
    let dom = arvore(&html);
    assert!(
        dom.elementos("table")
            .all(|e| { e.atributo("summary") != Some("Tabela de Marcadores Inativos.") })
    );
    // A forma GET pode omitir o aviso que o POST publica. Não inferir zero
    // de uma área sem tabela; confrontar a presença do texto no original.
    if dom.elementos("label").any(|e| {
        e.tem_classe("infraLabelTabelaNenhumRegistro")
            && e.texto().trim() == "Nenhum registro encontrado."
    }) {
        let lista = ler_para_listagem(&html, Estado::Inativo).expect("aviso original");
        assert_eq!(lista.total_declarado, 0);
        assert!(lista.itens.is_empty());
    } else {
        assert!(matches!(
            ler_para_listagem(&html, Estado::Inativo),
            Err(ErroCatalogo::TabelaAusenteOuAmbigua)
        ));
    }
}

#[test]
#[ignore = "ZIP do PEN3 no IES_ACERVO_CACHE, somente offline"]
fn replay_catalogo_n_post_vazio_pen3() {
    let entrada = ler_cassette("cassettes/pen3/marcador-listar-estados-pen3--bec8c23594cc.md");
    let respostas = gravacao::respostas(&entrada);
    let resposta = respostas
        .iter()
        .find(|r| r.operacao == "marcador_listar" && r.metodo == "POST")
        .expect("POST original de troca para N");
    assert_eq!(resposta.status, 200);
    let html = HtmlServido::de_teste(
        &html_da_resposta(resposta.interacao).expect("HTML original do POST"),
    );
    let lista = ler_para_listagem(&html, Estado::Inativo).expect("vazio publicado na vista N");
    assert_eq!(lista.escopo_total, Some(EscopoTotalCatalogo::VistaFiltrada));
    assert_eq!(lista.estado, Estado::Inativo);
    assert_eq!(lista.total_declarado, 0);
    assert_eq!(lista.total_observado, 0);
    assert!(lista.itens.is_empty());
    assert!(lista.faixa_observada.is_none());
}

#[test]
fn escopo_total_catalogo_serializa_com_string_legada() {
    assert_eq!(
        serde_json::json!(EscopoTotalCatalogo::VistaFiltrada),
        serde_json::json!("vista_filtrada")
    );
}
