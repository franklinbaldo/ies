//! RED/GREEN do fluxo de `ies documento buscar`: o mesmo orçamento de
//! `processo buscar` (GET + GET + POST; página N, mais um POST), com o POST
//! em documentos. Transporte injetável, telas sintéticas.
use super::RespostaDeDocumentos;
use super::tests_fixtures::{localizacao_de_documento, resultado_de_documentos};
use crate::colheita_do_controle::Colheita;
use crate::pesquisa_web::documentos::EmDocumentos;
use crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso;
use crate::pesquisa_web::fluxo::tests::{Pedido, Roteiro, controle_com_menu, cookie, get, ok};
use crate::pesquisa_web::fluxo::{BuscaRealizada, PedidoDeBusca, SessaoDaBusca, buscar_colhendo};
use crate::pesquisa_web::paginacao::ErroPaginacaoDaPesquisa;
use crate::pesquisa_web::resposta::FaixaDaPesquisa;
use crate::pesquisa_web::tests_fixtures::{
    ORIGEM, sem_resultado, tela_de_pesquisa, url_controle, url_da_tela, url_do_envio,
};
use crate::transporte::sessao::CookieDaSessao;

type Busca = Result<BuscaRealizada<RespostaDeDocumentos>, ErroBuscaDeProcesso>;

fn buscar(
    termo: &str,
    pagina: Option<u32>,
    respostas: Vec<(i32, String, Option<String>)>,
) -> (Busca, Vec<Pedido>) {
    let (_pasta, arquivo) = cookie();
    let url = url_controle();
    let sessao = SessaoDaBusca {
        url_do_controle: &url,
        origem: ORIGEM,
        cookie: &CookieDaSessao::ler(&arquivo),
        controle_do_relogin: None,
    };
    let pedido = PedidoDeBusca {
        termo,
        pagina,
        unidade: None,
    };
    let mut roteiro = Roteiro::novo(respostas);
    let colheita = Colheita::nenhuma();
    let r = buscar_colhendo::<EmDocumentos, _>(&sessao, &pedido, &colheita, &mut roteiro);
    (r, roteiro.pedidos)
}

#[test]
fn coleta_oferta_documental_com_chave_de_numero_tambem_na_pagina_seguinte() {
    use crate::acao_do_sei::AcaoDoSei;
    use crate::colheita_do_controle::tests as colheita_tests;
    use crate::indice_local::ChaveDoLink;

    let (_pasta, indice) = colheita_tests::indice();
    let origem = colheita_tests::instalacao();
    let cookie_valor = colheita_tests::COOKIE;
    let controle = colheita_tests::url_controle();
    let colheita = Colheita::do_cookie(&indice, &origem, cookie_valor, &controle);
    let (_pasta_cookie, arquivo_cookie) = cookie();
    let sessao = SessaoDaBusca {
        url_do_controle: &controle,
        origem: ORIGEM,
        cookie: &CookieDaSessao::ler(&arquivo_cookie),
        controle_do_relogin: None,
    };
    let pedido = PedidoDeBusca {
        termo: "00050",
        pagina: Some(2),
        unidade: None,
    };
    let mut roteiro = Roteiro::novo(vec![
        ok(controle_com_menu()),
        ok(tela_de_pesquisa()),
        ok(resultado_de_documentos("00050", 1, 10, "16")),
        ok(resultado_de_documentos("00050", 11, 16, "16")),
    ]);
    let busca =
        buscar_colhendo::<EmDocumentos, _>(&sessao, &pedido, &colheita, &mut roteiro).unwrap();
    assert_eq!(busca.requisicoes, 4);
    assert_eq!(roteiro.pedidos.len(), 4);
    let alvo = super::alvo_do_trabalho_documental("0005011");
    let geracao = colheita_tests::geracao();
    let link = indice
        .link(
            &origem,
            ChaveDoLink {
                geracao_sessao: &geracao,
                unidade: colheita_tests::UNIDADE_ID,
                acao: AcaoDoSei::ProcedimentoTrabalhar,
                alvo: &alvo,
            },
        )
        .unwrap();
    assert!(
        link.url()
            .contains("id_procedimento=2011&id_documento=3011")
    );
    let (processos, links) = indice.conteudo();
    assert!(
        processos.is_empty(),
        "a busca não promove identidade de processo"
    );
    let ofertas_documentais = links
        .iter()
        .filter(|link| link[3] == AcaoDoSei::ProcedimentoTrabalhar.como_na_url())
        .count();
    assert_eq!(ofertas_documentais, 16);
    assert!(!format!("{:?}", busca.resposta).contains("infra_hash"));
}

#[test]
fn recusa_oferta_documental_com_id_ou_contexto_divergente() {
    use crate::colheita_do_controle::tests as colheita_tests;

    let (_pasta, indice) = colheita_tests::indice();
    let origem = colheita_tests::instalacao();
    let controle = colheita_tests::url_controle();
    let colheita = Colheita::do_cookie(&indice, &origem, colheita_tests::COOKIE, &controle);
    let href = super::tests_fixtures::href_do_processo(1);
    let envio = crate::pesquisa_web::tests_fixtures::url_do_envio();

    colheita.colher_trabalho_documental(&envio, "0005001", "9999", &href);
    colheita.colher_trabalho_documental(
        &envio.replace("110000001", "110000002"),
        "0005001",
        "3001",
        &href,
    );
    colheita.colher_trabalho_documental(&envio, "", "3001", &href);

    assert!(indice.conteudo().1.is_empty());
}

/// O POST em documentos: `D`, as duas caixas servidas marcadas e o termo.
fn corpo(termo: &str, inicio: u64, com_botao: bool) -> String {
    let botao = if com_botao {
        "&sbmPesquisar=Pesquisar"
    } else {
        ""
    };
    format!(
        "hdnInfraTipoPagina=1{botao}&rdoPesquisarEm=D\
         &chkSinDocumentosGerados=S&chkSinDocumentosRecebidos=S\
         &selOrgaoPesquisa%5B%5D=0&hdnIdUnidade=&hdnIdAssunto=&hdnIdAssinante=&hdnIdContato=\
         &txtProtocoloPesquisa={termo}\
         &hdnIdUsuarioGerador1=&hdnIdUsuarioGerador2=&hdnIdUsuarioGerador3=&hdnInicio={inicio}"
    )
}

fn post(termo: &str, inicio: u64, com_botao: bool) -> Pedido {
    Pedido {
        metodo: "POST",
        url: url_do_envio(),
        corpo: Some(corpo(termo, inicio, com_botao)),
    }
}

fn tres(termo: &str) -> Vec<Pedido> {
    vec![
        get(url_controle()),
        get(url_da_tela()),
        post(termo, 0, true),
    ]
}

#[test]
fn numero_sei_exato_vira_documento_unico_em_tres_requisicoes() {
    let (r, pedidos) = buscar(
        "0005001",
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            (
                302,
                String::new(),
                Some(localizacao_de_documento("2001", "3001")),
            ),
        ],
    );
    let busca = r.unwrap();
    assert_eq!(busca.requisicoes, 3);
    assert!(matches!(
        busca.resposta,
        RespostaDeDocumentos::DocumentoUnico { ref documento, .. } if documento == "3001"
    ));
    assert_eq!(pedidos, tres("0005001"));
}

#[test]
fn redirecionamento_documental_so_colhe_oferta_para_termo_numerico() {
    use crate::colheita_do_controle::tests as colheita_tests;
    use crate::pesquisa_web::alvo::AlvoDaPesquisa;

    let (_pasta, indice) = colheita_tests::indice();
    let origem = colheita_tests::instalacao();
    let controle = colheita_tests::url_controle();
    let colheita = Colheita::do_cookie(&indice, &origem, colheita_tests::COOKIE, &controle);
    let (busca, _) = buscar(
        "0005001",
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            (
                302,
                String::new(),
                Some(localizacao_de_documento("2001", "3001")),
            ),
        ],
    );
    let resposta = busca.unwrap().resposta;
    let url = url_do_envio();

    EmDocumentos::colher(&resposta, &colheita, &url, "Ofício 0005001");
    assert!(indice.conteudo().1.is_empty());

    EmDocumentos::colher(&resposta, &colheita, &url, "0005001");
    let (processos, links) = indice.conteudo();
    assert!(processos.is_empty());
    assert_eq!(links.len(), 1);
    assert_eq!(links[0][4], "documento-numero:0005001");
}

#[test]
fn lista_e_sem_resultado_em_tres_requisicoes() {
    let (r, pedidos) = buscar(
        "00050",
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_de_documentos("00050", 1, 10, "27")),
        ],
    );
    let RespostaDeDocumentos::Lista(lista) = r.unwrap().resposta else {
        panic!("esperada lista");
    };
    assert_eq!((lista.total_declarado, lista.documentos.len()), (27, 10));
    assert_eq!(pedidos, tres("00050"));
    let (r, pedidos) = buscar(
        "00050",
        None,
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(sem_resultado("00050")),
        ],
    );
    assert_eq!(r.unwrap().resposta, RespostaDeDocumentos::SemResultado);
    assert_eq!(pedidos.len(), 3);
}

#[test]
fn pagina_3_envia_um_post_de_navegar_em_documentos() {
    let (r, pedidos) = buscar(
        "00050",
        Some(3),
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_de_documentos("00050", 1, 10, "27")),
            ok(resultado_de_documentos("00050", 21, 27, "27")),
        ],
    );
    let busca = r.unwrap();
    assert_eq!(busca.requisicoes, 4);
    let RespostaDeDocumentos::Lista(lista) = busca.resposta else {
        panic!("esperada lista");
    };
    assert_eq!(
        lista.faixa,
        FaixaDaPesquisa {
            inicio: 21,
            fim: 27
        }
    );
    let mut esperados = tres("00050");
    esperados.push(post("00050", 20, false));
    assert_eq!(pedidos, esperados);
}

/// Goiás 5.0.3 (`pesquisa-paginas-go`, passo 4): a página 2 "Exibindo 11 -
/// 20 de 27.338" com 1 registro; a conferência da faixa usa a barra.
#[test]
fn pagina_seguinte_com_linhas_ausentes_confere_a_faixa_da_barra() {
    let pagina_2 = resultado_de_documentos("00050", 11, 11, "27.338")
        .replace("Exibindo 11 - 11 de", "Exibindo 11 - 20 de");
    let (r, pedidos) = buscar(
        "00050",
        Some(2),
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_de_documentos("00050", 1, 10, "27.338")),
            ok(pagina_2),
        ],
    );
    let RespostaDeDocumentos::Lista(lista) = r.unwrap().resposta else {
        panic!("esperada lista");
    };
    assert_eq!(
        lista.faixa,
        FaixaDaPesquisa {
            inicio: 11,
            fim: 20
        }
    );
    assert_eq!(lista.documentos.len(), 1);
    assert_eq!(lista.linhas_ausentes_da_faixa, 9);
    assert_eq!(pedidos.len(), 4);
}

#[test]
fn pagina_fora_do_intervalo_e_recusada_antes_do_post_de_pagina() {
    let (r, pedidos) = buscar(
        "00050",
        Some(4),
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_de_documentos("00050", 1, 10, "27")),
        ],
    );
    assert_eq!(
        r.unwrap_err(),
        ErroBuscaDeProcesso::Paginacao(ErroPaginacaoDaPesquisa::PaginaForaDoIntervalo {
            solicitada: 4,
            paginas: 3
        })
    );
    assert_eq!(pedidos.len(), 3);
}

#[test]
fn documento_unico_tem_uma_pagina_so() {
    let (_r, pedidos) = buscar(
        "0005001",
        Some(2),
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            (
                302,
                String::new(),
                Some(localizacao_de_documento("2001", "3001")),
            ),
        ],
    );
    assert_eq!(pedidos.len(), 3);
}

#[test]
fn tela_sem_caixa_de_tipo_marcada_nao_envia_post() {
    let tela = tela_de_pesquisa().replace("value=\"S\" checked=\"checked\" />", "value=\"S\" />");
    let (_r, pedidos) = buscar("00050", None, vec![ok(controle_com_menu()), ok(tela)]);
    assert_eq!(pedidos.len(), 2);
}

/// Última página como na PEN3 5.0.4 (`pesquisa-paginas-pen3`, passo 9):
/// a barra diz "16 resultados" e o paginador marca a página 2.
fn ultima_pagina_com_barra_sem_faixa(selecionada: &str) -> String {
    resultado_de_documentos("00050", 11, 16, "16")
        .replace("Exibindo 11 - 16 de 16", "16 resultados")
        .replace(
            "pesquisaPaginaSelecionada\">2<",
            &format!("pesquisaPaginaSelecionada\">{selecionada}<"),
        )
}

#[test]
fn ultima_pagina_com_n_resultados_vale_a_faixa_pedida_se_o_paginador_marca_a_pagina() {
    let respostas = |ultima: String| {
        vec![
            ok(controle_com_menu()),
            ok(tela_de_pesquisa()),
            ok(resultado_de_documentos("00050", 1, 10, "16")),
            ok(ultima),
        ]
    };
    let (r, pedidos) = buscar(
        "00050",
        Some(2),
        respostas(ultima_pagina_com_barra_sem_faixa("2")),
    );
    let RespostaDeDocumentos::Lista(lista) = r.unwrap().resposta else {
        panic!("esperada lista");
    };
    assert_eq!(
        lista.faixa,
        FaixaDaPesquisa {
            inicio: 11,
            fim: 16
        }
    );
    assert_eq!(lista.documentos.len(), 6);
    assert_eq!(pedidos.len(), 4);
    let (_r, _) = buscar(
        "00050",
        Some(2),
        respostas(ultima_pagina_com_barra_sem_faixa("1")),
    );
}
