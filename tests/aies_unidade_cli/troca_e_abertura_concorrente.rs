//! Leituras do Controle no mesmo perfil durante uma troca em andamento.
use super::*;
use std::sync::mpsc;

fn testar_sem_rede(comando: &mut Command, sonda: &TcpListener) -> (Output, bool) {
    let mut filho = comando
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let limite = Instant::now() + Duration::from_secs(5);
    let recusou_sem_conectar = loop {
        match sonda.accept() {
            Ok(_) => break false,
            Err(erro) if erro.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(erro) => panic!("Sonda de rede: {erro}"),
        }
        if filho.try_wait().unwrap().is_some() {
            break true;
        }
        if Instant::now() >= limite {
            break false;
        }
        thread::sleep(Duration::from_millis(10));
    };
    if !recusou_sem_conectar {
        let _ = filho.kill();
    }
    (filho.wait_with_output().unwrap(), recusou_sem_conectar)
}

#[test]
fn leituras_do_controle_recusam_enquanto_troca_pendente_de_publicacao() {
    let pasta = Pasta::com_modo(0o700);
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url_antiga = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual={ID_A}&infra_hash={}",
        hash('0', 64)
    );
    let url_file = pasta.privado("url", &url_antiga);
    let cookie = pasta.privado("cookie", "PHPSESSID=SINTETICO");
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let sonda = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    sonda.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let porta_sonda = sonda.local_addr().unwrap().port();
    let (controle_requisitado, aguardar_controle) = mpsc::channel();
    let (liberar_controle, aguardar_liberacao) = mpsc::channel();

    let servidor = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let controle_novo = controle(UNIDADE_B, ID_B, false);
        let url_nova = format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}",
            hash('9', 192)
        );
        let destino_com_mensagem = format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&msg=Detectada troca de unidade NOVA.&infra_sistema=100000100&infra_unidade_atual={ID_B}&infra_hash={}",
            hash('f', 192)
        );
        let tela = tela_de_troca();
        let controle_antigo = controle("ANTIGA", ID_A, false);
        let roteiro = [
            (
                "GET",
                "procedimento_controlar",
                ID_A,
                "200 OK",
                None,
                controle_antigo.as_str(),
            ),
            (
                "GET",
                "infra_trocar_unidade",
                ID_A,
                "200 OK",
                None,
                tela.as_str(),
            ),
            (
                "POST",
                "infra_trocar_unidade",
                ID_A,
                "302 Found",
                Some(destino_com_mensagem.as_str()),
                "",
            ),
            (
                "GET",
                "procedimento_controlar",
                ID_B,
                "302 Found",
                Some(url_nova.as_str()),
                "",
            ),
            (
                "GET",
                "procedimento_controlar",
                ID_B,
                "200 OK",
                None,
                controle_novo.as_str(),
            ),
            (
                "GET",
                "procedimento_controlar",
                ID_B,
                "200 OK",
                None,
                controle_novo.as_str(),
            ),
        ];
        for (passo, (metodo, acao, unidade, status, location, corpo)) in
            roteiro.into_iter().enumerate()
        {
            let mut tcp = aceitar(&proxy);
            let conexao = cabecalho(&mut tcp);
            assert!(conexao.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let cabe = cabecalho(&mut canal);
            let texto = std::str::from_utf8(&cabe).unwrap();
            let mut linha = texto.lines().next().unwrap().split_whitespace();
            assert_eq!(linha.next(), Some(metodo));
            let caminho = linha.next().unwrap();
            assert_eq!(action(caminho), acao);
            assert!(caminho.contains(&format!("infra_unidade_atual={unidade}")));
            assert!(
                texto
                    .lines()
                    .any(|linha| linha.eq_ignore_ascii_case("cookie: PHPSESSID=SINTETICO"))
            );
            if metodo == "POST" {
                let tamanho = texto
                    .lines()
                    .find_map(|linha| {
                        let (nome, valor) = linha.split_once(':')?;
                        nome.eq_ignore_ascii_case("content-length")
                            .then(|| valor.trim().parse::<usize>().unwrap())
                    })
                    .unwrap();
                let mut campos = vec![0; tamanho];
                canal.read_exact(&mut campos).unwrap();
                assert!(
                    std::str::from_utf8(&campos)
                        .unwrap()
                        .contains(&format!("selInfraUnidades={ID_B}"))
                );
            }
            if passo == 3 {
                assert!(caminho.contains("msg="));
            }
            if passo == 4 {
                controle_requisitado.send(()).unwrap();
                aguardar_liberacao
                    .recv_timeout(Duration::from_secs(18))
                    .unwrap();
            }
            resposta(&mut canal, status, location, corpo);
            canal.flush().unwrap();
        }
    });

    let comando = |porta| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.arg("--json")
            .env("IES_URL_CONTROLE_FILE", &url_file)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("IES_SEM_INDICE", "1")
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        cmd
    };
    let troca = comando(porta)
        .args(["unidade", "trocar", UNIDADE_B, "--confirmar"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    aguardar_controle
        .recv_timeout(Duration::from_secs(10))
        .unwrap();
    let url_durante = fs::read_to_string(&url_file).unwrap();
    let leituras_diretas = [["unidade", "atual"], ["status", "--verificar-controle-web"]]
        .map(|args| testar_sem_rede(comando(porta_sonda).args(args), &sonda));
    let comandos_coordenados: [&[&str]; 7] = [
        &["unidade", "recebidos", "--pagina", "2"],
        &["unidade", "gerados", "--pagina", "2"],
        &["unidade", "listar-processos"],
        &["unidade", "colunas"],
        &["unidade", "colunas", "--definir", "todas"],
        &["unidade", "colunas", "--definir", "todas", "--confirmar"],
        &["marcador", "listar-processos", "--id", "7"],
    ];
    let leituras_coordenadas: Vec<_> = comandos_coordenados
        .iter()
        .map(|args| testar_sem_rede(comando(porta_sonda).args(*args), &sonda))
        .collect();
    liberar_controle.send(()).unwrap();

    let troca = troca.wait_with_output().unwrap();
    let depois = comando(porta).args(["unidade", "atual"]).output().unwrap();
    servidor.join().unwrap();
    assert_eq!(url_durante.trim(), url_antiga);
    for (saida, sem_rede) in leituras_diretas {
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            sem_rede,
            "A leitura abriu uma conexão ou ficou em espera: {erro}"
        );
        assert_eq!(saida.status.code(), Some(1), "{erro}");
        assert!(saida.stdout.is_empty());
        assert!(erro.contains("AtualizacaoDaSessaoEmAndamento"), "{erro}");
    }
    for (args, (saida, sem_rede)) in comandos_coordenados.iter().zip(leituras_coordenadas) {
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            sem_rede,
            "O comando {args:?} abriu uma conexão ou ficou em espera: {erro}"
        );
        assert_eq!(saida.status.code(), Some(1), "{args:?}: {erro}");
        assert!(saida.stdout.is_empty(), "{args:?}: {erro}");
        assert!(
            erro.contains("ControleEmUsoPorOutroComando"),
            "{args:?}: {erro}"
        );
    }
    assert!(
        troca.status.success(),
        "{}",
        String::from_utf8_lossy(&troca.stderr)
    );
    assert_eq!(json(&troca)["requisicoes"], 5);
    assert!(
        depois.status.success(),
        "{}",
        String::from_utf8_lossy(&depois.stderr)
    );
    assert_eq!(json(&depois)["unidade_exibida"], UNIDADE_B);
}
