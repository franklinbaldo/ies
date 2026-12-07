use super::{ErroZip, conferir, numero_nominal};
use crate::arvore_processo::{ler_arvore, nup_declarado_na_arvore};
use crate::cassette::acervo::gravacao;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate, html_da_resposta};
use crate::processo_exportar::{endereco_download, selecao_da_arvore};
use crate::tela_html::HtmlServido;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_zip_seletivo_original_unb() {
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/processo-arquivo-apenas-alem-de-100-unb--dff8c4a20a0d.md");
    let cache =
        PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("diretório de cassettes"));
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let original = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    let instalacao = gravacao::instalacao(&original.json).unwrap();
    let respostas = gravacao::respostas(&original.json);
    let passo = |indice: usize, rota, metodo| {
        let r = &respostas[indice];
        assert_eq!((r.operacao, r.metodo, r.status), (rota, metodo, 200));
        r
    };
    let arvore = passo(9, "procedimento_visualizar", "GET");
    let geracao = passo(11, "procedimento_gerar_zip", "POST");
    let download = passo(12, "exibir_arquivo", "GET");
    let id = gravacao::id_procedimento(arvore.interacao).unwrap();
    for resposta in [geracao, download] {
        assert!(gravacao::id_procedimento(resposta.interacao).as_deref() == Some(id.as_str()));
    }
    assert_eq!(gravacao::parametro(arvore.interacao, "abrir_pastas"), ["1"]);
    assert!(geracao.interacao["request"].get("body_base64").is_none());
    let html = html_da_resposta(arvore.interacao).unwrap();
    let nup = nup_declarado_na_arvore(&html).unwrap();
    let lida = ler_arvore(&html, &nup, &id).expect("árvore original legível");
    let oferta = HtmlServido::de_teste(&html_da_resposta(geracao.interacao).unwrap());
    let link = endereco_download(&instalacao, &oferta, &id).expect("link original de download");
    assert!(download.interacao["response"]["url"].as_str() == Some(link.as_str()));

    let bytes = gravacao::corpo(download.interacao);
    let arquivo = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let membros: Vec<_> = arquivo
        .file_names()
        .map(|nome| {
            let nome = nome.expect("nome original legível");
            numero_nominal(nome.as_ref())
                .expect("número nominal do membro")
                .to_owned()
        })
        .collect();
    assert_eq!(membros.len(), 2);
    let numeros: Vec<_> = lida
        .documentos
        .iter()
        .filter_map(|doc| doc.numero_sei.as_ref())
        .collect();
    let pedidos: Vec<_> = numeros
        .iter()
        .filter(|numero| membros.contains(numero))
        .map(|numero| numero.as_str().to_owned())
        .collect();
    assert_eq!(pedidos.len(), 2);
    assert!(selecao_da_arvore(&lida.documentos, &pedidos, &html, &instalacao).is_ok());
    let limite = 64 * 1024 * 1024;
    conferir(Cursor::new(&bytes), &pedidos, limite).expect("ZIP da seleção observada");

    let outro = numeros
        .into_iter()
        .find(|numero| !membros.contains(numero))
        .expect("outro documento da árvore");
    assert!(matches!(
        conferir(
            Cursor::new(&bytes),
            &[pedidos[0].clone(), outro.as_str().to_owned()],
            limite
        ),
        Err(ErroZip::SelecaoZipDivergente)
    ));
}
