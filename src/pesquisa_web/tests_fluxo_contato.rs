//! Contrato sintético: resolução, busca e paginação no fluxo real.
use super::tests::{Pedido, Roteiro, controle_com_menu, cookie, ok};
use super::*;
use crate::pesquisa_web::tests_fixtures::{
    CONTEXTO, ORIGEM, hash, numero, resultado, sem_resultado, tela_de_pesquisa, url_controle,
};

fn com_contato(html: &str, id: &str, rotulo: &str, pagina: bool) -> String {
    let oculto = r#"name="hdnIdContato" value="""#;
    assert_eq!(html.matches(oculto).count(), 1);
    let marcado = if pagina { "" } else { " checked" };
    let controles = format!(
        "<input type='text' name='txtContato' value='{rotulo}' maxlength='100'>\
         <input type='checkbox' name='chkSinInteressado' value='S' checked>\
         <input type='checkbox' name='chkSinRemetente' value='S'{marcado}>\
         <input type='checkbox' name='chkSinDestinatario' value='S'{marcado}>"
    );
    let script = format!(
        "<script>\nobjAutoCompletarContato = new infraAjaxAutoCompletar('hdnIdContato','txtContato','controlador_ajax.php?acao_ajax=contato_auto_completar_pesquisa&{CONTEXTO}&infra_hash={}');\n</script>",
        hash('7')
    );
    html.replace(oculto, &format!("name=\"hdnIdContato\" value=\"{id}\""))
        .replace(
            "<div id=\"conteudo\">",
            &format!("{controles}<div id=\"conteudo\">"),
        )
        .replace("</head>", &format!("{script}</head>"))
}

fn executar(
    xml: &str,
    mime: &'static str,
    respostas: Vec<(i32, String, Option<String>)>,
    pagina: Option<u32>,
) -> (Result<BuscaRealizada, ErroBuscaDeProcesso>, Vec<Pedido>) {
    let (_pasta, arquivo) = cookie();
    let url = url_controle();
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: ORIGEM,
        cookie: &CookieDaSessao::ler(&arquivo),
        controle_do_relogin: None,
    };
    let pedido = PedidoDeBusca {
        termo: "",
        pagina,
        unidade: None,
    };
    let filtros = FiltrosDaPesquisa {
        contato_pedido: Some("Pessoa A"),
        ..Default::default()
    };
    let mut roteiro = vec![
        ok(controle_com_menu()),
        ok(com_contato(&tela_de_pesquisa(), "", "", false)),
        ok(xml.to_owned()),
    ];
    roteiro.extend(respostas);
    let mut transporte = Roteiro::novo(roteiro).com_mime_ajax(mime);
    let busca = buscar_colhendo_filtrado::<EmProcessos, _>(
        &sessao,
        &pedido,
        filtros,
        &Colheita::nenhuma(),
        &mut transporte,
    );
    (busca, transporte.pedidos)
}

const MIME: &str = "text/xml; charset=iso-8859-1";
const UM: &str = "<itens><item id='007' descricao='Pessoa A'/></itens>";

#[test]
fn contato_resolvido_uma_vez_preservado_ate_a_segunda_pagina() {
    let (busca, pedidos) = executar(
        UM,
        MIME,
        vec![
            ok(com_contato(
                &resultado("", 1, 10, "20"),
                "007",
                "Pessoa A",
                true,
            )),
            ok(com_contato(
                &resultado("", 11, 20, "20"),
                "007",
                "Pessoa A",
                true,
            )),
        ],
        Some(2),
    );
    let busca = busca.unwrap();
    assert_eq!(busca.requisicoes, 5);
    assert_eq!(
        busca.contato_resolvido,
        Some(("007".into(), "Pessoa A".into()))
    );
    let RespostaDaPesquisa::Lista(lista) = busca.resposta else {
        panic!("esperada lista")
    };
    let observados: Vec<_> = lista.processos.iter().map(|p| p.numero.as_str()).collect();
    let esperados: Vec<_> = (11..=20).map(numero).collect();
    assert_eq!(
        observados,
        esperados.iter().map(String::as_str).collect::<Vec<_>>()
    );
    assert_eq!(pedidos.len(), 5);
    assert!(
        pedidos[2]
            .url
            .contains("acao_ajax=contato_auto_completar_pesquisa")
    );
    assert_eq!(
        pedidos[2].corpo.as_deref(),
        Some("palavras_pesquisa=Pessoa+A")
    );
    for post in &pedidos[3..] {
        let corpo = post.corpo.as_deref().unwrap();
        for par in [
            "hdnIdContato=007",
            "txtContato=Pessoa+A",
            "chkSinInteressado=S",
        ] {
            assert_eq!(corpo.split('&').filter(|p| *p == par).count(), 1);
        }
        assert!(!corpo.contains("chkSinRemetente="));
        assert!(!corpo.contains("chkSinDestinatario="));
    }
    assert!(
        pedidos[4]
            .corpo
            .as_deref()
            .unwrap()
            .split('&')
            .any(|p| p == "hdnInicio=10")
    );
}

#[test]
fn zero_sugestoes_ambiguidade_e_resposta_invalida_param_antes_da_pesquisa() {
    for (xml, mime, erro) in [
        ("<itens/>", MIME, ErroBuscaDeProcesso::ContatoNaoOferecido),
        (
            "<itens><item id='007' descricao='Pessoa A'/><item id='7' descricao='Pessoa A'/></itens>",
            MIME,
            ErroBuscaDeProcesso::ContatoAmbiguo,
        ),
        (
            "<html/>",
            "text/html",
            ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida,
        ),
        (
            "<erro><itens><item id='007' descricao='Pessoa A'/></itens></erro>",
            MIME,
            ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida,
        ),
        (
            "<erro><itens/></erro>",
            MIME,
            ErroBuscaDeProcesso::ContatoRespostaNaoReconhecida,
        ),
    ] {
        let (busca, pedidos) = executar(xml, mime, vec![], None);
        assert_eq!(busca.unwrap_err(), erro);
        assert_eq!(pedidos.len(), 3);
        assert!(pedidos[2].url.contains("acao_ajax="));
    }
}

#[test]
fn zero_observado_e_eco_divergente_sao_distintos() {
    let (busca, pedidos) = executar(
        UM,
        MIME,
        vec![ok(com_contato(&sem_resultado(""), "007", "Pessoa A", true))],
        None,
    );
    let busca = busca.unwrap();
    assert_eq!(busca.resposta, RespostaDaPesquisa::SemResultado);
    assert_eq!(busca.requisicoes, 4);
    assert_eq!(pedidos.len(), 4);
    let (busca, pedidos) = executar(
        UM,
        MIME,
        vec![ok(com_contato(
            &resultado("", 1, 10, "20"),
            "7",
            "Pessoa A",
            true,
        ))],
        Some(2),
    );
    assert_eq!(
        busca.unwrap_err(),
        ErroBuscaDeProcesso::ContatoEcoDivergente
    );
    assert_eq!(pedidos.len(), 4);
    let (busca, pedidos) = executar(
        UM,
        MIME,
        vec![
            ok(com_contato(
                &resultado("", 1, 10, "20"),
                "007",
                "Pessoa A",
                true,
            )),
            ok(com_contato(
                &resultado("", 11, 20, "20"),
                "7",
                "Pessoa A",
                true,
            )),
        ],
        Some(2),
    );
    assert_eq!(
        busca.unwrap_err(),
        ErroBuscaDeProcesso::ContatoEcoDivergente
    );
    assert_eq!(pedidos.len(), 5);
}

#[test]
fn contato_redirecionado_sem_eco_nao_publica_processo_unico() {
    let (busca, pedidos) = executar(
        UM,
        MIME,
        vec![(
            302,
            String::new(),
            Some(crate::pesquisa_web::tests_fixtures::localizacao("4321")),
        )],
        None,
    );
    assert_eq!(
        busca.unwrap_err(),
        ErroBuscaDeProcesso::ContatoEcoDivergente
    );
    assert_eq!(pedidos.len(), 4);
}
