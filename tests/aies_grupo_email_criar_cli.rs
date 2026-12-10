//! A CLI real grava e relê grupos de e-mail pelo anti-IES com SQLite.
#![cfg(unix)]
#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;

use anti_ies::atender_http;
use fixture_tls::{Pasta, identidade};
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use native_tls::TlsAcceptor;
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::io::Write;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::process::Command;
use std::time::{Duration, Instant};

const ORIGEM: &str = "https://sei.test/sei";
const CENARIO: &str = "grupo-email-criar-cli";
const CONTROLE: &str = "procedimento_controlar";
const LISTAR: &str = "grupo_email_listar";
const EXCLUIR: &str = "grupo_email_excluir";
const ALTERAR: &str = "grupo_email_alterar";
const CADASTRAR: &str = "grupo_email_cadastrar";
const CONSULTAR: &str = "grupo_email_consultar";

fn preparar() -> (Connection, Instalacao) {
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    banco.execute(
        "INSERT INTO sim_grupo_email_catalogo (origem, cenario, unidade) VALUES (?1,?2,'TESTE')",
        params![ORIGEM, CENARIO],
    ).unwrap();
    (banco, origem)
}

fn aceitar(escuta: &TcpListener) -> TcpStream {
    let limite = Instant::now() + Duration::from_secs(10);
    loop {
        match escuta.accept() {
            Ok((canal, _)) => {
                canal.set_nonblocking(false).unwrap();
                canal
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                return canal;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    Instant::now() < limite,
                    "requisição não recebida na bancada"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("{e}"),
        }
    }
}

#[test]
fn cli_cria_grupo_email_preserva_membros_e_rele_por_id() {
    exercitar(false, false, false);
    exercitar(false, false, true);
}

#[test]
fn cli_altera_grupo_email_preservando_o_id_e_substituindo_membros() {
    exercitar(true, false, false);
    exercitar(true, false, true);
}

#[test]
fn cli_exclui_grupo_email_e_remove_os_membros_da_bancada() {
    exercitar(false, true, false);
    exercitar(false, true, true);
}

fn exercitar(alterar: bool, excluir: bool, reusar: bool) {
    let pasta = Pasta::nova();
    let (cert, identidade) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let url = pasta.privado(
        "controle",
        &format!(
            "{ORIGEM}/controlador.php?acao={CONTROLE}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = proxy.local_addr().unwrap();
    proxy.set_nonblocking(true).unwrap();
    let backend = TcpListener::bind("127.0.0.1:0").unwrap();
    let escuta = backend.try_clone().unwrap();
    escuta.set_nonblocking(true).unwrap();
    const LISTA_FRIA: [(&str, &str); 2] = [("GET", CONTROLE), ("GET", LISTAR)];
    let lista = || LISTA_FRIA[usize::from(reusar)..].iter().copied();
    let lista_antes_de_obter = || LISTA_FRIA.iter().copied().filter(move |_| !reusar);
    let roteiro = reusar
        .then_some(LISTA_FRIA)
        .into_iter()
        .flatten()
        .chain(lista())
        .chain([("GET", CADASTRAR)])
        .chain(lista())
        .chain(lista())
        .chain([
            ("GET", CADASTRAR),
            ("POST", CADASTRAR),
            ("GET", LISTAR),
            ("GET", CONSULTAR),
        ])
        .chain(lista())
        .chain(lista_antes_de_obter())
        .chain([("GET", CONSULTAR)]);
    let roteiro_alteracao = lista()
        .chain([("GET", ALTERAR)])
        .chain(lista_antes_de_obter())
        .chain([("GET", CONSULTAR)])
        .chain(lista())
        .chain([
            ("GET", ALTERAR),
            ("POST", ALTERAR),
            ("GET", LISTAR),
            ("GET", CONSULTAR),
        ])
        .chain(lista_antes_de_obter())
        .chain([("GET", CONSULTAR)]);
    let roteiro = roteiro.chain(alterar.then_some(roteiro_alteracao).into_iter().flatten());
    let roteiro_exclusao = lista()
        .chain(lista_antes_de_obter())
        .chain([("GET", CONSULTAR)])
        .chain(lista())
        .chain([("POST", EXCLUIR), ("GET", LISTAR)])
        .chain(lista())
        .chain(lista());
    let roteiro = roteiro.chain(excluir.then_some(roteiro_exclusao).into_iter().flatten());
    let total = roteiro.clone().count();
    let servidor = std::thread::spawn(move || {
        let (banco, instalacao) = preparar();
        for _ in 0..total {
            atender_http(&mut aceitar(&escuta), Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let grupos: i64 = banco
            .query_row("SELECT count(*) FROM sim_grupo_email", [], |r| r.get(0))
            .unwrap();
        let mut stmt = banco
            .prepare("SELECT email, descricao FROM sim_grupo_email_membro ORDER BY posicao")
            .unwrap();
        let membros = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        (grupos, membros)
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for esperado in roteiro {
            let mut tcp = aceitar(&proxy);
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), esperado);
            let mut destino = TcpStream::connect(backend.local_addr().unwrap()).unwrap();
            destino.write_all(&pedido).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            std::io::copy(&mut destino, &mut canal).unwrap();
            canal.flush().unwrap();
        }
    });
    let invocar = |args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .current_dir(&pasta.0)
            .args(args)
            .args(["--json", "--unidade", "TESTE"])
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_URL_CONTROLE_FILE", &url)
            .env("IES_COOKIE_FILE", &cookie)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://{endereco}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env("IES_INDICE_FILE", pasta.0.join("indice/ies.sqlite3"))
            .env_remove("IES_SEM_INDICE");
        if !reusar {
            comando.env("IES_SEM_INDICE", "1");
        }
        comando.output().unwrap()
    };
    let executar = |args: &[&str]| {
        let saida = invocar(args);
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<Value>(&saida.stdout).unwrap()
    };
    if reusar {
        let aquecimento = executar(&["unidade", "listar-grupos-email"]);
        assert_eq!(aquecimento["requisicoes"], 2);
    }
    let mut args = vec![
        "grupo-email",
        "criar",
        "--nome",
        "Grupo de ensaio",
        "--descricao",
        "Contato da unidade",
        "--membro",
        "um@example.test=Primeiro",
        "--membro",
        "dois@example.test=Segundo",
    ];
    let previa = executar(&args);
    assert!(previa.get("id").is_none());
    assert_eq!(previa["quantidade_membros"], 2);
    assert_eq!(
        executar(&["unidade", "listar-grupos-email"])["total_declarado"],
        0
    );
    args.push("--confirmar");
    let criado = executar(&args);
    let id = criado["id"].as_str().unwrap();
    let catalogo = executar(&["unidade", "listar-grupos-email"]);
    assert_eq!(catalogo["itens"][0]["id"], id);
    assert_eq!(catalogo["requisicoes"], if reusar { 1 } else { 2 });
    let detalhe = executar(&["grupo-email", "obter", id]);
    assert_eq!(detalhe["id"], id);
    assert_eq!(
        detalhe["emails"],
        json!([
            {"id":"1","email":"um@example.test","descricao":"Primeiro"},
            {"id":"2","email":"dois@example.test","descricao":"Segundo"}
        ])
    );
    let membros = if excluir {
        let previa = executar(&["grupo-email", "excluir", id]);
        assert_eq!(previa["id"], id);
        assert_eq!(previa["excluido"], false);
        assert_eq!(executar(&["grupo-email", "obter", id]), detalhe);
        let removido = executar(&["grupo-email", "excluir", id, "--confirmar"]);
        assert_eq!(removido["id"], id);
        assert_eq!(removido["excluido"], true);
        assert_eq!(
            executar(&["unidade", "listar-grupos-email"])["total_declarado"],
            0
        );
        let repeticao = invocar(&["grupo-email", "excluir", id, "--confirmar"]);
        assert_eq!(repeticao.status.code(), Some(1));
        assert!(repeticao.stdout.is_empty());
        assert!(String::from_utf8_lossy(&repeticao.stderr).contains("ID ausente"));
        Vec::new()
    } else if alterar {
        let mut args = vec![
            "grupo-email",
            "alterar",
            id,
            "--nome",
            "Nome novo",
            "--descricao",
            "Descrição nova",
            "--membro",
            "novo@example.test=Novo",
        ];
        let previa = executar(&args);
        assert!(previa.get("id").is_none());
        assert_eq!(previa["alvo"], id);
        let antes = executar(&["grupo-email", "obter", id]);
        assert_eq!(antes, detalhe);
        args.push("--confirmar");
        let revisado = executar(&args);
        assert_eq!(revisado["id"], id);
        let depois = executar(&["grupo-email", "obter", id]);
        assert_eq!(depois["id"], id);
        assert_eq!(depois["nome"], "Nome novo");
        assert_eq!(depois["descricao"], "Descrição nova");
        assert_eq!(
            depois["emails"],
            json!([
                {"id":"1","email":"novo@example.test","descricao":"Novo"}
            ])
        );
        vec![("novo@example.test".into(), "Novo".into())]
    } else {
        vec![
            ("um@example.test".into(), "Primeiro".into()),
            ("dois@example.test".into(), "Segundo".into()),
        ]
    };
    tunel.join().unwrap();
    assert_eq!(servidor.join().unwrap(), (i64::from(!excluir), membros));
}

#[path = "aies_grupo_email_criar_cli/confirmar_obter.rs"]
mod confirmar_obter;
#[path = "aies_grupo_email_criar_cli/jornadas.rs"]
mod jornadas;
