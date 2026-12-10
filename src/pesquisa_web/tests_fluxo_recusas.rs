//! Recusas do fluxo de pesquisa: controle, origem, paginação e limite do termo.
use super::*;

#[test]
fn controle_sem_o_link_da_pesquisa_para_no_primeiro_get() {
    let (r, pedidos) = buscar("00001", None, None, vec![ok(controle(""))]);
    assert_eq!(
        r.unwrap_err(),
        ErroBuscaDeProcesso::Link(
            crate::pesquisa_web::link_da_pesquisa::ErroLinkDaPesquisa::LinkDaPesquisaAusenteNoControle
        )
    );
    assert_eq!(pedidos, vec![get(url_controle())]);
}

#[test]
fn link_para_outro_host_e_recusado_sem_segunda_requisicao() {
    let outro = format!("https://outro.exemplo.org/sei/{}", href_do_menu());
    let (_r, pedidos) = buscar("00001", None, None, vec![ok(controle(&menu(&outro)))]);
    assert_eq!(pedidos.len(), 1);
}

#[test]
fn unidade_solicitada_diferente_para_no_controle() {
    let (r, pedidos) = buscar("00001", None, Some("OUTRA"), vec![ok(controle_com_menu())]);
    assert_eq!(
        r.unwrap_err(),
        ErroBuscaDeProcesso::UnidadeDoControleDiferenteDaSolicitada
    );
    assert_eq!(pedidos.len(), 1);
}

#[test]
fn controle_nao_reconhecido_para_no_primeiro_get() {
    let (r, pedidos) = buscar(
        "00001",
        None,
        None,
        vec![ok(format!("<html>{}</html>", menu(&href_do_menu())))],
    );
    assert!(matches!(r, Err(ErroBuscaDeProcesso::Controle(_))));
    assert_eq!(pedidos.len(), 1);
}

#[test]
fn origem_de_outra_instalacao_nao_envia_nada() {
    let (_pasta, arquivo) = cookie();
    let url = url_controle();
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: "https://outro.exemplo.org/sei",
        cookie: &CookieDaSessao::ler(&arquivo),
        controle_do_relogin: None,
    };
    let termo = NumeroProcesso::novo("1").unwrap();
    let pedido = PedidoDeBusca {
        termo: termo.as_str(),
        pagina: None,
        unidade: None,
    };
    let mut roteiro = Roteiro::novo(vec![]);
    assert_eq!(
        buscar_processo(&sessao, &pedido, &mut roteiro),
        Err(ErroBuscaDeProcesso::Transporte(
            FalhaTransporte::OrigemNaoAutorizada
        ))
    );
    assert_eq!(roteiro.pedidos, vec![]);
}

#[test]
fn pagina_obtida_com_outra_faixa_e_recusada() {
    let (_r, pedidos) = buscar(
        "00001",
        Some(2),
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado("00001", 1, 10, "1.234")),
            ok(resultado("00001", 1, 10, "1.234")),
        ],
    );
    assert_eq!(pedidos.len(), 4);
}

#[test]
fn tela_de_resultado_com_outro_termo_nao_pagina() {
    let (_r, pedidos) = buscar(
        "00001",
        Some(2),
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado("00002", 1, 10, "1.234")),
        ],
    );
    assert_eq!(pedidos.len(), 3);
}

#[test]
fn termo_acima_do_maxlength_servido_para_antes_do_post() {
    let termo = "1".repeat(51);
    let (_r, pedidos) = buscar(
        &termo,
        None,
        None,
        vec![ok(controle_com_menu()), ok(tela_de_pesquisa())],
    );
    assert_eq!(pedidos, vec![get(url_controle()), get(url_da_tela())]);
}
