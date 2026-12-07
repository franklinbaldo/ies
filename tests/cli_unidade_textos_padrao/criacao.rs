use super::*;
use anti_ies::atender_http;
use iesei::banco_cassettes::{self, ControleResumido, Linha};
use iesei::instalacao::Instalacao;
use iesei::observacao::{TabelaObservada, UnidadeExibida};
use rusqlite::{Connection, params};
use std::io::Read;
use std::net::Shutdown;

const CENARIO: &str = "texto-padrao-criar";
const ALTERAR: &str = "texto_padrao_interno_alterar";
const CADASTRAR: &str = "texto_padrao_interno_cadastrar";
const HTML: &str = "<p>Revisão & ensaio</p>\n<p>@unidade@</p> ";

fn preparar() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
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
        "INSERT INTO sim_texto_padrao (origem, cenario, unidade, id_texto, nome, descricao, conteudo_html)
         VALUES (?1, ?2, 'TESTE', '007', 'Prévio', '', '<p>anterior</p>')",
        params![ORIGEM, CENARIO],
    ).unwrap();
    (banco, origem)
}

fn servir(backend: &TcpListener, fluxo: &mut (impl Read + Write), esperado: (&str, &str)) {
    let (pedido, metodo, acao) = bancada::pedido(fluxo);
    assert_eq!((metodo.as_str(), acao.as_str()), esperado);
    let mut destino = TcpStream::connect(backend.local_addr().unwrap()).unwrap();
    destino.write_all(&pedido).unwrap();
    destino.shutdown(Shutdown::Write).unwrap();
    std::io::copy(&mut destino, fluxo).unwrap();
    fluxo.flush().unwrap();
}

#[test]
fn cli_cria_texto_padrao_com_um_post_e_releitura_independente() {
    exercitar(None);
}

#[test]
fn cli_altera_texto_padrao_com_um_post_preservando_o_id() {
    exercitar(Some("007"));
}

fn exercitar(alvo: Option<&str>) {
    let pasta = Pasta::nova();
    let (cert, identidade) = identidade(&pasta.0, HOST);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "controle",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{CONTEXTO}&infra_hash={HASH}"
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=sintetico");
    let arquivo = pasta.privado("texto.html", HTML);
    let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = proxy.local_addr().unwrap();
    proxy.set_nonblocking(true).unwrap();
    let backend = TcpListener::bind("127.0.0.1:0").unwrap();
    let escuta = backend.try_clone().unwrap();
    escuta.set_nonblocking(true).unwrap();
    let acao = if alvo.is_some() { ALTERAR } else { CADASTRAR };
    let antes = [
        ("GET", "procedimento_controlar"),
        ("GET", ACAO),
        ("GET", acao),
    ];
    let depois = [("POST", acao), ("GET", ACAO), ("GET", CONSULTAR)];
    let releitura = [
        ("GET", "procedimento_controlar"),
        ("GET", ACAO),
        ("GET", CONSULTAR),
    ];
    let roteiro = antes
        .into_iter()
        .chain(releitura)
        .chain(antes)
        .chain(depois)
        .chain(releitura);
    let total = roteiro.clone().count();
    let servidor = std::thread::spawn(move || {
        let (banco, instalacao) = preparar();
        for _ in 0..total {
            let mut tcp = aceitar(&escuta);
            tcp.set_nonblocking(false).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let quantidade: i64 = banco.query_row(
            "SELECT count(*) FROM sim_texto_padrao WHERE origem=?1 AND cenario=?2 AND unidade='TESTE'",
            params![ORIGEM, CENARIO], |r| r.get(0),
        ).unwrap();
        let (id, conteudo) = banco
            .query_row(
                "SELECT id_texto, conteudo_html FROM sim_texto_padrao
             WHERE origem=?1 AND cenario=?2 AND unidade='TESTE' AND nome='Novo'",
                params![ORIGEM, CENARIO],
                |linha| Ok((linha.get::<_, String>(0)?, linha.get::<_, String>(1)?)),
            )
            .unwrap();
        (id, conteudo, quantidade)
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for esperado in roteiro {
            let mut tcp = aceitar(&proxy);
            tcp.set_nonblocking(false).unwrap();
            tcp.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            servir(&backend, &mut canal, esperado);
        }
    });
    let executar = |args: &[&str]| {
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .current_dir(&pasta.0)
            .args(args)
            .args(["--unidade", "TESTE", "--json"])
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://{endereco}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<Value>(&saida.stdout).unwrap()
    };
    let mut args = match alvo {
        Some(id) => vec!["texto-padrao", "alterar", id],
        None => vec!["texto-padrao", "criar"],
    };
    args.extend([
        "--nome",
        "Novo",
        "--descricao",
        "Criado",
        "--conteudo-arquivo",
        arquivo.to_str().unwrap(),
    ]);
    let previa = executar(&args);
    assert!(previa.get("id").is_none());
    assert_eq!(previa["conteudo_bytes"], HTML.len());
    let antes = executar(&["texto-padrao", "obter", "007"]);
    assert_eq!(antes["nome"], "Prévio");
    assert_eq!(antes["conteudo_html"], "<p>anterior</p>");
    args.push("--confirmar");
    let criado = executar(&args);
    let id = criado["id"].as_str().unwrap();
    if let Some(alvo) = alvo {
        assert_eq!(id, alvo);
    } else {
        assert_ne!(id, "007");
    }
    let relido = executar(&["texto-padrao", "obter", id]);
    assert_eq!(relido["id"], id);
    assert_eq!(relido["conteudo_html"], HTML);
    tunel.join().unwrap();
    let quantidade = if alvo.is_some() { 1 } else { 2 };
    assert_eq!(
        servidor.join().unwrap(),
        (id.to_owned(), HTML.to_owned(), quantidade)
    );
}
