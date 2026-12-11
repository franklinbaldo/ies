//! Jornadas completas de leitura e mutação a partir do mesmo catálogo inicial.
use super::*;
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn listar_obter_alterar_reusa_ofertas_e_confere_o_estado() {
    for indice in [false, true] {
        exercitar(indice, Mutacao::Alterar, false);
    }
}

#[test]
fn listar_obter_excluir_reusa_ofertas_e_confere_o_estado() {
    for indice in [false, true] {
        exercitar(indice, Mutacao::Excluir, false);
    }
}

#[test]
fn exclusao_aplicada_com_resposta_de_erro_preserva_causa_e_rele_uma_vez() {
    exercitar(false, Mutacao::Excluir, true);
}

#[derive(Clone, Copy)]
enum Mutacao {
    Alterar,
    Excluir,
}

fn catalogo(reusar: bool) -> Vec<(&'static str, &'static str)> {
    if reusar {
        vec![("GET", LISTAR)]
    } else {
        vec![("GET", CONTROLE), ("GET", LISTAR)]
    }
}

fn roteiro(reusar: bool, mutacao: Mutacao) -> Vec<(&'static str, &'static str)> {
    let mut eventos = vec![("GET", CONTROLE), ("GET", LISTAR)];
    if reusar {
        eventos.push(("GET", CONSULTAR));
    } else {
        eventos.extend([("GET", CONTROLE), ("GET", LISTAR), ("GET", CONSULTAR)]);
    }
    match mutacao {
        Mutacao::Alterar => {
            eventos.extend(catalogo(reusar));
            eventos.push(("GET", ALTERAR));
            eventos.extend(catalogo(reusar));
            eventos.extend([
                ("GET", ALTERAR),
                ("POST", ALTERAR),
                ("GET", LISTAR),
                ("GET", CONSULTAR),
            ]);
        }
        Mutacao::Excluir => {
            eventos.extend(catalogo(reusar));
            eventos.extend(catalogo(reusar));
            eventos.extend([("POST", EXCLUIR), ("GET", LISTAR)]);
        }
    }
    eventos
}

fn exercitar(reusar: bool, mutacao: Mutacao, recusar_post: bool) {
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
    let esperado = roteiro(reusar, mutacao);
    let total = esperado.len();
    let contador = Arc::new(AtomicUsize::new(0));
    let contador_proxy = Arc::clone(&contador);
    let servidor = std::thread::spawn(move || {
        let (banco, instalacao) = preparar();
        banco.execute(
            "INSERT INTO sim_grupo_email VALUES (?1,?2,'TESTE','007','Grupo original','Descrição original')",
            params![ORIGEM, CENARIO],
        ).unwrap();
        banco.execute(
            "INSERT INTO sim_grupo_email_membro VALUES (?1,?2,'TESTE','007',1,'antes@example.test','Anterior')",
            params![ORIGEM, CENARIO],
        ).unwrap();
        for _ in 0..total {
            atender_http(&mut aceitar(&escuta), Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let grupos = banco
            .prepare(
                "SELECT id_grupo,nome,descricao FROM sim_grupo_email WHERE origem=?1 AND cenario=?2 AND unidade='TESTE' ORDER BY id_grupo",
            )
            .unwrap()
            .query_map(params![ORIGEM, CENARIO], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let membros = banco
            .prepare(
                "SELECT email,descricao FROM sim_grupo_email_membro WHERE origem=?1 AND cenario=?2 AND unidade='TESTE' AND id_grupo='007' ORDER BY posicao",
            )
            .unwrap()
            .query_map(params![ORIGEM, CENARIO], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        (grupos, membros)
    });
    let chamadas = std::thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade).unwrap();
        let mut trilha = Vec::new();
        for esperado in esperado {
            let mut tcp = aceitar(&proxy);
            assert_eq!(bancada::pedido(&mut tcp).1, "CONNECT");
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (pedido, metodo, acao) = bancada::pedido(&mut canal);
            assert_eq!((metodo.as_str(), acao.as_str()), esperado);
            contador_proxy.fetch_add(1, Ordering::Relaxed);
            trilha.push(format!("{metodo} {acao}"));
            let mut destino = TcpStream::connect(backend.local_addr().unwrap()).unwrap();
            destino.write_all(&pedido).unwrap();
            destino.shutdown(Shutdown::Write).unwrap();
            if recusar_post && esperado == ("POST", EXCLUIR) {
                let mut resposta = Vec::new();
                destino.read_to_end(&mut resposta).unwrap();
                assert!(resposta.starts_with(b"HTTP/1.1 302"));
                canal
                    .write_all(
                        b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .unwrap();
            } else {
                std::io::copy(&mut destino, &mut canal).unwrap();
            }
            canal.flush().unwrap();
        }
        trilha
    });
    let executar = |args: &[&str]| {
        let antes = contador.load(Ordering::Relaxed);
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
        let saida = comando.output().unwrap();
        let requisicoes = (contador.load(Ordering::Relaxed) - antes) as u64;
        if recusar_post && args.contains(&"--confirmar") {
            assert_eq!(saida.status.code(), Some(1));
            assert!(saida.stdout.is_empty());
            let erro = String::from_utf8_lossy(&saida.stderr);
            assert!(erro.contains("403"), "{erro}");
            assert!(
                erro.contains("Releitura: estado solicitado observado"),
                "{erro}"
            );
            return (Value::Null, requisicoes);
        }
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        (
            serde_json::from_slice::<Value>(&saida.stdout).unwrap(),
            requisicoes,
        )
    };
    let (lista, requisicoes_lista) = executar(&["unidade", "listar-grupos-email"]);
    assert_eq!(lista["itens"][0]["id"], "007");
    assert_eq!(lista["requisicoes"], 2);
    let (detalhe, requisicoes_detalhe) = executar(&["grupo-email", "obter", "007"]);
    assert_eq!(detalhe["nome"], "Grupo original");
    assert_eq!(detalhe["emails"][0]["email"], "antes@example.test");
    let previa;
    let confirmada;
    let requisicoes_previa;
    let requisicoes_confirmacao;
    match mutacao {
        Mutacao::Alterar => {
            let args = [
                "grupo-email",
                "alterar",
                "007",
                "--nome",
                "Grupo novo",
                "--descricao",
                "Descrição nova",
                "--membro",
                "novo@example.test=Novo",
            ];
            let (recibo, contagem) = executar(&args);
            previa = recibo;
            requisicoes_previa = contagem;
            assert_eq!(previa["alvo"], "007");
            assert!(previa.get("id").is_none());
            let mut confirmar = args.to_vec();
            confirmar.push("--confirmar");
            let (recibo, contagem) = executar(&confirmar);
            confirmada = recibo;
            requisicoes_confirmacao = contagem;
            assert_eq!(confirmada["id"], "007");
            assert_eq!(confirmada["nome"], "Grupo novo");
        }
        Mutacao::Excluir => {
            let (recibo, contagem) = executar(&["grupo-email", "excluir", "007"]);
            previa = recibo;
            requisicoes_previa = contagem;
            assert_eq!(previa["id"], "007");
            assert_eq!(previa["excluido"], false);
            let (recibo, contagem) = executar(&["grupo-email", "excluir", "007", "--confirmar"]);
            confirmada = recibo;
            requisicoes_confirmacao = contagem;
            if recusar_post {
                assert!(confirmada.is_null());
            } else {
                assert_eq!(confirmada["id"], "007");
                assert_eq!(confirmada["excluido"], true);
            }
        }
    }
    let trilha = chamadas.join().unwrap();
    assert_eq!(
        trilha.iter().filter(|e| e.starts_with("POST ")).count(),
        1,
        "a prévia não pode mutar e a confirmação envia uma vez: {trilha:?}"
    );
    let (grupos, membros) = servidor.join().unwrap();
    match mutacao {
        Mutacao::Alterar => {
            assert_eq!(
                grupos,
                [("007".into(), "Grupo novo".into(), "Descrição nova".into())]
            );
            assert_eq!(membros, [("novo@example.test".into(), "Novo".into())]);
        }
        Mutacao::Excluir => {
            assert!(grupos.is_empty());
            assert!(membros.is_empty());
        }
    }
    let (esperado, total): ([u64; 4], u64) = match (mutacao, reusar) {
        (Mutacao::Alterar, false) => ([2, 3, 3, 6], 14),
        (Mutacao::Alterar, true) => ([2, 1, 2, 5], 10),
        (Mutacao::Excluir, false) => ([2, 3, 2, 4], 11),
        (Mutacao::Excluir, true) => ([2, 1, 1, 3], 7),
    };
    let contagens = [
        requisicoes_lista,
        requisicoes_detalhe,
        requisicoes_previa,
        requisicoes_confirmacao,
    ];
    assert_eq!(contagens, esperado, "HTTP {trilha:?}");
    assert_eq!(contagens.iter().sum::<u64>(), total);
    eprintln!(
        "{}; índice {}: {:?} = {} requisições; HTTP {trilha:?}",
        match mutacao {
            Mutacao::Alterar => "listar → obter → alterar",
            Mutacao::Excluir => "listar → obter → excluir",
        },
        if reusar {
            "inicialmente vazio"
        } else {
            "desligado"
        },
        contagens,
        total
    );
}
