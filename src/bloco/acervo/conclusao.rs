use super::{TipoBloco, gravacao, html_da_resposta, ler_lista};
use crate::bloco_estado::EstadoDoBloco;
use crate::cassette::{ZipDoAcervo, archive_filename, conferir_cassette_ate};
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::tela_html::{HtmlServido, arvore};
use std::path::{Path, PathBuf};

fn html(resposta: &gravacao::Resposta<'_>) -> HtmlServido {
    HtmlServido::de_teste(&html_da_resposta(resposta.interacao).expect("HTML original"))
}

#[test]
#[ignore = "requer o ZIP original conferido em IES_ACERVO_CACHE"]
fn replay_concluir_reabrir_bloco_unb_no_acervo() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("IES_ACERVO_CACHE"));
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/unb/bloco-concluir-unb--2b056fc99dad.md");
    let zip = ZipDoAcervo::ler(&cache.join(archive_filename(&card).unwrap())).unwrap();
    let gravada = conferir_cassette_ate(&card, &zip, 120_000_000).unwrap();
    assert_eq!(gravada.instalacao, "unb");
    let respostas = gravacao::respostas(&gravada.json);
    let passo = |numero: usize, metodo, operacao, status| {
        let r = &respostas[numero - 1];
        assert_eq!((r.metodo, r.operacao, r.status), (metodo, operacao, status));
        r
    };
    let criar = passo(6, "POST", "bloco_assinatura_cadastrar", 302);
    let lista = |numero, metodo| passo(numero, metodo, "bloco_assinatura_listar", 200);
    let gerado = lista(9, "GET");
    let concluir = passo(10, "POST", "bloco_concluir", 302);
    let sem_concluidos = lista(11, "GET");
    let concluido = lista(13, "POST");
    let oferta_reabrir = lista(22, "POST");
    let reabrir = passo(23, "GET", "bloco_reabrir", 302);
    let reaberto = lista(24, "GET");

    let criacao = gravacao::localizacao(criar.interacao).expect("Location da criação");
    let url_criacao = gravacao::url_sem_consulta(&gravada.json, criar.interacao);
    let numero = crate::bloco_cli::criar::id_do_aceite(criacao, &url_criacao)
        .expect("identidade publicada na criação");
    for r in [concluir, reabrir] {
        let location = gravacao::localizacao(r.interacao).expect("Location original");
        let consulta = ConsultaDoControlador::da_url(location.split_once('?').map(|(_, q)| q))
            .expect("consulta canônica");
        assert_eq!(consulta.acao(), Ok("bloco_assinatura_listar"));
        assert_eq!(consulta.acao_de_origem(), Ok(r.operacao));
        assert!(gravacao::corpo(r.interacao).is_empty());
    }
    assert!(concluir.interacao["request"].get("body_base64").is_none());
    assert_eq!(gravacao::parametro(reabrir.interacao, "id_bloco"), [numero]);

    let ler = |resposta| ler_lista(&html(resposta), TipoBloco::Assinatura).expect("lista original");
    for (resposta, esperado) in [
        (gerado, EstadoDoBloco::Gerado),
        (concluido, EstadoDoBloco::Concluido),
        (oferta_reabrir, EstadoDoBloco::Concluido),
        (reaberto, EstadoDoBloco::Gerado),
    ] {
        let lida = ler(resposta);
        let estados: Vec<_> = lida
            .lista
            .itens
            .iter()
            .filter(|b| b.numero == numero)
            .collect();
        assert!(matches!(estados.as_slice(), [bloco] if bloco.estado == esperado));
    }
    assert!(
        ler(sem_concluidos)
            .lista
            .itens
            .iter()
            .all(|b| b.numero != numero)
    );

    for (r, marcado) in [(sem_concluidos, false), (concluido, true)] {
        let tela = html(r);
        let dom = arvore(&tela);
        let caixas: Vec<_> = dom.com_id("chkSinEstadoConcluido").collect();
        assert!(matches!(caixas.as_slice(), [caixa] if caixa.presente("checked") == marcado));
    }

    let tela = html(oferta_reabrir);
    let dom = arvore(&tela);
    let lista_original = ler(oferta_reabrir);
    let detalhe = lista_original.href_do_bloco(numero).expect("link do bloco");
    let tabela = dom.com_id("tblBlocos").next().expect("tabela original");
    let linhas: Vec<_> = tabela
        .elementos("tr")
        .filter(|linha| {
            linha
                .elementos("a")
                .any(|a| a.atributo("href") == Some(detalhe))
        })
        .collect();
    let [linha] = linhas.as_slice() else {
        panic!("linha do bloco ambígua");
    };
    let instalacao = gravacao::instalacao(&gravada.json).expect("instalação da gravação");
    let url_acao = reabrir.interacao["response"]["url"].as_str().unwrap();
    let links = linha
        .elementos("a")
        .filter_map(|link| link.atributo("href"))
        .filter(|href| href.starts_with("controlador.php?acao=bloco_reabrir&"))
        .filter(|href| format!("{}/{href}", instalacao.url_base()) == url_acao)
        .count();
    assert_eq!(
        links, 1,
        "a lista publica o GET mutador realizado no passo seguinte"
    );
}
