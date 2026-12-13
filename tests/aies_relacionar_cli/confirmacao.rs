//! Confirmações da CLI IES contra anti-IES e SQLite no mesmo ensaio TLS local.
//! O servidor sintético não autoriza afirmar paridade com o SEI real.
use super::*;

fn saida_json(saida: &Output) -> serde_json::Value {
    serde_json::from_slice(&saida.stdout).expect("saída JSON")
}

#[test]
fn previa_humana_indica_como_confirmar_sem_alterar_o_vinculo() {
    let (saida, eventos, vinculos) = executar_com(false, false, false, Modo::PreviaHumana);
    assert!(saida.status.success(), "{saida:?}");
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains("Para aplicar, repita o comando com --confirmar."));
    assert!(
        !eventos
            .iter()
            .any(|evento| evento == "POST procedimento_relacionar")
    );
    assert_eq!(vinculos, 0);
}

#[test]
fn bdd_258_02_adicionar_confirmado_por_cli_com_post_unico_e_releitura() {
    let (saida, eventos, vinculos) = executar_com(false, false, false, Modo::ConfirmarAdicao);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "saída: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = saida_json(&saida);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(valor["sem_efeito"], false);
    assert_eq!(valor["requisicoes"].as_u64(), Some(eventos.len() as u64));
    assert_eq!(vinculos, 1, "POST altera o SQLite compartilhado");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| *e == "POST procedimento_relacionar")
            .count(),
        1
    );
    let gravacao = eventos
        .iter()
        .position(|e| e == "POST procedimento_relacionar")
        .unwrap();
    assert_eq!(eventos[gravacao + 1], "GET procedimento_relacionar");
}

#[test]
fn bdd_258_03_remover_confirmado_por_cli_com_post_unico_e_releitura() {
    let (saida, eventos, vinculos) = executar_com(true, false, false, Modo::ConfirmarRemocao);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "saída: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = saida_json(&saida);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["remover"], true);
    assert_eq!(valor["sem_efeito"], false);
    assert_eq!(valor["requisicoes"].as_u64(), Some(eventos.len() as u64));
    assert_eq!(vinculos, 0, "remoção bilateral no SQLite");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| *e == "POST procedimento_excluir_relacionamento")
            .count(),
        1
    );
    let gravacao = eventos
        .iter()
        .position(|e| e == "POST procedimento_excluir_relacionamento")
        .unwrap();
    assert_eq!(eventos[gravacao + 1], "GET procedimento_relacionar");
}

#[test]
fn bdd_258_04_post_aceite_inconclusivo_nao_gera_sucesso_nem_retry() {
    // O anti-IES altera o banco, mas o proxy responde 200 genérico à CLI.
    // O estado final coincidente não prova aceite causal da confirmação.
    let (saida, eventos, vinculos) = executar_com(false, false, false, Modo::AdicaoSemAceite);
    falha(&saida, "NaoConfirmado");
    assert_eq!(
        vinculos, 1,
        "um POST pode ter alterado o servidor apesar do 200 inconclusivo"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| *e == "POST procedimento_relacionar")
            .count(),
        1
    );
    assert!(
        !eventos
            .iter()
            .skip_while(|e| *e != "POST procedimento_relacionar")
            .skip(1)
            .any(|e| e == "POST procedimento_relacionar")
    );
}

#[test]
fn cli_mede_adicao_e_remocao_apos_consulta_do_processo() {
    let casos = [
        (Modo::Previa, false, 6, 2, None),
        (
            Modo::ConfirmarAdicao,
            false,
            8,
            4,
            Some("POST procedimento_relacionar"),
        ),
        (
            Modo::ConfirmarRemocao,
            true,
            7,
            3,
            Some("POST procedimento_excluir_relacionamento"),
        ),
    ];
    for (modo, inicial, custo_frio, custo_quente, post) in casos {
        let (frio, eventos_frios, vinculos_frios) =
            executar_com_indice(inicial, false, false, modo, false);
        let (quente, eventos_quentes, vinculos_quentes) =
            executar_com_indice(inicial, false, false, modo, true);
        for saida in [&frio, &quente] {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        assert_eq!(
            vinculos_frios,
            usize::from(matches!(modo, Modo::ConfirmarAdicao))
        );
        assert_eq!(vinculos_quentes, vinculos_frios);
        let mut valor_frio = saida_json(&frio);
        let mut valor_quente = saida_json(&quente);
        assert_eq!(eventos_frios.len(), custo_frio, "{eventos_frios:?}");
        assert_eq!(eventos_quentes.len(), custo_quente, "{eventos_quentes:?}");
        assert_eq!(
            valor_frio
                .as_object_mut()
                .unwrap()
                .remove("requisicoes")
                .unwrap(),
            custo_frio
        );
        assert_eq!(
            valor_quente
                .as_object_mut()
                .unwrap()
                .remove("requisicoes")
                .unwrap(),
            custo_quente
        );
        assert_eq!(valor_quente, valor_frio);
        assert_eq!(
            &eventos_frios[..2],
            [
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida"
            ]
        );
        assert_eq!(
            &eventos_frios[2..4],
            ["GET procedimento_trabalhar", "GET procedimento_visualizar"]
        );
        assert_eq!(eventos_quentes, eventos_frios[4..]);
        eprintln!(
            "relacionamentos após consulta: frio={custo_frio}, quente={custo_quente}; HTTP {eventos_quentes:?}"
        );
        if let Some(post) = post {
            let gravacoes = eventos_quentes
                .iter()
                .enumerate()
                .filter(|(_, evento)| *evento == post)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            let [posicao] = gravacoes.as_slice() else {
                panic!("esperado um POST de confirmação: {eventos_quentes:?}");
            };
            assert_eq!(eventos_quentes[*posicao + 1], "GET procedimento_relacionar");
        }
    }
}

#[test]
fn confirma_relacao_apos_previa_na_mesma_sessao() {
    for unidade in [None, Some("TESTE")] {
        for (modo, vinculo, contagem, mutacao) in [
            (
                Modo::ConfirmarAdicao,
                false,
                4,
                "POST procedimento_relacionar",
            ),
            (
                Modo::ConfirmarRemocao,
                true,
                3,
                "POST procedimento_excluir_relacionamento",
            ),
        ] {
            let (saida, trilha, vinculos) = executar_com_aquecimento(
                vinculo,
                false,
                false,
                modo,
                Aquecimento::Relacionamento {
                    unidade,
                    recusar_oferta: false,
                },
            );
            assert!(saida.status.success(), "{saida:?}; {trilha:?}");
            let recibo = saida_json(&saida);
            assert_eq!(recibo["confirmado"], true);
            assert_eq!(recibo["alterado"], true);
            assert_eq!(recibo["requisicoes"], trilha.len());
            assert_eq!(trilha.len(), contagem, "{unidade:?}: {trilha:?}");
            assert_eq!(
                trilha.first().map(String::as_str),
                Some("GET procedimento_relacionar")
            );
            assert_eq!(vinculos, usize::from(!vinculo));
            assert_eq!(trilha.iter().filter(|p| *p == mutacao).count(), 1);
            assert!(
                trilha.ends_with(&[mutacao.to_owned(), "GET procedimento_relacionar".to_owned()])
            );
            eprintln!(
                "relação confirmada: unidade={unidade:?}, mutação={mutacao}, total={contagem}; HTTP {trilha:?}"
            );
        }
    }
}

#[test]
fn oferta_de_relacionamento_recusada_volta_pelo_trabalho_uma_vez() {
    let (saida, trilha, vinculos) = executar_com_aquecimento(
        false,
        false,
        false,
        Modo::ConfirmarAdicao,
        Aquecimento::Relacionamento {
            unidade: Some("TESTE"),
            recusar_oferta: true,
        },
    );
    assert!(saida.status.success(), "{saida:?}; {trilha:?}");
    assert_eq!(vinculos, 1);
    assert_eq!(saida_json(&saida)["requisicoes"], 7);
    assert_eq!(
        trilha,
        [
            "GET procedimento_relacionar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_relacionar",
            "POST protocolo_RI1023",
            "POST procedimento_relacionar",
            "GET procedimento_relacionar",
        ]
    );
}

fn executar_listagem(vinculo_inicial: bool, args: &[&str]) -> (Output, Vec<String>) {
    let pasta = Pasta::nova();
    let (cert, identidade_tls) = identidade(&pasta.0, "sei.test");
    let origem = pasta.privado("origem", ORIGEM);
    let hash_chave = ["infra", "hash"].join("_");
    let url = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{hash_chave}={}",
            "a".repeat(64),
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    escuta.set_nonblocking(true).unwrap();
    let endereco = escuta.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let parar_servidor = Arc::clone(&parar);
    let servidor = thread::spawn(move || {
        let (db, origem) = banco(vinculo_inicial);
        while let Some(mut canal) = aceitar(&escuta, &parar_servidor) {
            atender_http(&mut canal, Some((&db, &origem, CENARIO))).unwrap();
        }
    });
    let eventos = Arc::new(Mutex::new(Vec::<String>::new()));
    let eventos_proxy = Arc::clone(&eventos);
    let parar_proxy = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(identidade_tls).unwrap();
        while let Some(mut tcp) = aceitar(&proxy, &parar_proxy) {
            let (connect, _) = pedido(&mut tcp);
            assert!(connect.starts_with(b"CONNECT sei.test:443 HTTP/1.1\r\n"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (bytes, evento) = pedido(&mut canal);
            let mut backend = TcpStream::connect(endereco).unwrap();
            backend.write_all(&bytes).unwrap();
            backend.shutdown(Shutdown::Write).unwrap();
            let mut resposta = Vec::new();
            backend.read_to_end(&mut resposta).unwrap();
            eventos_proxy.lock().unwrap().push(evento);
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
    });
    let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", &url)
        .env("IES_COOKIE_FILE", &cookie)
        .env("IES_ORIGEM_FILE", &origem)
        .env("SSL_CERT_FILE", &cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env("IES_SEM_INDICE", "1")
        .output()
        .unwrap();
    parar.store(true, Ordering::SeqCst);
    tunel.join().unwrap();
    servidor.join().unwrap();
    let trilha = eventos.lock().unwrap().clone();
    (saida, trilha)
}

#[test]
fn listar_relacionamentos_sem_com_retorna_vazio_e_vinculos_sem_post() {
    let (vazio_out, vazio_trilha) =
        executar_listagem(false, &["--json", "processo", "relacionar", NUP]);
    assert!(vazio_out.status.success(), "{vazio_out:?}");
    let vazio = saida_json(&vazio_out);
    assert_eq!(vazio["nup"], NUP);
    assert_eq!(vazio["total"], 0);
    assert_eq!(vazio["relacionados"], serde_json::json!([]));
    assert_eq!(vazio["requisicoes"], vazio_trilha.len());
    assert!(
        !vazio_trilha.iter().any(|e| matches!(
            e.as_str(),
            "POST procedimento_relacionar"
                | "POST procedimento_excluir_relacionamento"
                | "POST protocolo_RI1023"
        )),
        "{vazio_trilha:?}"
    );

    let (cheio_out, cheio_trilha) =
        executar_listagem(true, &["--json", "processo", "relacionar", NUP]);
    assert!(cheio_out.status.success(), "{cheio_out:?}");
    let cheio = saida_json(&cheio_out);
    assert_eq!(cheio["total"], 1);
    assert_eq!(cheio["relacionados"][0]["nup"], DESTINO);
    assert_eq!(cheio["relacionados"][0]["pode_remover"], true);
    assert!(
        !cheio_trilha.iter().any(|e| matches!(
            e.as_str(),
            "POST procedimento_relacionar"
                | "POST procedimento_excluir_relacionamento"
                | "POST protocolo_RI1023"
        )),
        "{cheio_trilha:?}"
    );

    let (humano_out, _) = executar_listagem(true, &["processo", "relacionar", NUP]);
    assert!(humano_out.status.success());
    let texto = String::from_utf8(humano_out.stdout).unwrap();
    assert!(texto.contains(DESTINO), "{texto}");

    let sem_com_remover = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["processo", "relacionar", NUP, "--remover"])
        .output()
        .unwrap();
    assert_eq!(sem_com_remover.status.code(), Some(2));
    let sem_com_confirmar = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["processo", "relacionar", NUP, "--confirmar"])
        .output()
        .unwrap();
    assert_eq!(sem_com_confirmar.status.code(), Some(2));
}
