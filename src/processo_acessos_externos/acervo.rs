//! Replay da disponibilização e do cancelamento observados em Goiás.
use super::*;
use crate::cassette::{ZipDoAcervo, acervo::gravacao, conferir_cassette_ate, html_da_resposta};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "exige o lote original de Goiás em IES_ACERVO_CACHE"]
fn replay_acessos_externos_de_go_antes_de_liberar_e_apos_cancelar() {
    let cache = PathBuf::from(std::env::var_os("IES_ACERVO_CACHE").expect("acervo verificado"));
    let zip = ZipDoAcervo::ler(&cache.join("lote-c7a4af8d9d70ddc3.zip")).expect("lote GO");
    let card = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("cassettes/go/processo-acesso-externo-go--34dedaf86d52.md");
    let gravacao = conferir_cassette_ate(&card, &zip, 120_000_000).expect("hashes do acervo");
    let respostas = gravacao::respostas(&gravacao.json);
    let passo_da_arvore = respostas.get(6).expect("árvore do processo");
    let inicial = respostas.get(7).expect("formulário inicial");
    let instalacao = gravacao::instalacao(&gravacao.json).expect("origem GO");
    let ids = gravacao::parametro(inicial.interacao, "id_procedimento");
    let [id] = ids.as_slice() else {
        panic!("identidade ausente no passo de consulta");
    };
    let original = inicial.interacao["response"]["url"]
        .as_str()
        .expect("URL gravada");
    let html = html_da_resposta(passo_da_arvore.interacao).expect("árvore da gravação");
    let url = link_dos_acessos_externos(&instalacao, &html, id).expect("ação publicada na árvore");
    assert!(url == original, "a barra deve publicar a URL gravada");
    let [apos_liberar, apos_cancelar] = [15, 21].map(|numero| {
        let passo = respostas.get(numero).expect("releitura gravada");
        passo.interacao["response"]["url"].as_str() == Some(original)
    });
    println!(
        "Goiás - GET da lista pela oferta inicial: após liberar={apos_liberar}, após cancelar={apos_cancelar}"
    );
    assert!(
        apos_liberar && apos_cancelar,
        "releituras devem usar a oferta original"
    );
    let unidade = gravacao::parametro(inicial.interacao, "infra_unidade_atual");
    let tem_escopo_numerico = matches!(unidade.as_slice(), [id] if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()));
    let escopo_nos_formularios = [7, 15, 21].map(|numero| {
        let passo = respostas.get(numero).expect("leitura gravada");
        let html = HtmlServido::de_teste(&html_da_resposta(passo.interacao).expect("HTML do lote"));
        let dom = arvore(&html);
        dom.com_id("frmAcessoExternoGerenciar")
            .next()
            .and_then(|form| form.atributo("action"))
            .and_then(|action| action.split_once('?'))
            .and_then(|(_, query)| {
                crate::consulta_do_controlador::ConsultaDoControlador::ler(query).ok()
            })
            .and_then(|query| query.unico("infra_unidade_atual").ok())
            .is_some_and(|id| tem_escopo_numerico && unidade == [id])
    });
    println!("Goiás - escopo numérico confirmado pelo formulário: {escopo_nos_formularios:?}");
    let ler_passo = |numero: usize| {
        let passo = respostas.get(numero).expect("passo da gravação");
        assert_eq!(
            (passo.metodo, passo.operacao, passo.status),
            ("GET", "acesso_externo_gerenciar", 200)
        );
        let html = HtmlServido::de_teste(&html_da_resposta(passo.interacao).expect("HTML do lote"));
        let lista = ler_lista(&instalacao, &html, id)
            .unwrap_or_else(|erro| panic!("passo {numero}: {erro}"));
        let sistema = id_decimal(original, "infra_sistema").expect("sistema da oferta de Goiás");
        assert_eq!(
            lista.sistema.as_deref(),
            Some(sistema),
            "o formulário do passo {numero} deve confirmar o mesmo sistema"
        );
        lista.itens
    };
    assert_eq!(escopo_nos_formularios, [true; 3]);
    assert!(ler_passo(7).is_empty());
    let vigente = ler_passo(15);
    let cancelado = ler_passo(21);
    let [vigente] = vigente.as_slice() else {
        panic!("uma disponibilização vigente")
    };
    let [cancelado] = cancelado.as_slice() else {
        panic!("uma disponibilização cancelada")
    };
    assert!(vigente.id == cancelado.id && vigente.cancelada_em.is_empty());
    assert!(!cancelado.cancelada_em.is_empty());
    assert!(!vigente.destinatario.is_empty() && vigente.email.contains('@'));
}
