//! Exclusão de grupo de contatos com a CLI real e anti-IES no mesmo SQLite.
#![cfg(unix)]
#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

use anti_ies::atender_http;
use fixture_tls::{Pasta, identidade};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::grupo_contato::{self, Escopo, Grupo, Membro};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::io::Write;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "grupo-contato-excluir-cli";
const UNIDADE: &str = "ATIVA";
const CONTROLE: &str = "procedimento_controlar";
const LISTAR: &str = "grupo_contato_listar";
const EXCLUIR: &str = "grupo_contato_excluir";
const CONSULTAR: &str = "grupo_contato_consultar";

fn escopo<'a>(instalacao: &'a Instalacao, unidade: &'a str) -> Escopo<'a> {
    Escopo {
        instalacao,
        cenario: CENARIO,
        unidade,
    }
}

fn grupo(id: &str) -> Grupo {
    Grupo {
        id: id.into(),
        nome: "Grupo fictício".into(),
        descricao: "Descrição".into(),
        membros: vec![Membro {
            id: "09".into(),
            nome: "Contato fictício".into(),
        }],
    }
}

fn preparar(vizinho: bool) -> (Connection, Instalacao) {
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova(UNIDADE).unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    let mut grupos = vec![grupo("007")];
    if vizinho {
        grupos.push(grupo("7"));
    }
    grupo_contato::semear(&mut banco, escopo(&origem, UNIDADE), &grupos).unwrap();
    grupo_contato::semear(&mut banco, escopo(&origem, "OUTRA"), &[grupo("007")]).unwrap();
    (banco, origem)
}

fn aceitar(listener: &TcpListener) -> TcpStream {
    let limite = Instant::now() + Duration::from_secs(10);
    loop {
        match listener.accept() {
            Ok((fluxo, _)) => {
                fluxo
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                return fluxo;
            }
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < limite, "requisição esperada não recebida");
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(erro) => panic!("{erro}"),
        }
    }
}

#[test]
fn exclui_grupo_lexical_e_preserva_contatos_do_vizinho_e_outra_unidade() {
    conferir(true, false);
}

#[test]
fn exclui_ultimo_grupo_de_contatos_e_confirma_formulario_vazio() {
    conferir(false, false);
}

#[test]
fn exclusao_gravada_sem_releitura_nao_anuncia_sucesso_nem_repete_post() {
    conferir(true, true);
}

fn conferir(vizinho: bool, falha_releitura: bool) {
    let pasta = Pasta::nova();
    let (cert, identidade) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado("controle", &format!(
        "{ORIGEM}/controlador.php?acao={CONTROLE}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "a".repeat(64)
    ));
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let lista = [("GET", CONTROLE), ("GET", LISTAR)];
    let roteiro = lista
        .into_iter()
        .chain(lista)
        .chain([("POST", EXCLUIR)])
        .chain(lista)
        .chain(
            (vizinho && !falha_releitura)
                .then_some([("GET", CONTROLE), ("GET", LISTAR), ("GET", CONSULTAR)])
                .into_iter()
                .flatten(),
        );
    let quantidade = roteiro.clone().count();
    let backend = TcpListener::bind("127.0.0.1:0").unwrap();
    let destino = backend.local_addr().unwrap();
    backend.set_nonblocking(true).unwrap();
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy_url = format!("http://{}", proxy.local_addr().unwrap());
    proxy.set_nonblocking(true).unwrap();
    let servidor = std::thread::spawn(move || {
        let (banco, origem) = preparar(vizinho);
        let mudancas = banco.total_changes();
        for i in 0..quantidade {
            atender_http(&mut aceitar(&backend), Some((&banco, &origem, CENARIO))).unwrap();
            if i < 4 {
                assert_eq!(banco.total_changes(), mudancas);
            }
        }
        let ativo = escopo(&origem, UNIDADE);
        let outro = escopo(&origem, "OUTRA");
        assert_eq!(grupo_contato::obter(&banco, ativo, "007").unwrap(), None);
        assert_eq!(
            grupo_contato::obter(&banco, ativo, "7").unwrap(),
            vizinho.then(|| grupo("7"))
        );
        assert_eq!(
            grupo_contato::obter(&banco, outro, "007").unwrap(),
            Some(grupo("007"))
        );
        assert_eq!(
            grupo_contato::listar(&banco, ativo).unwrap().unwrap().len(),
            usize::from(vizinho)
        );
        let total: i64 = banco
            .query_row("SELECT count(*) FROM sim_grupo_contato_membro", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(total, i64::from(vizinho) + 1);
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for (i, esperado) in roteiro.enumerate() {
            let mut tcp = aceitar(&proxy);
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), esperado);
            if metodo == "POST" {
                let corpo = std::str::from_utf8(&pedido).unwrap();
                assert!(corpo.contains("&hdnInfraItemId=007&"));
                assert!(corpo.ends_with("&hdnInfraItensSelecionados=&hdnInfraSelecoes=Infra"));
            }
            let mut cliente = TcpStream::connect(destino).unwrap();
            cliente.write_all(&pedido).unwrap();
            cliente.shutdown(Shutdown::Write).unwrap();
            if falha_releitura && i == 6 {
                // O POST anterior já alterou o SQLite. Só a releitura falha.
                let mut resposta = Vec::new();
                std::io::Read::read_to_end(&mut cliente, &mut resposta).unwrap();
                canal
                    .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .unwrap();
            } else {
                std::io::copy(&mut cliente, &mut canal).unwrap();
            }
            canal.flush().unwrap();
        }
    });
    let executar = |args: &[&str], espera_sucesso: bool| {
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .current_dir(&pasta.0)
            .args(["--json", "--unidade", UNIDADE])
            .args(args)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_URL_CONTROLE_FILE", &url)
            .env("IES_COOKIE_FILE", &cookie)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", &proxy_url)
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap();
        assert!(
            saida.status.success() == espera_sucesso,
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if espera_sucesso {
            serde_json::from_slice::<Value>(&saida.stdout).unwrap()
        } else {
            assert!(saida.stdout.is_empty());
            let erro = String::from_utf8_lossy(&saida.stderr);
            assert!(
                erro.contains("Exclusão do grupo de contatos não confirmada"),
                "{erro}"
            );
            assert!(
                erro.contains("Consulte o catálogo antes de repetir"),
                "{erro}"
            );
            Value::Null
        }
    };
    assert_eq!(
        executar(&["grupo-contato", "excluir", "007"], true),
        json!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo fictício", "confirmado":false, "requisicoes":2})
    );
    let resultado = executar(
        &["grupo-contato", "excluir", "007", "--confirmar"],
        !falha_releitura,
    );
    if falha_releitura {
        assert_eq!(resultado, Value::Null);
    } else {
        assert_eq!(
            resultado,
            json!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo fictício", "confirmado":true, "requisicoes":5})
        );
    }
    if vizinho && !falha_releitura {
        let detalhe = executar(&["grupo-contato", "obter", "7"], true);
        assert_eq!(detalhe["id"], "7");
        assert_eq!(
            detalhe["contatos"],
            json!([{"id":"09","nome":"Contato fictício"}])
        );
    }
    tunel.join().unwrap();
    servidor.join().unwrap();
}
