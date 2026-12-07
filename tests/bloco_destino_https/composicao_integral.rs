//! Ciclo sintético de um bloco novo na geradora, sem vínculos receptores inferidos.
use super::*;
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::editor_documento::{Oferta, registrar_oferta};
use std::num::NonZeroU32;

const DOC: &str = "0011519";

#[test]
fn criar_incluir_destino_e_disponibilizar_sem_semear_id() {
    executar_ciclo(false, false);
}

#[test]
fn criar_distribuir_cancelar_redistribuir_e_devolver_com_rota_explicita() {
    executar_ciclo(true, false);
}

#[test]
fn cancelar_acrescentar_destino_redistribuir_e_devolver_em_duas_unidades() {
    executar_ciclo(true, true);
}

fn executar_ciclo(multiunidade: bool, adicional: bool) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={HASH}"),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let porta = escuta.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let receptora = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let unidade_atual = Arc::clone(&receptora);
    let servidor = thread::spawn(move || {
        let (mut db, instalacao) = banco(Caso::Confirmar);
        if multiunidade {
            use iesei::observacao::{TabelaObservada, UnidadeExibida};
            use iesei::{banco_cassettes, blocos};
            let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
            banco_cassettes::guardar(
                &mut db,
                "receptora",
                &banco_cassettes::ControleResumido {
                    instalacao: instalacao.clone(),
                    unidade: UnidadeExibida::nova("DESTINO").unwrap(),
                    recebidos: vazia.clone(),
                    gerados: vazia,
                },
            )
            .unwrap();
            blocos::guardar(
                &mut db,
                &instalacao,
                "receptora",
                &blocos::Pagina {
                    tipo: blocos::Tipo::Assinatura,
                    total: 0,
                    faixa: None,
                    linhas: vec![],
                },
            )
            .unwrap();
            db.execute(
                "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'destino','7','receptora')",
                [ORIGEM],
            )
            .unwrap();
            if adicional {
                let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
                banco_cassettes::guardar(
                    &mut db,
                    "segunda",
                    &banco_cassettes::ControleResumido {
                        instalacao: instalacao.clone(),
                        unidade: UnidadeExibida::nova("SEGUNDA").unwrap(),
                        recebidos: vazia.clone(),
                        gerados: vazia,
                    },
                )
                .unwrap();
                blocos::guardar(
                    &mut db,
                    &instalacao,
                    "segunda",
                    &blocos::Pagina {
                        tipo: blocos::Tipo::Assinatura,
                        total: 0,
                        faixa: None,
                        linhas: vec![],
                    },
                )
                .unwrap();
                db.execute(
                    "INSERT INTO sim_bloco_rota_sintetica VALUES(?1,'destino','007','segunda')",
                    [ORIGEM],
                )
                .unwrap();
                db.execute(
                    "INSERT INTO sim_grupo_envio_unidade VALUES(?1,'destino','ORIGEM','007','SEGUNDA - Área C')",
                    [ORIGEM],
                )
                .unwrap();
            }
        }
        documento_versoes::guardar(
            &mut db,
            "destino",
            &DocumentoSimulado {
                instalacao: instalacao.clone(),
                id_documento: "42".into(),
                id_procedimento: "7".into(),
                numero_processo: "00001.000001/2026-01".into(),
                numero: DOC.into(),
                tipo: "Despacho".into(),
                revisoes: vec![
                    Revisao {
                        versao: NonZeroU32::new(1).unwrap(),
                        usuario: "Ana".into(),
                        unidade: "ORIGEM".into(),
                        modificacao: "01/11/2026".into(),
                        html_corpo: "<p>Primeira redação</p>".into(),
                    },
                    Revisao {
                        versao: NonZeroU32::new(3).unwrap(),
                        usuario: "Bia".into(),
                        unidade: "ORIGEM".into(),
                        modificacao: "03/11/2026".into(),
                        html_corpo: "<p>Terceira redação</p>".into(),
                    },
                ],
            },
        )
        .unwrap();
        registrar_oferta(
            &db,
            &instalacao,
            "destino",
            "42",
            Oferta {
                editavel: true,
                assinaturas: 0,
            },
        )
        .unwrap();
        let antes = snapshot(&db);
        let vizinhos_antes = foto_auxiliar(&db);
        let mut ofertas = Vec::new();
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        let mut alteracoes = Vec::new();
        let mut disponibilizacoes = Vec::new();
        loop {
            let mut tcp = match escuta.accept() {
                Ok((tcp, peer)) => {
                    assert!(peer.ip().is_loopback());
                    tcp
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if sinal.load(Ordering::SeqCst) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => panic!("accept: {e}"),
            };
            tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
            let (connect, _, _) = bancada::pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, metodo, _) = bancada::pedido(&mut canal);
            let texto = std::str::from_utf8(&bytes).unwrap();
            let (cab, corpo) = texto.split_once("\r\n\r\n").unwrap();
            let alvo = cab
                .lines()
                .next()
                .unwrap()
                .split_whitespace()
                .nth(1)
                .unwrap();
            if metodo == "POST" && alvo.contains("acao=bloco_assinatura_alterar&") {
                let campos: Vec<_> = form_urlencoded::parse(corpo.as_bytes()).collect();
                assert!(
                    campos
                        .iter()
                        .any(|(k, v)| k == "selGrupoBloco" && v == "null")
                );
                alteracoes.push(
                    campos
                        .iter()
                        .find(|(k, _)| k == "hdnIdBloco")
                        .unwrap()
                        .1
                        .to_string(),
                );
            }
            if metodo == "POST" && alvo.contains("acao=bloco_assinatura_disponibilizar_sintetico&")
            {
                let campos: Vec<_> = form_urlencoded::parse(corpo.as_bytes()).collect();
                disponibilizacoes.push(
                    campos
                        .iter()
                        .find(|(k, _)| k == "hdnIdBloco")
                        .unwrap()
                        .1
                        .to_string(),
                );
            }
            let oferta =
                metodo == "GET" && alvo.contains("acao=bloco_assinatura_disponibilizar_sintetico&");
            let mudancas: i64 = db
                .query_row("SELECT total_changes()", [], |r| r.get(0))
                .unwrap();
            let cenario = match unidade_atual.load(Ordering::SeqCst) {
                1 => "receptora",
                2 => "segunda",
                _ => "destino",
            };
            let resposta = encaminhar_cenario(&db, &instalacao, cenario, bytes);
            if oferta {
                let depois: i64 = db
                    .query_row("SELECT total_changes()", [], |r| r.get(0))
                    .unwrap();
                ofertas.push((resposta.starts_with(b"HTTP/1.1 200 "), depois - mudancas));
            }
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        let depois = snapshot(&db);
        let vizinhos_depois: Vec<_> = foto_auxiliar(&db)
            .into_iter()
            .filter(|r| r.0 == "2195" || r.0 == "9999")
            .collect();
        assert_eq!(vizinhos_antes, vizinhos_depois);
        (
            db,
            instalacao,
            antes,
            depois,
            alteracoes,
            disponibilizacoes,
            ofertas,
        )
    });
    let executar = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap()
    };
    let criado = executar(&[
        "--json",
        "bloco",
        "criar",
        "--descricao",
        "Novo bloco",
        "--confirmar",
    ]);
    let valor: Value = serde_json::from_slice(&criado.stdout).unwrap_or(Value::Null);
    let novo = valor["bloco"]["numero"].as_str().unwrap_or("0");
    let alterado = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "alterar",
        novo,
        "--para",
        "DESTINO",
        "--confirmar",
    ]);
    let incluido = executar(&[
        "--json",
        "bloco",
        "incluir",
        novo,
        "--documento",
        DOC,
        "--confirmar",
    ]);
    let previa = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "disponibilizar",
        novo,
    ]);
    let disponivel = executar(&[
        "--json",
        "--unidade",
        "ORIGEM",
        "bloco",
        "disponibilizar",
        novo,
        "--confirmar",
    ]);
    if multiunidade {
        if adicional {
            recusar_destino_disponibilizado(&executar, novo);
        }
        for operacao in ["cancelar-disponibilizacao", "disponibilizar"] {
            if adicional && operacao == "disponibilizar" {
                let extra = executar(&[
                    "--json",
                    "--unidade",
                    "ORIGEM",
                    "bloco",
                    "alterar",
                    novo,
                    "--para",
                    "SEGUNDA",
                    "--confirmar",
                ]);
                assert!(
                    extra.status.success(),
                    "{}",
                    String::from_utf8_lossy(&extra.stderr)
                );
                let v: Value = serde_json::from_slice(&extra.stdout).unwrap();
                assert_eq!(v["bloco"], novo);
                assert_eq!(v["alterado"], true);
            }
            let saida = executar(&[
                "--json",
                "--unidade",
                "ORIGEM",
                "bloco",
                operacao,
                novo,
                "--confirmar",
            ]);
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let v: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(
                v[if operacao == "disponibilizar" {
                    "disponibilizado"
                } else {
                    "cancelado"
                }],
                true
            );
        }
        receptora.store(1, Ordering::SeqCst);
        let devolvido = executar(&[
            "--json",
            "--unidade",
            "DESTINO",
            "bloco",
            "devolver",
            novo,
            "--confirmar",
        ]);
        assert!(
            devolvido.status.success(),
            "{}",
            String::from_utf8_lossy(&devolvido.stderr)
        );
        let v: Value = serde_json::from_slice(&devolvido.stdout).unwrap();
        assert_eq!(v["bloco"]["numero"], novo);
        assert_eq!(v["alterado"], true);
        if adicional {
            receptora.store(2, Ordering::SeqCst);
            let segundo = executar(&[
                "--json",
                "--unidade",
                "SEGUNDA",
                "bloco",
                "devolver",
                novo,
                "--confirmar",
            ]);
            assert!(
                segundo.status.success(),
                "{}",
                String::from_utf8_lossy(&segundo.stderr)
            );
            let v: Value = serde_json::from_slice(&segundo.stdout).unwrap();
            assert_eq!(v["bloco"]["numero"], novo);
            assert_eq!(v["alterado"], true);
        }
    }
    parar.store(true, Ordering::SeqCst);
    let (db, instalacao, antes, depois, alteracoes, disponibilizacoes, ofertas) =
        servidor.join().unwrap();
    assert!(
        criado.status.success(),
        "{}",
        String::from_utf8_lossy(&criado.stderr)
    );
    assert_eq!(novo, "10000");
    assert!(
        alterado.status.success(),
        "{}",
        String::from_utf8_lossy(&alterado.stderr)
    );
    let recibo: Value = serde_json::from_slice(&alterado.stdout).unwrap();
    assert_eq!(recibo["bloco"], novo);
    assert_eq!(recibo["atuais"], json!([]));
    assert_eq!(recibo["alterado"], true);
    assert_eq!(
        alteracoes,
        vec![novo.to_owned(); 1 + usize::from(adicional)]
    );
    let mut esperado = antes;
    esperado.insert(0, (0, novo.into(), "7".into(), "DESTINO - Área & B".into()));
    if adicional {
        esperado.insert(1, (1, novo.into(), "007".into(), "SEGUNDA - Área C".into()));
    }
    assert_eq!(depois, esperado);
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &instalacao, "destino", novo)
        .unwrap()
        .unwrap();
    assert_eq!(cadastro.grupo, "null");
    assert_eq!(cadastro.descricao, "Novo bloco");
    assert_eq!(cadastro.destinos.len(), 1 + usize::from(adicional));
    let geradora: String = db.query_row(
        "SELECT unidade FROM sim_bloco_geradora_sintetica WHERE origem=?1 AND cenario='destino' AND numero=?2",
        rusqlite::params![ORIGEM, novo], |r| r.get(0)
    ).unwrap();
    assert_eq!(geradora, "ORIGEM");
    for saida in [&incluido, &previa, &disponivel] {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let inclusao: Value = serde_json::from_slice(&incluido.stdout).unwrap();
    assert_eq!(inclusao["confirmado"], true);
    assert_eq!(inclusao["presente_antes"], false);
    assert_eq!(inclusao["presente_depois"], true);
    assert_eq!(inclusao["alterado"], true);
    for (saida, confirmado) in [(&previa, false), (&disponivel, true)] {
        let v: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(
            v,
            json!({"bloco":novo,"unidade":"ORIGEM","antes":"Gerado","pretendido":"Disponibilizado","disponibilizado":confirmado})
        );
    }
    let quantidade = if multiunidade { 2 } else { 1 };
    assert_eq!(disponibilizacoes, vec![novo.to_owned(); quantidade]);
    assert_eq!(ofertas, vec![(true, 0); quantidade + 1]);
    use iesei::blocos::Tipo;
    let detalhe = iesei::bloco_detalhe::ler(&db, &instalacao, "destino", Tipo::Assinatura, novo)
        .unwrap()
        .unwrap();
    assert_eq!(detalhe.total, 1);
    assert_eq!(detalhe.itens[0].documento.as_deref(), Some(DOC));
    let lista = iesei::blocos::ler(&db, &instalacao, "destino", Tipo::Assinatura)
        .unwrap()
        .unwrap();
    let estados: Vec<_> = lista
        .linhas
        .iter()
        .map(|l| (l.numero.as_str(), l.estado.as_str()))
        .collect();
    assert_eq!(
        estados,
        vec![
            ("2195", "Gerado"),
            ("9999", "Gerado"),
            (
                novo,
                if multiunidade {
                    "Retornado"
                } else {
                    "Disponibilizado"
                }
            )
        ]
    );
    let vinculos: i64 = db.query_row(
        "SELECT count(*) FROM sim_bloco_vinculo_sintetico WHERE origem=?1 AND gerador='destino' AND numero=?2",
        rusqlite::params![ORIGEM, novo], |r| r.get(0)
    ).unwrap();
    assert_eq!(vinculos, i64::from(multiunidade) + i64::from(adicional));
    if adicional {
        let retornado: i64 = db.query_row(
            "SELECT retornado FROM sim_bloco_vinculo_sintetico WHERE origem=?1 AND gerador='destino' AND receptor='segunda' AND numero=?2 AND destino='007'",
            rusqlite::params![ORIGEM, novo], |r| r.get(0)
        ).unwrap();
        assert_eq!(retornado, 1);
        assert!(
            iesei::blocos::ler(&db, &instalacao, "segunda", Tipo::Assinatura)
                .unwrap()
                .unwrap()
                .linhas
                .is_empty()
        );
        assert!(
            iesei::bloco_detalhe::ler(&db, &instalacao, "segunda", Tipo::Assinatura, novo)
                .unwrap()
                .is_none()
        );
    }
    if multiunidade {
        let retornado: i64 = db.query_row(
            "SELECT retornado FROM sim_bloco_vinculo_sintetico WHERE origem=?1 AND gerador='destino' AND receptor='receptora' AND numero=?2 AND destino='7'",
            rusqlite::params![ORIGEM, novo], |r| r.get(0)
        ).unwrap();
        assert_eq!(retornado, 1);
        assert!(
            iesei::blocos::ler(&db, &instalacao, "receptora", Tipo::Assinatura)
                .unwrap()
                .unwrap()
                .linhas
                .is_empty()
        );
        assert!(
            iesei::bloco_detalhe::ler(&db, &instalacao, "receptora", Tipo::Assinatura, novo)
                .unwrap()
                .is_none()
        );
    }
}
