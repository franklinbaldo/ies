use super::*;

#[test]
fn opera_no_mesmo_catalogo_da_previa_ate_a_exclusao() {
    let mut recibos = Vec::new();
    for (reusar, catalogo_aquecido) in [(false, false), (true, false), (true, true)] {
        let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
        let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        backend.set_nonblocking(true).unwrap();
        let endereco = backend.local_addr().unwrap();
        let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        proxy.set_nonblocking(true).unwrap();
        let porta = proxy.local_addr().unwrap().port();
        let parar = Arc::new(AtomicBool::new(false));
        let sinal = Arc::clone(&parar);
        let servidor =
            thread::spawn(move || servidor_cadastro(&backend, &sinal, CasoCadastro::Nominal));
        let sinal = Arc::clone(&parar);
        let tunel = thread::spawn(move || {
            proxy_cadastro(&proxy, &sinal, tls_id, endereco, CasoCadastro::Nominal)
        });
        let mut pedidos = Vec::new();
        let mut saidas = Vec::new();
        let mut requisicoes_ciclo = 0;
        if catalogo_aquecido {
            let saida = executar_cli(
                &pasta,
                [&controle, &cookie, &origem, &cert],
                porta,
                &["--json", "--unidade", "TESTE", "marcador", "listar"],
            );
            assert!(saida.status.success(), "aquecimento: {saida:?}");
            let lista: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(lista["requisicoes"], 2);
            assert_eq!(lista["unidade"], "TESTE");
            pedidos.extend([
                "GET procedimento_controlar".to_owned(),
                "GET marcador_listar".to_owned(),
            ]);
        }
        for (verbo, previa, confirmacao) in [
            ("desativar", 2, 5),
            ("reativar", 2, 5),
            ("alterar", 3, 6),
            ("excluir", 3, 5),
        ] {
            for confirmar in [false, true] {
                let mut args = vec![
                    "--json",
                    "--unidade",
                    "TESTE",
                    "marcador",
                    verbo,
                    "--id",
                    "501",
                ];
                if verbo == "alterar" {
                    args.extend(["--nome", "Editado", "--cor", "Branco"]);
                }
                if confirmar {
                    args.push("--confirmar");
                }
                if !reusar {
                    args.push("__sem_indice");
                }
                let quente = reusar && !pedidos.is_empty();
                let saida =
                    executar_cli(&pasta, [&controle, &cookie, &origem, &cert], porta, &args);
                assert!(
                    saida.status.success(),
                    "{saida:?}; {verbo} confirmar={confirmar}"
                );
                let mut r: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
                let requisicoes = if confirmar { confirmacao } else { previa } - u8::from(quente);
                requisicoes_ciclo += u16::from(requisicoes);
                assert_eq!(
                    r["requisicoes"], requisicoes,
                    "{verbo} confirmar={confirmar}"
                );
                assert_eq!(r["previa"], !confirmar);
                assert_eq!(r["unidade"], "TESTE");
                assert_eq!(r["id"], "501");
                let efeito = if verbo == "excluir" {
                    "excluido"
                } else {
                    "alterado"
                };
                assert_eq!(r[efeito], confirmar);
                r.as_object_mut().unwrap().remove("requisicoes");
                saidas.push(r);
                if !quente {
                    pedidos.push("GET procedimento_controlar".to_owned());
                }
                pedidos.push("GET marcador_listar".to_owned());
                if confirmar || matches!(verbo, "alterar" | "excluir") {
                    pedidos.push("GET marcador_alterar".to_owned());
                }
                if confirmar {
                    pedidos.push(format!("POST marcador_{verbo}"));
                    pedidos.push("GET marcador_listar".to_owned());
                    if verbo == "alterar" {
                        pedidos.push("GET marcador_alterar".to_owned());
                    }
                }
            }
        }
        parar.store(true, Ordering::SeqCst);
        let trilha = tunel.join().unwrap();
        let (linhas, seq) = servidor.join().unwrap();
        assert_eq!(trilha, pedidos);
        let requisicoes_totais = match (reusar, catalogo_aquecido) {
            (false, false) => 31,
            (true, false) => 24,
            (true, true) => 25,
            (false, true) => unreachable!(),
        };
        assert_eq!(trilha.len(), requisicoes_totais);
        assert_eq!(
            requisicoes_ciclo,
            match (reusar, catalogo_aquecido) {
                (false, false) => 31,
                (true, false) => 24,
                (true, true) => 23,
                (false, true) => unreachable!(),
            },
            "o aquecimento explícito fica fora do subtotal do ciclo"
        );
        assert_eq!(seq, 502);
        assert_eq!(
            linhas,
            vec![(
                502,
                "OUTRA".into(),
                "Sentinela".into(),
                "0".into(),
                "Original".into(),
                false
            )]
        );
        recibos.push(saidas);
    }
    assert_eq!(recibos[0], recibos[1]);
    assert_eq!(recibos[1], recibos[2]);
}
