//! CLI real e respostas sintéticas em HTTPS no loopback.
#![cfg(unix)]

#[path = "aies_pdf_externo_cli/bancada.rs"]
mod bancada;
#[path = "aies_documento_criar_cli/fixture_tls.rs"]
mod fixture_tls;
use fixture_tls::{Pasta, identidade};
use native_tls::TlsAcceptor;
use serde_json::{Value, json};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const HOST: &str = "sei.test";
const ORIGEM: &str = "https://sei.test/sei";
const ACAO: &str = "texto_padrao_interno_listar";
const CONSULTAR: &str = "texto_padrao_interno_consultar";
const CONTEXTO: &str = "infra_sistema=100000100&infra_unidade_atual=110000001";
const HASH: &str = "4444444444444444444444444444444444444444444444444444444444444444";

fn aceitar(proxy: &TcpListener) -> TcpStream {
    let limite = Instant::now() + Duration::from_secs(10);
    loop {
        match proxy.accept() {
            Ok((tcp, _)) => return tcp,
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    Instant::now() < limite,
                    "a CLI não abriu a conexão esperada"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(erro) => panic!("{erro}"),
        }
    }
}

fn executar(lista: String) -> Output {
    executar_cli(&["unidade", "listar-textos-padrao", "--json"], lista, None)
}

fn executar_cli(args: &[&str], lista: String, detalhe: Option<String>) -> Output {
    let passos = std::iter::once(("procedimento_controlar", controle()))
        .chain(std::iter::once((ACAO, lista)))
        .chain(detalhe.map(|html| (CONSULTAR, html)))
        .collect();
    executar_fluxo(&[(args, false)], passos).remove(0)
}

fn executar_fluxo(
    comandos: &[(&[&str], bool)],
    passos: Vec<(&'static str, String)>,
) -> Vec<Output> {
    executar_fluxo_contado(
        comandos,
        passos
            .into_iter()
            .map(|(acao, html)| (acao, 200, html))
            .collect(),
    )
    .0
}

fn executar_fluxo_contado(
    comandos: &[(&[&str], bool)],
    passos: Vec<(&'static str, u16, String)>,
) -> (Vec<Output>, Vec<usize>) {
    let pasta = Pasta::nova();
    let (certificado, identidade) = identidade(&pasta.0, HOST);
    let url = pasta.privado(
        "controle",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{CONTEXTO}&infra_hash={HASH}"
        ),
    );
    let origem = pasta.privado("origem", ORIGEM);
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = proxy.local_addr().unwrap();
    proxy.set_nonblocking(true).unwrap();
    let contador = Arc::new(AtomicUsize::new(0));
    let contador_proxy = Arc::clone(&contador);
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for (acao, status, html) in passos {
            let mut tcp = aceitar(&proxy);
            tcp.set_nonblocking(false).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            let (_, metodo, _) = bancada::pedido(&mut tcp);
            assert_eq!(metodo, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (_, metodo, recebida) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), recebida.as_str()), ("GET", acao));
            contador_proxy.fetch_add(1, Ordering::Relaxed);
            let razao = if status == 200 { "OK" } else { "Forbidden" };
            write!(canal, "HTTP/1.1 {status} {razao}\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html}", html.len()).unwrap();
            canal.flush().unwrap();
        }
    });
    let mut contagens = Vec::new();
    let saidas = comandos
        .iter()
        .map(|(args, sem_indice)| {
            let antes = contador.load(Ordering::Relaxed);
            let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
            comando
                .current_dir(&pasta.0)
                .args(*args)
                .args(["--unidade", "TESTE"])
                .env("IES_URL_CONTROLE_FILE", &url)
                .env("IES_COOKIE_FILE", &cookie)
                .env("IES_ORIGEM_FILE", &origem)
                .env("SSL_CERT_FILE", &certificado)
                .env("IES_INDICE_FILE", pasta.0.join("indice/textos.sqlite3"))
                .env_remove("IES_SEM_INDICE")
                .env("https_proxy", format!("http://{endereco}"))
                .env("HOME", &pasta.0)
                .env_remove("HTTPS_PROXY")
                .env_remove("ALL_PROXY")
                .env_remove("all_proxy")
                .env_remove("NO_PROXY")
                .env_remove("no_proxy")
                .env_remove("IES_CONFIG_FILE")
                .env_remove("IES_CREDENCIAIS_FILE");
            if *sem_indice {
                comando.env("IES_SEM_INDICE", "1");
            }
            let saida = comando.output().unwrap();
            contagens.push(contador.load(Ordering::Relaxed) - antes);
            saida
        })
        .collect();
    tunel.join().unwrap();
    (saidas, contagens)
}

fn controle() -> String {
    format!(
        "<html><a id='lnkInfraUnidade'>TESTE</a><a href='controlador.php?acao={ACAO}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Textos Padrão</a>\
         <table id='tblProcessosRecebidos'><caption>0 registros:</caption></table>\
         <table id='tblProcessosGerados'><caption>0 registros:</caption></table></html>"
    )
}

fn lista(id_selecao: &str) -> String {
    format!("<html><a id='lnkInfraUnidade'>TESTE</a>
        <form id='frmTextoPadraoInternoLista' action='controlador.php?acao={ACAO}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>
        <input type='hidden' id='hdnInfraNroItens' value='1'>
        <table><caption>Lista de Textos Padrão da Unidade (1 registro):</caption>
        <tr><th></th><th>ID</th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>
        <tr><td><input type='checkbox' value='{id_selecao}'></td><td>007</td>
        <td>Texto de ensaio</td><td></td><td><a href='controlador.php?acao={CONSULTAR}&amp;acao_origem={ACAO}&amp;acao_retorno={ACAO}&amp;id_texto_padrao_interno=007&amp;{CONTEXTO}&amp;infra_hash={HASH}'>Consultar</a><a href='controlador.php?acao=texto_padrao_interno_alterar'>Editar</a></td></tr>
        </table></form></html>")
}

#[test]
fn cli_lista_textos_padrao_com_id_textual_e_sem_abrir_editor() {
    let saida = executar(lista("007"));
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resposta: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(
        resposta,
        json!({
            "unidade": "TESTE",
            "total_declarado": 1,
            "itens": [{"id":"007", "nome":"Texto de ensaio", "descricao":""}]
        })
    );
}

#[test]
fn cli_lista_textos_padrao_recusa_id_divergente() {
    let saida = executar(lista("7"));
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("Identidade de texto padrão"));
}

fn detalhe(id: &str) -> String {
    format!("<html><a id='lnkInfraUnidade'>TESTE</a>
        <form id='frmTextoPadraoInternoCadastro' action='controlador.php?acao={CONSULTAR}&amp;{CONTEXTO}&amp;infra_hash={HASH}'>
        <input type='hidden' name='hdnIdTextoPadraoInterno' value='{id}'>
        <input type='text' name='txtNome' value='Texto de ensaio'>
        <input type='text' name='txtDescricao' value=''>
        <textarea name='txaConteudo'><p> &amp; Árvore </p>\r\n<p>@unidade@</p> </textarea>
        </form></html>")
}

#[test]
fn cli_obter_texto_padrao_preserva_html_literal_e_id() {
    for json in [false, true] {
        let mut args = vec!["texto-padrao", "obter", "007"];
        if json {
            args.push("--json");
        }
        let saida = executar_cli(&args, lista("007"), Some(detalhe("007")));
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let esperado = "<p> & Árvore </p>\n<p>@unidade@</p> ";
        if json {
            let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(valor["id"], "007");
            assert_eq!(valor["nome"], "Texto de ensaio");
            assert_eq!(valor["conteudo_html"], esperado);
        } else {
            assert_eq!(saida.stdout, esperado.as_bytes());
        }
    }
}

#[test]
fn cli_obter_texto_padrao_recusa_detalhe_de_outro_id() {
    let saida = executar_cli(
        &["texto-padrao", "obter", "007", "--json"],
        lista("007"),
        Some(detalhe("7")),
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("detalhe de texto padrão divergente"));
}

#[test]
fn cli_reusa_catalogo_em_leituras_e_recupera_escopo_divergente() {
    let listar = ["unidade", "listar-textos-padrao", "--json"];
    let obter = ["texto-padrao", "obter", "007", "--json"];
    let comandos = [
        (listar.as_slice(), false),
        (listar.as_slice(), false),
        (obter.as_slice(), false),
        (obter.as_slice(), true),
        (listar.as_slice(), false),
    ];
    let passos = vec![
        ("procedimento_controlar", controle()),
        (ACAO, lista("007")),
        (ACAO, lista("007")),
        (CONSULTAR, detalhe("007")),
        ("procedimento_controlar", controle()),
        (ACAO, lista("007")),
        (CONSULTAR, detalhe("007")),
        (
            ACAO,
            lista("007").replace("infra_sistema=100000100", "infra_sistema=100000101"),
        ),
        ("procedimento_controlar", controle()),
        (ACAO, lista("007")),
    ];
    let saidas = executar_fluxo(&comandos, passos);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert_eq!(saidas[0].stdout, saidas[1].stdout);
    assert_eq!(saidas[0].stdout, saidas[4].stdout);
    assert_eq!(saidas[2].stdout, saidas[3].stdout);
}

#[test]
fn jornada_listar_e_obter_texto_padrao_reusa_catalogo_publicado() {
    let listar = ["unidade", "listar-textos-padrao", "--json"];
    let obter = ["texto-padrao", "obter", "007", "--json"];

    // Sem índice: a segunda CLI precisa abrir Controle antes do catálogo.
    let (baseline, base_contagens) = executar_fluxo_contado(
        &[(listar.as_slice(), true), (obter.as_slice(), true)],
        vec![
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 200, detalhe("007")),
        ],
    );
    assert!(baseline.iter().all(|saida| saida.status.success()));
    let lista_baseline: Value = serde_json::from_slice(&baseline[0].stdout).unwrap();
    assert_eq!(lista_baseline["itens"][0]["id"], "007");
    let detalhe_baseline: Value = serde_json::from_slice(&baseline[1].stdout).unwrap();
    assert_eq!(detalhe_baseline["id"], "007");
    assert_eq!(base_contagens, [2, 3]);

    // Índice ausente no início: a lista fresca publica o link do detalhe por ID.
    let (aquecida, aquecida_contagens) = executar_fluxo_contado(
        &[(listar.as_slice(), false), (obter.as_slice(), false)],
        vec![
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 200, detalhe("007")),
        ],
    );
    assert!(aquecida.iter().all(|saida| saida.status.success()));
    let lista_aquecida: Value = serde_json::from_slice(&aquecida[0].stdout).unwrap();
    assert_eq!(lista_aquecida["itens"][0]["id"], "007");
    let detalhe_aquecido: Value = serde_json::from_slice(&aquecida[1].stdout).unwrap();
    assert_eq!(detalhe_aquecido["id"], "007");
    assert_eq!(detalhe_baseline, detalhe_aquecido);
    assert_eq!(aquecida_contagens, [2, 1]);
    assert_eq!(base_contagens.iter().sum::<usize>(), 5);
    assert_eq!(aquecida_contagens.iter().sum::<usize>(), 3);
    eprintln!(
        "listar→obter por ID: sem índice {:?} = 5; com SQLite inicialmente vazio {:?} = 3",
        base_contagens, aquecida_contagens
    );
}

#[test]
fn detalhe_ofertado_incompativel_recusa_e_rele_catalogo_fresco() {
    let listar = ["unidade", "listar-textos-padrao", "--json"];
    let obter = ["texto-padrao", "obter", "007", "--json"];
    let (saidas, contagens) = executar_fluxo_contado(
        &[(listar.as_slice(), false), (obter.as_slice(), false)],
        vec![
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            (
                CONSULTAR,
                200,
                detalhe("007").replace("lnkInfraUnidade'>TESTE", "lnkInfraUnidade'>OUTRA"),
            ),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 200, detalhe("007")),
        ],
    );
    assert!(saidas.iter().all(|saida| saida.status.success()));
    assert_eq!(contagens, [2, 3]);
    let detalhe: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(detalhe["id"], "007");
    assert_eq!(detalhe["unidade"], "TESTE");
}

#[test]
fn detalhe_ofertado_com_sistema_divergente_rele_catalogo_fresco() {
    let listar = ["unidade", "listar-textos-padrao", "--json"];
    let obter = ["texto-padrao", "obter", "007", "--json"];
    let tela_incompativel =
        detalhe("007").replace("infra_sistema=100000100", "infra_sistema=100000101");
    let (saidas, contagens) = executar_fluxo_contado(
        &[(listar.as_slice(), false), (obter.as_slice(), false)],
        vec![
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 200, tela_incompativel),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 200, detalhe("007")),
        ],
    );
    assert!(saidas.iter().all(|saida| saida.status.success()));
    assert_eq!(contagens, [2, 3]);
    let detalhe: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    assert_eq!(detalhe["id"], "007");
    assert_eq!(detalhe["unidade"], "TESTE");
}

#[test]
fn oferta_de_detalhe_com_http_403_permanece_terminal() {
    let listar = ["unidade", "listar-textos-padrao", "--json"];
    let obter = ["texto-padrao", "obter", "007", "--json"];
    let (saidas, contagens) = executar_fluxo_contado(
        &[(listar.as_slice(), false), (obter.as_slice(), false)],
        vec![
            ("procedimento_controlar", 200, controle()),
            (ACAO, 200, lista("007")),
            (CONSULTAR, 403, String::new()),
        ],
    );
    assert!(saidas[0].status.success());
    assert!(!saidas[1].status.success());
    assert_eq!(contagens, [2, 1]);
}

#[path = "cli_unidade_textos_padrao/criacao.rs"]
mod criacao;
