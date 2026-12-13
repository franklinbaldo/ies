//! Rede da bancada: aceite loopback não bloqueante e leitura de um pedido HTTP.
use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

pub(super) fn aceitar(escuta: &TcpListener, parar: &AtomicBool) -> Option<TcpStream> {
    loop {
        match escuta.accept() {
            Ok((conexao, endereco)) => {
                assert!(endereco.ip().is_loopback());
                conexao
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                conexao
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                return Some(conexao);
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                if parar.load(Ordering::SeqCst) {
                    return None;
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(erro) => panic!("aceitar: {erro}"),
        }
    }
}

pub(super) fn ler_pedido(canal: &mut impl Read) -> (Vec<u8>, String) {
    let mut cabecalho = Vec::new();
    let mut byte = [0];
    while !cabecalho.ends_with(b"\r\n\r\n") {
        assert!(cabecalho.len() < 16_384);
        canal.read_exact(&mut byte).unwrap();
        cabecalho.push(byte[0]);
    }
    let texto = std::str::from_utf8(&cabecalho).unwrap();
    let primeira = texto.lines().next().unwrap();
    let metodo = primeira.split_whitespace().next().unwrap();
    let acao = primeira
        .split_once('?')
        .and_then(|(_, q)| q.split('&').find_map(|p| p.strip_prefix("acao=")))
        .unwrap_or("sem_acao");
    let tamanho = texto
        .lines()
        .find_map(|linha| {
            let (chave, valor) = linha.split_once(':')?;
            chave
                .eq_ignore_ascii_case("Content-Length")
                .then(|| valor.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    assert!(tamanho < 65_536);
    let mut corpo = vec![0; tamanho];
    canal.read_exact(&mut corpo).unwrap();
    if metodo == "POST" && acao == "grupo_acompanhamento_cadastrar" {
        assert!(
            [
                &b"hdnInfraTipoPagina=1&sbmCadastrarGrupoAcompanhamento=Salvar&txtNome=Triagem+%26+balc%C3%A3o&hdnIdGrupoAcompanhamento="[..],
                &b"hdnInfraTipoPagina=1&sbmCadastrarGrupoAcompanhamento=Salvar&txtNome=Triagem&hdnIdGrupoAcompanhamento="[..],
            ]
            .contains(&corpo.as_slice()),
            "body inesperado para o nome solicitado"
        );
    }
    if metodo == "POST" && acao == "grupo_acompanhamento_alterar" {
        assert!(
            [
                &b"hdnInfraTipoPagina=1&sbmAlterarGrupoAcompanhamento=Salvar&txtNome=Triagem+%26+balc%C3%A3o&hdnIdGrupoAcompanhamento=19"[..],
                &b"hdnInfraTipoPagina=1&sbmAlterarGrupoAcompanhamento=Salvar&txtNome=Triagem&hdnIdGrupoAcompanhamento=20"[..],
            ]
            .contains(&corpo.as_slice()),
            "body inesperado para o nome ou grupo solicitado"
        );
    }
    if metodo == "POST" && acao == "grupo_acompanhamento_excluir" {
        let corpo = std::str::from_utf8(&corpo).unwrap();
        let (contador, selecao) = corpo.split_once('&').unwrap();
        assert!(matches!(
            contador,
            "hdnInfraNroItens=1" | "hdnInfraNroItens=2"
        ));
        assert_eq!(
            selecao,
            "hdnInfraTipoPagina=1&hdnInfraItemId=20&hdnInfraItensSelecionados="
        );
    }
    let evento = if metodo == "POST" && acao == "acompanhamento_listar" {
        let pares = std::str::from_utf8(&corpo).unwrap();
        let grupo = pares
            .split('&')
            .find_map(|par| par.strip_prefix("selGrupoAcompanhamento="))
            .unwrap();
        assert!(
            pares
                .split('&')
                .any(|par| par == "txtPalavrasPesquisaAcompanhamento=")
        );
        let indice = pares
            .split('&')
            .find_map(|par| par.strip_prefix("hdnInfraPaginaAtual="))
            .unwrap();
        if grupo.is_empty() {
            format!("{metodo} {acao} {indice}")
        } else {
            format!("{metodo} {acao} {indice} grupo={grupo}")
        }
    } else {
        format!("{metodo} {acao}")
    };
    cabecalho.extend(corpo);
    (cabecalho, evento)
}
