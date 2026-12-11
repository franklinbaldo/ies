use super::*;

#[derive(Clone, Copy)]
pub(super) enum Abertura {
    SemIndice,
    DoControle,
    DoIndice,
    OfertaDocumental { indice: bool },
    Catalogo { indice: bool, quente: bool },
}

pub(super) fn executar_requisicoes(
    pasta: &Pasta,
    args: &[&str],
    estado: EstadoDeBusca,
    requisicoes: u32,
    abertura: Abertura,
) -> Output {
    let primeira = match abertura {
        Abertura::DoIndice => 1,
        Abertura::Catalogo { quente: true, .. } => 2,
        _ => 0,
    };
    let unidade = match abertura {
        Abertura::SemIndice => "",
        Abertura::DoControle | Abertura::DoIndice => "&infra_unidade_atual=110000001",
        Abertura::OfertaDocumental { .. } | Abertura::Catalogo { .. } => {
            "&infra_sistema=100000100&infra_unidade_atual=110000001"
        }
    };
    let (cert, identity) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let indice = pasta.0.join("perfil-indice").join("ies.sqlite3");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{unidade}&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let servidor_thread = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        preparar_estado(&mut banco, &instalacao, estado);
        let servidas = requisicoes - u32::from(matches!(estado, EstadoDeBusca::OfertaRecusada));
        for indice in primeira..primeira + servidas {
            let mut tcp = aceitar(&servidor);
            if let EstadoDeBusca::TextoProcessual(descricao, observacao, id) = estado
                && indice == 2
            {
                texto_processual::responder(&mut tcp, descricao, observacao, id);
            } else {
                atender_http(&mut tcp, Some((&banco, &instalacao, CENARIO))).unwrap();
            }
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identity).unwrap();
        for indice in primeira..primeira + requisicoes {
            let mut tcp = aceitar(&proxy);
            assert!(cabecalho(&mut tcp).starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            if matches!(estado, EstadoDeBusca::OfertaRecusada) && indice == primeira {
                let cab = cabecalho(&mut canal);
                let cab = std::str::from_utf8(&cab).unwrap();
                assert!(cab.starts_with("POST "));
                let tamanho = cab
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                let mut corpo = vec![0; tamanho];
                canal.read_exact(&mut corpo).unwrap();
                let corpo = b"<html><body>oferta recusada</body></html>";
                write!(canal, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=UTF-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", corpo.len()).unwrap();
                canal.write_all(corpo).unwrap();
                canal.flush().unwrap();
                continue;
            }
            let mut destino = TcpStream::connect(endereco).unwrap();
            let texto = match estado {
                EstadoDeBusca::TextoDocumental(termo, q) if indice >= 2 => {
                    Some((termo, q, "", "", "ambos", if indice == 2 { 0 } else { 2 }))
                }
                EstadoDeBusca::NumeroDocumental(termo, q, numero) if indice >= 2 => Some((
                    termo,
                    q,
                    numero,
                    "",
                    "ambos",
                    if indice == 2 { 0 } else { 2 },
                )),
                EstadoDeBusca::NomeDocumental(termo, q, nome) if indice >= 2 => {
                    Some((termo, q, "", nome, "ambos", if indice == 2 { 0 } else { 2 }))
                }
                EstadoDeBusca::TipoDocumental(termo, q, tipo) if indice >= 2 => {
                    Some((termo, q, "", "", tipo, if indice == 2 { 0 } else { 2 }))
                }
                _ => None,
            };
            encaminhar(&mut canal, &mut destino, texto, estado, indice);
            destino.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            destino.read_to_end(&mut resposta).unwrap();
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .current_dir(&pasta.0)
        .args(args)
        .env("IES_URL_CONTROLE_FILE", url)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("IES_INDICE_FILE", &indice)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_SEM_INDICE");
    if matches!(
        abertura,
        Abertura::OfertaDocumental { indice: false } | Abertura::Catalogo { indice: false, .. }
    ) {
        comando.env("IES_SEM_INDICE", "1");
    }
    let saida = comando.output().unwrap();
    let tunel = tunel.join();
    let servidor = servidor_thread.join();
    assert!(
        tunel.is_ok() && servidor.is_ok(),
        "Bancada esperava {requisicoes} requisições. Comando {args:?}, status {}, stdout {}, stderr {}",
        saida.status,
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr),
    );
    saida
}
