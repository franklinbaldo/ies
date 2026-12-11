//! Cadastro e exclusão de grupos de contatos com a CLI real e o anti-IES.
#![cfg(unix)]
#[path = "aies_grupo_contato_cli/alteracao.rs"]
mod alteracao;
#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_grupo_contato_cli/criacao_incerta.rs"]
mod criacao_incerta;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
#[path = "aies_grupo_contato_cli/relogin.rs"]
mod relogin;

use anti_ies::atender_http;
use fixture_tls::{Pasta, identidade};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::grupo_contato::{self, Escopo, Grupo, Membro};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::process::Command;
use std::time::{Duration, Instant};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "grupo-contato-excluir-cli";
const UNIDADE: &str = "ATIVA";
const CONTROLE: &str = "procedimento_controlar";
const LISTAR: &str = "grupo_contato_listar";
const EXCLUIR: &str = "grupo_contato_excluir";
const CONSULTAR: &str = "grupo_contato_consultar";
const CADASTRAR: &str = "grupo_contato_cadastrar";
const LISTA: [(&str, &str); 2] = [("GET", CONTROLE), ("GET", LISTAR)];
const AUTOCOMPLETAR: &str = "desconhecida";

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

fn preparar(grupos: &[Grupo]) -> (Connection, Instalacao) {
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
    grupo_contato::semear(&mut banco, escopo(&origem, UNIDADE), grupos).unwrap();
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
    conferir_resultado(vizinho, false, falha_releitura);
}

#[test]
fn post_com_erro_e_catalogo_confirma_remocao_sem_anunciar_sucesso() {
    conferir_resultado(false, true, false);
}

#[test]
fn post_e_releitura_com_erro_preservam_causa_e_nao_repetem_escrita() {
    conferir_resultado(true, true, true);
}

fn conferir_resultado(vizinho: bool, falha_post: bool, falha_releitura: bool) {
    let mut grupos = vec![grupo("007")];
    if vizinho {
        grupos.push(grupo("7"));
    }
    let roteiro = LISTA
        .into_iter()
        .chain(LISTA)
        .chain([("POST", EXCLUIR)])
        .chain([("GET", LISTAR)])
        .chain(
            (!falha_releitura && !falha_post)
                .then_some(
                    LISTA
                        .into_iter()
                        .chain(vizinho.then_some(("GET", CONSULTAR))),
                )
                .into_iter()
                .flatten(),
        )
        .collect();
    verificar_bancada(
        grupos,
        roteiro,
        false,
        [
            falha_post.then_some((4, 503, "")),
            falha_releitura.then_some((5, 502, "")),
        ]
        .into_iter()
        .flatten()
        .collect(),
        |acao, corpo| {
            assert_eq!(acao, EXCLUIR);
            assert!(corpo.contains("&hdnInfraItemId=007&"));
            assert!(corpo.ends_with("&hdnInfraItensSelecionados=&hdnInfraSelecoes=Infra"));
        },
        move |banco, ativo| {
            assert_eq!(grupo_contato::obter(banco, ativo, "007").unwrap(), None);
            assert_eq!(
                grupo_contato::obter(banco, ativo, "7").unwrap(),
                vizinho.then(|| grupo("7"))
            );
            assert_eq!(
                grupo_contato::listar(banco, ativo).unwrap().unwrap().len(),
                usize::from(vizinho)
            );
            let total: i64 = banco
                .query_row("SELECT count(*) FROM sim_grupo_contato_membro", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(total, i64::from(vizinho) + 1);
        },
        |executar| {
            assert_eq!(
                executar(&["grupo-contato", "excluir", "007"], true),
                json!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo fictício", "confirmado":false, "requisicoes":2})
            );
            let resultado = executar(
                &["grupo-contato", "excluir", "007", "--confirmar"],
                !falha_post && !falha_releitura,
            );
            if falha_post || falha_releitura {
                let erro = resultado.as_str().unwrap();
                assert!(erro.contains("Exclusão do grupo de contatos não confirmada"));
                assert!(erro.contains("Consulte o catálogo antes de repetir"));
                if falha_post {
                    assert!(erro.contains("503"), "causa original do POST: {erro}");
                    if falha_releitura {
                        assert!(
                            erro.contains("Releitura: inconclusiva (") && erro.contains("502"),
                            "{erro}"
                        );
                    } else {
                        assert!(
                            erro.contains("Releitura: estado solicitado observado"),
                            "{erro}"
                        );
                    }
                }
            } else {
                assert_eq!(
                    resultado,
                    json!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo fictício", "confirmado":true, "requisicoes":4})
                );
            }
            if vizinho && !falha_releitura && !falha_post {
                let detalhe = executar(&["grupo-contato", "obter", "7"], true);
                assert_eq!(detalhe["id"], "7");
                assert_eq!(
                    detalhe["contatos"],
                    json!([{"id":"09","nome":"Contato fictício"}])
                );
            } else if !falha_releitura && !falha_post {
                let lista = executar(&["unidade", "listar-grupos-contatos"], true);
                assert_eq!(
                    lista,
                    json!({
                        "unidade": UNIDADE,
                        "origem": "web",
                        "total_declarado": 0,
                        "total_observado": 0,
                        "faixa_observada": null,
                        "grupos": [],
                        "requisicoes": 2
                    })
                );
            }
        },
    );
}

#[test]
fn cadastra_rele_membro_e_nao_reutiliza_id_de_grupo_excluido() {
    let previa = LISTA
        .into_iter()
        .chain([("GET", CADASTRAR), ("POST", AUTOCOMPLETAR)]);
    let confirmacao = previa
        .clone()
        .chain([("POST", CADASTRAR)])
        .chain([("GET", LISTAR)])
        .chain([("GET", CONSULTAR)]);
    let exclusao = LISTA
        .into_iter()
        .chain([("POST", EXCLUIR), ("GET", LISTAR)]);
    let roteiro = previa
        .chain(confirmacao.clone())
        .chain(exclusao)
        .chain(confirmacao)
        .collect();
    verificar_bancada(
        vec![],
        roteiro,
        false,
        vec![],
        |acao, corpo| match acao {
            AUTOCOMPLETAR => {
                assert!(corpo.contains("acao_ajax=contato_auto_completar_contexto_RI1225&"));
                assert!(corpo.ends_with("palavras_pesquisa=Entidade+distinta"));
            }
            CADASTRAR => assert!(corpo.ends_with("&hdnContatos=020%C2%B1Entidade+distinta")),
            EXCLUIR => assert!(corpo.contains("&hdnInfraItemId=1&")),
            _ => panic!("POST inesperado"),
        },
        |banco, ativo| {
            assert_eq!(grupo_contato::obter(banco, ativo, "1").unwrap(), None);
            let esperado = Grupo {
                id: "2".into(),
                nome: "Revisão & Jurídico".into(),
                descricao: "Descrição".into(),
                membros: vec![Membro {
                    id: "020".into(),
                    nome: "Entidade distinta".into(),
                }],
            };
            assert_eq!(
                grupo_contato::obter(banco, ativo, "2").unwrap(),
                Some(esperado)
            );
            assert_eq!(
                grupo_contato::listar(banco, ativo).unwrap().unwrap().len(),
                1
            );
        },
        |executar| {
            let args = [
                "grupo-contato",
                "criar",
                "--nome",
                "Revisão & Jurídico",
                "--descricao",
                "Descrição",
                "--contato",
                "Entidade distinta",
            ];
            let previa = executar(&args, true);
            assert_eq!(previa["requisicoes"], 4);
            assert_eq!(previa["confirmado"], false);
            assert!(previa["id_grupo"].is_null());
            let mut confirmar = args.to_vec();
            confirmar.push("--confirmar");
            let primeiro = executar(&confirmar, true);
            assert_eq!(primeiro["id_grupo"], "1");
            assert_eq!(primeiro["requisicoes"], 7);
            assert_eq!(
                primeiro["contato"],
                json!({"id":"020", "nome":"Entidade distinta"})
            );
            assert_eq!(
                executar(&["grupo-contato", "excluir", "1", "--confirmar"], true)["confirmado"],
                true
            );
            let segundo = executar(&confirmar, true);
            assert_eq!(segundo["id_grupo"], "2");
            assert_eq!(segundo["confirmado"], true);
        },
    );
}

fn verificar_bancada(
    grupos: Vec<Grupo>,
    roteiro: Vec<(&'static str, &'static str)>,
    reusar_indice: bool,
    respostas_substitutas: Vec<(usize, u16, &'static str)>,
    conferir_post: impl Fn(&str, &str) + Send + 'static,
    conferir_estado: impl FnOnce(&Connection, Escopo<'_>) + Send + 'static,
    cli: impl FnOnce(&dyn Fn(&[&str], bool) -> Value),
) {
    let pasta = Pasta::nova();
    fs::set_permissions(&pasta.0, fs::Permissions::from_mode(0o700)).unwrap();
    let (cert, identidade) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado("controle", &format!(
        "{ORIGEM}/controlador.php?acao={CONTROLE}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
        "a".repeat(64)
    ));
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let quantidade = roteiro.len();
    let antes_da_escrita = roteiro
        .iter()
        .position(|&(metodo, acao)| metodo == "POST" && acao != AUTOCOMPLETAR)
        .unwrap();
    let backend = TcpListener::bind("127.0.0.1:0").unwrap();
    let destino = backend.local_addr().unwrap();
    backend.set_nonblocking(true).unwrap();
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy_url = format!("http://{}", proxy.local_addr().unwrap());
    proxy.set_nonblocking(true).unwrap();
    let servidor = std::thread::spawn(move || {
        let (banco, origem) = preparar(&grupos);
        let mudancas = banco.total_changes();
        for i in 0..quantidade {
            atender_http(&mut aceitar(&backend), Some((&banco, &origem, CENARIO))).unwrap();
            if i < antes_da_escrita {
                assert_eq!(banco.total_changes(), mudancas);
            }
        }
        assert_eq!(
            grupo_contato::obter(&banco, escopo(&origem, "OUTRA"), "007").unwrap(),
            Some(grupo("007"))
        );
        conferir_estado(&banco, escopo(&origem, UNIDADE));
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for (i, esperado) in roteiro.into_iter().enumerate() {
            let mut tcp = aceitar(&proxy);
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), esperado);
            if metodo == "POST" {
                let corpo = std::str::from_utf8(&pedido).unwrap();
                conferir_post(&acao, corpo);
            }
            let mut cliente = TcpStream::connect(destino).unwrap();
            cliente.write_all(&pedido).unwrap();
            cliente.shutdown(Shutdown::Write).unwrap();
            if let Some(&(_, status, corpo)) = respostas_substitutas
                .iter()
                .find(|&&(posicao, _, _)| posicao == i)
            {
                std::io::copy(&mut cliente, &mut std::io::sink()).unwrap();
                write!(
                    canal,
                    "HTTP/1.1 {status} Synthetic\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                )
                .unwrap();
            } else {
                std::io::copy(&mut cliente, &mut canal).unwrap();
            }
            canal.flush().unwrap();
        }
    });
    let executar = |args: &[&str], espera_sucesso: bool| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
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
            .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
            .env_remove("IES_SEM_INDICE");
        if !reusar_indice {
            comando.env("IES_SEM_INDICE", "1");
        }
        let saida = comando.output().unwrap();
        assert!(
            saida.status.success() == espera_sucesso,
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if espera_sucesso {
            serde_json::from_slice::<Value>(&saida.stdout).unwrap()
        } else {
            assert!(saida.stdout.is_empty());
            Value::String(String::from_utf8(saida.stderr).unwrap())
        }
    };
    cli(&executar);
    tunel.join().unwrap();
    servidor.join().unwrap();
}
