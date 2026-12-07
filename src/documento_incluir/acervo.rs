//! Prova original do lote interno em duas árvores da UnB e de Goiás.
use super::*;
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::formulario_web::TelaServida;
use crate::tela_html::HtmlServido;
use std::path::{Path, PathBuf};

fn html(i: &serde_json::Value) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(i).unwrap())
}

fn tela<'a>(i: &'a serde_json::Value, h: &'a HtmlServido) -> TelaServida<'a> {
    TelaServida {
        url: i["response"]["url"].as_str().unwrap(),
        html: h,
        codificacao: crate::pagina_do_controle::codificacao_da_tela(&gravacao::mime(i)).unwrap(),
    }
}

fn arvore(i: &serde_json::Value) -> ArvoreLida {
    let h = html(i);
    let nup = crate::arvore_processo::nup_declarado_na_arvore(h.as_str()).unwrap();
    let id = gravacao::id_procedimento(i).unwrap();
    crate::arvore_processo::ler_arvore(h.as_str(), &nup, &id).unwrap()
}

#[test]
#[ignore = "requer os ZIPs verificados de GO e UnB no IES_ACERVO_CACHE"]
fn replay_documento_incluir_multiplo_go_e_unb() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("cassettes");
    let cache = std::env::var_os("IES_ACERVO_CACHE").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cache/ies"),
        PathBuf::from,
    );
    for (inst, rev, [antes_a, antes_b, caixa, cadastro, post, depois_a, depois_b]) in [
        ("go", "fa4845e16ba9", [28, 29, 30, 31, 32, 33, 34]),
        ("unb", "cbaae321c0c1", [25, 26, 27, 28, 29, 30, 31]),
    ] {
        let card = base
            .join(inst)
            .join(format!("documento-incluir-{inst}--{rev}.md"));
        let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
        let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
        let instalacao = gravacao::instalacao(&captura.json).unwrap();
        let respostas = gravacao::respostas(&captura.json);
        let passo = |numero: usize, metodo, acao, status| {
            let r = respostas.get(numero - 1).expect("passo gravado");
            assert_eq!(
                (r.metodo, r.operacao, r.status),
                (metodo, acao, status),
                "{inst}"
            );
            r.interacao
        };
        let acao = AcaoDoSei::DocumentoGerarMultiplo.como_na_url();
        let originais =
            [antes_a, antes_b].map(|n| arvore(passo(n, "GET", "procedimento_visualizar", 200)));
        let nups = originais
            .each_ref()
            .map(|p| NumeroProcesso::novo(&p.processo.nup).unwrap());
        let primeira = passo(caixa, "GET", "procedimento_controlar", 200);
        let h = html(primeira);
        let unidade = crate::controle_reconhecido::unidade_do_controle(&h).unwrap();
        let (alvos, selecao) = caixa::selecionar(&instalacao, &tela(primeira, &h), &unidade, &nups)
            .unwrap_or_else(|e| panic!("{inst}: {e}"));
        assert!(
            caixa::selecionar(
                &instalacao,
                &tela(primeira, &h),
                &unidade,
                &[nups[0].clone(), nups[0].clone()]
            )
            .is_err()
        );
        let f = passo(cadastro, "POST", acao, 200);
        assert!(f["response"]["url"].as_str() == Some(selecao.url()));
        assert!(
            selecao
                .nomes_dos_campos()
                .iter()
                .filter(|n| n.starts_with("chk"))
                .count()
                == 2
        );
        let hf = html(f);
        let modelo = crate::documento::NumeroDocumento::novo(
            originais[0].documentos[0].numero_sei.as_deref().unwrap(),
        )
        .unwrap();
        let geracao = formulario::gerar(
            &instalacao,
            &tela(f, &hf),
            &unidade,
            &alvos,
            "Despacho",
            &modelo,
        )
        .unwrap_or_else(|e| panic!("{inst}: {e}"));
        assert!(
            formulario::gerar(
                &instalacao,
                &tela(f, &hf),
                &unidade,
                &alvos[..1],
                "Despacho",
                &modelo,
            )
            .is_err()
        );
        let r = passo(post, "POST", acao, 302);
        assert!(r["response"]["url"].as_str() == Some(geracao.url()));
        assert!(aceito(gravacao::localizacao(r), geracao.url()));
        let novos =
            [depois_a, depois_b].map(|n| arvore(passo(n, "GET", "procedimento_visualizar", 200)));
        let a = ocorrido(&alvos[0], &originais[0], &novos[0], "Despacho").unwrap();
        let b = ocorrido(&alvos[1], &originais[1], &novos[1], "Despacho").unwrap();
        assert!(a.id_documento != b.id_documento && a.documento != b.documento);
        assert!(ocorrido(&alvos[0], &originais[0], &novos[1], "Despacho").is_err());
        assert!(r["request"].get("body").is_none());
    }
}
