//! Contraste da página projetada com os destinos do POST original da UnB.
use crate::tela_html::HtmlServido;
use crate::unidade_lupa::{PaginaDaLupa, conferir_filtros_de_lista_integral, ler_pagina};
use iesei::banco_cassettes::{self, ControleResumido};
use iesei::grupos_envio::{self, Escopo};
use iesei::instalacao::Instalacao;
use iesei::lupa_unidades::{self, Unidade};
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use rusqlite::Connection;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};

fn pedir(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    metodo: &str,
    corpo: &str,
) -> String {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let mut cliente = TcpStream::connect(escuta.local_addr().unwrap()).unwrap();
    write!(
        cliente,
        "{metodo} /sei/controlador.php?acao=unidade_selecionar_envio_processo HTTP/1.1\r\nHost: sei.test\r\nContent-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    )
    .unwrap();
    cliente.shutdown(Shutdown::Write).unwrap();
    let (mut servidor, _) = escuta.accept().unwrap();
    anti_ies::atender_http(&mut servidor, Some((banco, instalacao, cenario))).unwrap();
    drop(servidor);
    let mut resposta = String::new();
    cliente.read_to_string(&mut resposta).unwrap();
    resposta
}

pub(super) fn conferir_projecao(original: &PaginaDaLupa) {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let unidade = UnidadeExibida::nova("Unidade de teste").unwrap();
    let cenario = "lupa-unb";
    let escopo = Escopo {
        instalacao: &instalacao,
        cenario,
        unidade: unidade.as_str(),
    };
    let tabela = || TabelaObservada::nova(Some(0), None, vec![]).unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        cenario,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: unidade.clone(),
            recebidos: tabela(),
            gerados: tabela(),
        },
    )
    .unwrap();
    grupos_envio::semear(&banco, escopo, &[]).unwrap();
    assert!(pedir(&banco, &instalacao, cenario, "GET", "").starts_with("HTTP/1.1 503 "));
    let unidades: Vec<_> = original
        .unidades
        .iter()
        .map(|u| Unidade {
            id: u.id.clone(),
            sigla: u.sigla.clone(),
            descricao: u.descricao.clone(),
            orgao: u.orgao.clone(),
        })
        .collect();
    lupa_unidades::semear(&banco, escopo, &unidades).unwrap();
    let alteracoes = banco.total_changes();
    let corpo = "selOrgaoUnidade=&txtSiglaUnidade=&txtDescricaoUnidade=&hdnInfraPaginaAtual=0";
    for (metodo, dados) in [("GET", ""), ("POST", corpo)] {
        let resposta = pedir(&banco, &instalacao, cenario, metodo, dados);
        assert!(resposta.starts_with("HTTP/1.1 200 "));
        let (_, pagina) = resposta.split_once("\r\n\r\n").unwrap();
        let html = HtmlServido::de_teste(pagina);
        conferir_filtros_de_lista_integral(&html).unwrap();
        let projetada = ler_pagina(&html).unwrap();
        assert_eq!(projetada.total, original.total);
        assert_eq!(projetada.pagina, original.pagina);
        assert_eq!(projetada.paginas, original.paginas);
        assert_eq!(projetada.unidades, original.unidades);
    }
    let filtro = corpo.replace("txtSiglaUnidade=", "txtSiglaUnidade=CDE");
    assert!(pedir(&banco, &instalacao, cenario, "POST", &filtro).starts_with("HTTP/1.1 400 "));
    assert_eq!(banco.total_changes(), alteracoes);
}
