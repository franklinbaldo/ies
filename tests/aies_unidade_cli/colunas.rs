//! BDD-565-01/02, hipótese de colunas sem cassette específica:
//! CLI real -> HTTPS local -> anti-IES -> SQLite; duas leituras independentes.
use super::*;
use iesei::colunas_detalhe::{self, Coluna, Configuracao, Opcao};

fn configurar_banco(banco: &mut Connection, instalacao: &Instalacao, todas: bool) {
    banco_cassettes::iniciar(banco).unwrap();
    detalhada_cassettes::guardar(
        banco,
        CENARIO,
        &ControleDetalhado {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            processos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    colunas_detalhe::guardar(
        banco,
        instalacao,
        CENARIO,
        &Configuracao {
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            opcoes: vec![
                Opcao {
                    coluna: Coluna::Atribuicao,
                    marcada: true,
                },
                Opcao {
                    coluna: Coluna::Anotacao,
                    marcada: todas,
                },
                Opcao {
                    coluna: Coluna::TipoProcesso,
                    marcada: todas,
                },
            ],
        },
    )
    .unwrap();
}

fn atender_requisicoes(listener: &TcpListener, todas: bool, quantas: usize) -> Vec<Opcao> {
    let mut banco = Connection::open_in_memory().unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    configurar_banco(&mut banco, &instalacao, todas);
    for _ in 0..quantas {
        let mut tcp = aceitar(listener);
        atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
    }
    colunas_detalhe::ler(&banco, &instalacao, CENARIO)
        .unwrap()
        .unwrap()
        .opcoes
}

const PREVIA_E_LEITURA: &[(&str, &str)] = &[
    ("GET", "procedimento_controlar"),
    ("GET", "procedimento_configurar_detalhe"),
    ("GET", "procedimento_controlar"),
    ("GET", "procedimento_configurar_detalhe"),
];

const CONFIRMACAO_E_LEITURA: &[(&str, &str)] = &[
    ("GET", "procedimento_controlar"),
    ("GET", "procedimento_configurar_detalhe"),
    ("POST", "procedimento_configurar_detalhe"),
    ("GET", "procedimento_configurar_detalhe"),
    ("GET", "procedimento_controlar"),
    ("GET", "procedimento_configurar_detalhe"),
];

fn encaminhar_requisicoes(
    proxy: &TcpListener,
    destino: std::net::SocketAddr,
    identidade: Identity,
    esperadas: &[(&str, &str)],
    falhar_verificacao: bool,
) {
    let tls = TlsAcceptor::new(identidade).unwrap();
    for (passo, &(metodo, acao)) in esperadas.iter().enumerate() {
        let mut tcp = aceitar(proxy);
        assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
        tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
            .unwrap();
        let mut canal = tls.accept(tcp).unwrap();
        let pedido = cabecalho(&mut canal);
        let cabecalho_http = String::from_utf8_lossy(&pedido);
        assert!(
            cabecalho_http.starts_with(&format!("{metodo} /sei/controlador.php?acao={acao}")),
            "método/ação divergentes"
        );
        let mut upstream = TcpStream::connect(destino).unwrap();
        upstream.write_all(&pedido).unwrap();
        if metodo == "POST" {
            let tamanho: usize = cabecalho_http
                .lines()
                .find_map(|linha| {
                    let (nome, valor) = linha.split_once(':')?;
                    nome.eq_ignore_ascii_case("Content-Length")
                        .then(|| valor.trim().parse().unwrap())
                })
                .expect("Content-Length do POST");
            let mut corpo = vec![0; tamanho];
            canal.read_exact(&mut corpo).unwrap();
            assert_eq!(
                corpo,
                b"hdnInfraTipoPagina=2&sbmSalvar=Salvar&chkSinAtribuicao=on&chkSinAnotacao=on&chkSinTipoProcesso=on"
            );
            upstream.write_all(&corpo).unwrap();
        }
        upstream.shutdown(Shutdown::Write).unwrap();
        let mut resposta = Vec::new();
        upstream.read_to_end(&mut resposta).unwrap();
        // Hipótese sintética: o POST persistiu, mas a resposta do primeiro
        // GET de verificação se perde na fronteira HTTP. O anti-IES e o
        // SQLite continuam disponíveis para outra invocação independente.
        if falhar_verificacao && passo == 3 {
            assert_eq!(metodo, "GET");
            assert_eq!(acao, "procedimento_configurar_detalhe");
            canal
                .write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
        } else {
            canal.write_all(&resposta).unwrap();
        }
        canal.flush().unwrap();
    }
}

#[derive(Clone, Copy)]
enum ComandoColunas {
    Listar,
    Previa,
    Confirmar,
}

fn cli_colunas(
    pasta: &Pasta,
    cert: &Path,
    proxy_porta: u16,
    url: &Path,
    cookie: &Path,
    origem: &Path,
    comando: ComandoColunas,
) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
    match comando {
        ComandoColunas::Listar => {
            cmd.args(["--json", "unidade", "colunas"]);
        }
        ComandoColunas::Previa => {
            cmd.args(["--json", "unidade", "colunas", "--definir", "todas"]);
        }
        ComandoColunas::Confirmar => {
            cmd.args([
                "--json",
                "unidade",
                "colunas",
                "--definir",
                "todas",
                "--confirmar",
            ]);
        }
    }
    cmd.env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{proxy_porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .output()
        .unwrap()
}

fn duas_clis_colunas(todas: bool, confirmar: bool) -> (Output, Output) {
    let pasta = Pasta::nova();
    fs::set_permissions(&pasta.0, fs::Permissions::from_mode(0o700)).unwrap();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let hash = ["infra", "hash"].join("_");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let destino = servidor.local_addr().unwrap();
    let backend = thread::spawn(move || {
        let opcoes = atender_requisicoes(&servidor, todas, PREVIA_E_LEITURA.len());
        assert_eq!(
            opcoes.iter().filter(|opcao| opcao.marcada).count(),
            if todas { 3 } else { 1 }
        );
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        encaminhar_requisicoes(&proxy, destino, identidade, PREVIA_E_LEITURA, false);
    });

    let comando = if confirmar {
        ComandoColunas::Confirmar
    } else {
        ComandoColunas::Previa
    };
    let previa = cli_colunas(&pasta, &cert, porta, &url, &cookie, &origem, comando);
    let releitura = cli_colunas(
        &pasta,
        &cert,
        porta,
        &url,
        &cookie,
        &origem,
        ComandoColunas::Listar,
    );
    tunel.join().unwrap();
    backend.join().unwrap();
    (previa, releitura)
}

#[test]
fn bdd_565_01_previa_nao_grava_e_segunda_cli_rele_original() {
    let (previa, releitura) = duas_clis_colunas(false, false);
    assert_eq!(
        previa.status.code(),
        Some(0),
        "{:?}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let valor = json(&previa);
    assert_eq!(valor["antes"], serde_json::json!(["atribuicao"]));
    assert_eq!(
        valor["alvo"],
        serde_json::json!(["atribuicao", "anotacao", "tipo"])
    );
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert!(valor.get("depois").is_none());
    assert_eq!(valor["envio"]["metodo"], "POST");

    assert_eq!(
        releitura.status.code(),
        Some(0),
        "{:?}",
        String::from_utf8_lossy(&releitura.stderr)
    );
    let valor = json(&releitura);
    assert_eq!(valor["unidade"], "TESTE");
    // O GET independente publica os mesmos checks do SQLite, nunca o plano da prévia.
    let opcoes = valor["opcoes"].as_array().unwrap();
    assert_eq!(opcoes.iter().filter(|o| o["marcada"] == true).count(), 1);
    assert_eq!(opcoes[0]["coluna"], "atribuicao");
    assert_eq!(opcoes[0]["marcada"], true);
    assert_eq!(opcoes[1]["marcada"], false);
    assert_eq!(opcoes[2]["marcada"], false);
}

#[test]
fn bdd_565_02_alvo_ja_satisfeito_confirma_sem_post_e_rele_estado() {
    let (definicao, releitura) = duas_clis_colunas(true, true);
    assert_eq!(
        definicao.status.code(),
        Some(0),
        "{:?}",
        String::from_utf8_lossy(&definicao.stderr)
    );
    let valor = json(&definicao);
    let esperadas = serde_json::json!(["atribuicao", "anotacao", "tipo"]);
    assert_eq!(valor["antes"], esperadas);
    assert_eq!(valor["alvo"], esperadas);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], false);
    assert!(valor.get("envio").is_none());
    assert!(valor.get("depois").is_none());
    assert_eq!(valor["marcar"], serde_json::json!([]));
    assert_eq!(valor["desmarcar"], serde_json::json!([]));
    assert_eq!(valor["reconciliado_por_leitura"], false);

    assert_eq!(
        releitura.status.code(),
        Some(0),
        "{:?}",
        String::from_utf8_lossy(&releitura.stderr)
    );
    let estado = json(&releitura);
    assert_eq!(estado["unidade"], "TESTE");
    let opcoes = estado["opcoes"].as_array().unwrap();
    // A CLI publica o catálogo completo de 12, inclusive indisponíveis.
    assert_eq!(opcoes.len(), 12);
    assert_eq!(
        opcoes
            .iter()
            .filter(|opcao| opcao["disponivel"] == true)
            .count(),
        3
    );
    assert_eq!(
        opcoes
            .iter()
            .filter(|opcao| opcao["marcada"] == true)
            .count(),
        3
    );
    assert!(
        opcoes
            .iter()
            .filter(|opcao| opcao["disponivel"] == false)
            .all(|opcao| opcao["marcada"] == false)
    );
}

fn confirmar_e_reler(falhar_verificacao: bool) -> (Output, Output, Vec<Opcao>) {
    let pasta = Pasta::nova();
    fs::set_permissions(&pasta.0, fs::Permissions::from_mode(0o700)).unwrap();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let hash = ["infra", "hash"].join("_");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let destino = servidor.local_addr().unwrap();
    let backend =
        thread::spawn(move || atender_requisicoes(&servidor, false, CONFIRMACAO_E_LEITURA.len()));
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        encaminhar_requisicoes(
            &proxy,
            destino,
            identidade,
            CONFIRMACAO_E_LEITURA,
            falhar_verificacao,
        );
    });

    let confirmacao = cli_colunas(
        &pasta,
        &cert,
        porta,
        &url,
        &cookie,
        &origem,
        ComandoColunas::Confirmar,
    );
    let releitura = cli_colunas(
        &pasta,
        &cert,
        porta,
        &url,
        &cookie,
        &origem,
        ComandoColunas::Listar,
    );
    tunel.join().unwrap();
    let opcoes = backend.join().unwrap();
    (confirmacao, releitura, opcoes)
}

#[test]
fn bdd_565_03_confirmar_aplica_post_unico_e_rele_mesmo_sqlite() {
    let (confirmacao, releitura, opcoes) = confirmar_e_reler(false);
    assert_eq!(
        confirmacao.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&confirmacao.stderr)
    );
    let valor = json(&confirmacao);
    assert_eq!(valor["antes"], serde_json::json!(["atribuicao"]));
    assert_eq!(
        valor["alvo"],
        serde_json::json!(["atribuicao", "anotacao", "tipo"])
    );
    assert_eq!(valor["depois"], valor["alvo"]);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(valor["reconciliado_por_leitura"], false);
    assert!(valor.get("falha_do_salvar").is_none());

    assert_eq!(
        releitura.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&releitura.stderr)
    );
    let observadas = json(&releitura);
    assert_eq!(observadas["unidade"], "TESTE");
    let opcoes_da_cli = observadas["opcoes"].as_array().unwrap();
    assert_eq!(opcoes_da_cli.len(), 12);
    assert_eq!(
        opcoes_da_cli
            .iter()
            .filter(|opcao| opcao["marcada"] == true)
            .count(),
        3
    );
    assert_eq!(opcoes.iter().filter(|opcao| opcao.marcada).count(), 3);
}

#[test]
fn verificacao_indisponivel_recusa_sucesso_sem_repetir_post() {
    let (confirmacao, releitura, opcoes) = confirmar_e_reler(true);
    // O contrato vigente exige falha mesmo quando o POST teve efeito.
    assert_eq!(
        confirmacao.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&confirmacao.stderr)
    );
    assert_eq!(confirmacao.stdout, [] as [u8; 0]);
    let erro = String::from_utf8_lossy(&confirmacao.stderr);
    assert!(
        erro.contains("NaoConfirmadoNaConfiguracaoDeColunas"),
        "{erro}"
    );
    assert!(erro.contains("LeituraFalhou"), "{erro}");
    assert!(erro.contains("503"), "{erro}");

    // Oráculo independente: uma nova CLI lê o estado real e o banco
    // contém exatamente as três marcas pedidas, apesar da falha anterior.
    assert_eq!(
        releitura.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&releitura.stderr)
    );
    let observadas = json(&releitura);
    assert_eq!(observadas["unidade"], "TESTE");
    let marcadas: Vec<_> = observadas["opcoes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|opcao| opcao["marcada"] == true)
        .map(|opcao| opcao["coluna"].as_str().unwrap())
        .collect();
    assert_eq!(marcadas, ["atribuicao", "anotacao", "tipo"]);
    let persistidas: Vec<_> = opcoes
        .iter()
        .filter(|opcao| opcao.marcada)
        .map(|opcao| opcao.coluna)
        .collect();
    assert_eq!(
        persistidas,
        [Coluna::Atribuicao, Coluna::Anotacao, Coluna::TipoProcesso]
    );
}
