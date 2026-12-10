//! Releitura direta do grupo recém-confirmado na mesma sessão.
use super::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn cadastro_seguido_de_obter_mede_lista_quente_e_sem_indice() {
    for sem_indice in [false, true] {
        exercitar(false, sem_indice);
    }
}

#[test]
fn alteracao_seguida_de_obter_mede_lista_quente_e_sem_indice() {
    for sem_indice in [false, true] {
        exercitar(true, sem_indice);
    }
}

fn exercitar(alterar: bool, sem_indice: bool) {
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
    let eventos_gravacao = if alterar {
        vec![
            ("GET", CONTROLE),
            ("GET", LISTAR),
            ("GET", ALTERAR),
            ("POST", ALTERAR),
            ("GET", LISTAR),
            ("GET", CONSULTAR),
        ]
    } else {
        vec![
            ("GET", CONTROLE),
            ("GET", LISTAR),
            ("GET", CADASTRAR),
            ("POST", CADASTRAR),
            ("GET", LISTAR),
            ("GET", CONSULTAR),
        ]
    };
    let eventos_obter = if sem_indice {
        vec![("GET", CONTROLE), ("GET", LISTAR), ("GET", CONSULTAR)]
    } else {
        vec![("GET", CONSULTAR)]
    };
    let mut eventos = eventos_gravacao.clone();
    eventos.extend(eventos_obter.clone());
    let total = eventos.len();
    let feitos = Arc::new(AtomicUsize::new(0));
    let feitos_proxy = Arc::clone(&feitos);
    let servidor = std::thread::spawn(move || {
        let (banco, instalacao) = preparar();
        if alterar {
            banco.execute(
                "INSERT INTO sim_grupo_email VALUES (?1,?2,'TESTE','007','Grupo original','Descrição original')",
                params![ORIGEM, CENARIO],
            ).unwrap();
            banco.execute(
                "INSERT INTO sim_grupo_email_membro VALUES (?1,?2,'TESTE','007',1,'antes@example.test','Anterior')",
                params![ORIGEM, CENARIO],
            ).unwrap();
        }
        for _ in 0..total {
            atender_http(&mut aceitar(&escuta), Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        banco
            .query_row("SELECT count(*) FROM sim_grupo_email", [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
    });
    let tunel = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        for esperado in eventos {
            let mut tcp = aceitar(&proxy);
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), esperado);
            if metodo == "GET" && acao == CONSULTAR {
                let linha = String::from_utf8_lossy(&pedido);
                let alvo = linha
                    .lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .nth(1)
                    .unwrap();
                let consulta = alvo.split_once('?').unwrap().1;
                assert_eq!(
                    consulta
                        .split('&')
                        .filter(|campo| campo.starts_with("id_grupo_email="))
                        .count(),
                    1
                );
                assert!(consulta.contains("infra_sistema=100000100"));
                assert!(consulta.contains("infra_unidade_atual=110000001"));
                assert!(linha.contains("PHPSESSID=sintetico"));
            }
            feitos_proxy.fetch_add(1, Ordering::SeqCst);
            let mut destino = TcpStream::connect(backend.local_addr().unwrap()).unwrap();
            destino.write_all(&pedido).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            std::io::copy(&mut destino, &mut canal).unwrap();
            canal.flush().unwrap();
        }
    });
    let executar = |args: &[&str]| {
        let antes = feitos.load(Ordering::SeqCst);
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
        if sem_indice {
            comando.env("IES_SEM_INDICE", "1");
        }
        let saida = comando.output().unwrap();
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let contagem = feitos.load(Ordering::SeqCst) - antes;
        (
            serde_json::from_slice::<Value>(&saida.stdout).unwrap(),
            contagem,
        )
    };
    let args = if alterar {
        vec![
            "grupo-email",
            "alterar",
            "007",
            "--nome",
            "Grupo novo",
            "--descricao",
            "Descrição nova",
            "--membro",
            "novo@example.test=Novo",
            "--confirmar",
        ]
    } else {
        vec![
            "grupo-email",
            "criar",
            "--nome",
            "Grupo novo",
            "--descricao",
            "Descrição nova",
            "--membro",
            "novo@example.test=Novo",
            "--confirmar",
        ]
    };
    let (gravado, requisicoes_gravacao) = executar(&args);
    let id = gravado["id"].as_str().unwrap();
    assert!(!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()));
    if alterar {
        assert_eq!(id, "007");
    }
    let (detalhe, requisicoes_obter) = executar(&["grupo-email", "obter", id]);
    assert_eq!(detalhe["id"], id);
    assert_eq!(detalhe["nome"], "Grupo novo");
    assert_eq!(detalhe["emails"][0]["email"], "novo@example.test");
    assert_eq!(requisicoes_gravacao, 6);
    assert_eq!(requisicoes_obter, if sem_indice { 3 } else { 1 });
    tunel.join().unwrap();
    assert_eq!(servidor.join().unwrap(), 1);
    eprintln!(
        "{} → obter; SQLite {}: gravação {} + obter {} = {} requisições",
        if alterar { "alterar" } else { "criar" },
        if sem_indice {
            "desligado"
        } else {
            "inicialmente vazio"
        },
        requisicoes_gravacao,
        requisicoes_obter,
        requisicoes_gravacao + requisicoes_obter
    );
}
