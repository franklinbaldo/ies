use super::{ler, link};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao::{self, Resposta};
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::indice_local::unidade_dos_links;
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;
use crate::tela_html::arvore;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_assinaturas_externas_ufrj_no_acervo() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/ufrj/documento-assinatura-externa-ufrj--7e09a1815b35.md");
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let captura = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&captura.json).unwrap();
    let respostas = gravacao::respostas(&captura.json);
    contar_releituras_diretas(&respostas, &instalacao);
    let mut documentados = Vec::new();
    let mut alvo = None;
    for (passo, publicada) in [(18, false), (28, true), (37, true)] {
        let arvore = &respostas[passo - 2];
        let lista = &respostas[passo - 1];
        assert_eq!(
            (arvore.metodo, arvore.operacao, arvore.status),
            ("GET", "procedimento_visualizar", 200)
        );
        assert_eq!(
            (lista.metodo, lista.operacao, lista.status),
            ("GET", "assinatura_externa_gerenciar", 200)
        );
        let processo = gravacao::id_procedimento(arvore.interacao).unwrap();
        assert!(gravacao::id_procedimento(lista.interacao).as_deref() == Some(processo.as_str()));
        let documentos = gravacao::parametro(lista.interacao, "id_documento");
        let [id_doc] = documentos.as_slice() else {
            panic!("identidade documental na lista");
        };
        assert!(*alvo.get_or_insert(*id_doc) == *id_doc);
        let html = html_da_resposta(arvore.interacao).unwrap();
        let nup = nup_declarado_na_arvore(&html).unwrap();
        let lida = ler_arvore(&html, &nup, &processo).unwrap();
        assert!(lida.documentos.iter().any(|d| d.id == *id_doc));
        let identidade = (*id_doc, processo.as_str());
        let url = link(&instalacao, &html, identidade).expect("oferta de assinaturas na árvore");
        assert!(lista.interacao["response"]["url"].as_str() == Some(url.as_str()));
        let tela = HtmlServido::de_teste(&html_da_resposta(lista.interacao).unwrap());
        if publicada {
            let itens = ler(&instalacao, &tela, identidade).expect("lista publicada legível");
            assert_eq!(itens.len(), 1);
            documentados.push(itens.into_iter().next().unwrap());
        } else {
            assert!(ler(&instalacao, &tela, identidade).is_err());
        }
        assert!(ler(&instalacao, &tela, ("0", &processo)).is_err());
    }
    let [antes, depois] = documentados.as_mut_slice() else {
        panic!("listas antes e depois do cancelamento gravado");
    };
    assert!(antes.cancelamento.is_empty());
    assert!(!depois.cancelamento.is_empty());
    antes.cancelamento.clone_from(&depois.cancelamento);
    assert!(antes == depois);
}

fn contar_releituras_diretas(respostas: &[Resposta<'_>], instalacao: &Instalacao) {
    let mut anteriores = BTreeMap::new();
    let mut diretas = 0;
    let mut com_escopo = 0;
    let mut com_sistema = 0;
    for lista in respostas.iter().filter(|p| {
        (p.metodo, p.operacao, p.status) == ("GET", "assinatura_externa_gerenciar", 200)
    }) {
        let Some(url) = lista.interacao["response"]["url"].as_str() else {
            continue;
        };
        let Some(anterior) = anteriores.insert(url, lista.passo) else {
            continue;
        };
        let intervalo = respostas
            .get(anterior + 1..lista.passo)
            .expect("intervalo gravado");
        if intervalo.iter().any(|p| {
            p.metodo == "GET"
                && matches!(p.operacao, "arvore_visualizar" | "procedimento_visualizar")
        }) {
            continue;
        }
        diretas += 1;
        let Some(processo) = gravacao::id_procedimento(lista.interacao) else {
            continue;
        };
        let documentos = gravacao::parametro(lista.interacao, "id_documento");
        let [documento] = documentos.as_slice() else {
            continue;
        };
        let tela = HtmlServido::de_teste(&html_da_resposta(lista.interacao).unwrap());
        let dom = arvore(&tela);
        let acao_do_formulario = dom
            .com_id("frmGerenciarAssinaturaExterna")
            .next()
            .and_then(|form| form.atributo("action"));
        if ler(instalacao, &tela, (documento, &processo)).is_ok()
            && unidade_dos_links(url).ok().is_some_and(|unidade| {
                acao_do_formulario
                    .and_then(|acao| unidade_dos_links(acao).ok())
                    .is_some_and(|exibida| exibida == unidade)
            })
        {
            com_escopo += 1;
            if super::id_da_url(url, "infra_sistema").is_ok_and(|sistema| {
                acao_do_formulario.and_then(|acao| super::id_da_url(acao, "infra_sistema").ok())
                    == Some(sistema)
            }) {
                com_sistema += 1;
            }
        }
    }
    println!(
        "Assinaturas externas UFRJ: {diretas} releituras diretas, {com_escopo} com formulário e unidade conferidos"
    );
    assert_eq!((diretas, com_escopo, com_sistema), (2, 2, 2));
}
