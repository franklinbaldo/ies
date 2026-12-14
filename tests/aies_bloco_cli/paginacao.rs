//! Paginação sintética end-to-end via CLI real, HTTPS local, anti-IES e SQLite.
use super::{
    CENARIO, Command, Connection, ControleResumido, Instalacao, Linha, LinhaBloco, ORIGEM, Pagina,
    Pasta, TabelaObservada, TcpListener, Tipo, UnidadeExibida, aceitar, atender_http,
    banco_cassettes, blocos, certificado, iniciar_tunel, json, thread,
};

pub(super) fn rodar_cli(
    args: &[&str],
    pasta: &Pasta,
    controle: &std::path::Path,
    cookie: &std::path::Path,
    origem: &std::path::Path,
    cert: &std::path::Path,
    porta: u16,
) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env(
            "IES_INDICE_FILE",
            pasta.0.join("indice").join("ies.sqlite3"),
        )
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_SEM_INDICE")
        .output()
        .expect("binário ies")
}

pub(super) fn registrar_paginas_multi_tipo(banco: &mut Connection, instalacao: &Instalacao) {
    for (pagina, inicio, fim, nums) in [
        (1usize, 1usize, 2usize, ["2195", "2196"]),
        (2, 3, 4, ["2197", "2198"]),
        (3, 5, 6, ["2199", "2200"]),
    ] {
        blocos::guardar_na_pagina(
            banco,
            instalacao,
            CENARIO,
            pagina,
            &Pagina {
                tipo: Tipo::Assinatura,
                total: 6,
                faixa: Some((inicio, fim)),
                linhas: vec![
                    LinhaBloco {
                        numero: nums[0].into(),
                        estado: "Gerado".into(),
                        descricao: format!("Assinatura {pagina}a"),
                    },
                    LinhaBloco {
                        numero: nums[1].into(),
                        estado: "Disponibilizado".into(),
                        descricao: format!("Assinatura {pagina}b"),
                    },
                ],
            },
        )
        .unwrap();
    }
    for (pagina, inicio, fim, nums) in [
        (1usize, 1usize, 2usize, ["4001", "4002"]),
        (2, 3, 4, ["4003", "4004"]),
    ] {
        blocos::guardar_na_pagina(
            banco,
            instalacao,
            CENARIO,
            pagina,
            &Pagina {
                tipo: Tipo::Reuniao,
                total: 4,
                faixa: Some((inicio, fim)),
                linhas: vec![
                    LinhaBloco {
                        numero: nums[0].into(),
                        estado: "Gerado".into(),
                        descricao: format!("Reunião {pagina}a"),
                    },
                    LinhaBloco {
                        numero: nums[1].into(),
                        estado: "Recebido".into(),
                        descricao: format!("Reunião {pagina}b"),
                    },
                ],
            },
        )
        .unwrap();
    }
}

#[test]
fn cli_pagina_tres_assinatura_dois_reuniao_e_recusa_inexistente() {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");

    let pedidos_esperados = 3 + 2 + 1;
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
        banco_cassettes::guardar(
            &mut banco,
            CENARIO,
            &ControleResumido {
                instalacao: instalacao.clone(),
                unidade: UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
                gerados: TabelaObservada::<Linha>::nova(Some(0), None, vec![]).unwrap(),
            },
        )
        .unwrap();
        registrar_paginas_multi_tipo(&mut banco, &instalacao);
        for _ in 0..pedidos_esperados {
            let mut fluxo = aceitar(&servidor);
            atender_http(&mut fluxo, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });

    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, pedidos_esperados);

    let s1 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
            "--pagina",
            "3",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        s1.status.success(),
        "{}",
        String::from_utf8_lossy(&s1.stderr)
    );
    let v1 = json(&s1);
    assert_eq!(v1["requisicoes"], 3);
    assert_eq!(v1["lista"]["faixa_observada"]["inicio"], 5);
    assert_eq!(v1["lista"]["faixa_observada"]["fim"], 6);
    assert_eq!(v1["lista"]["itens"][0]["numero"], "2199");

    let s2 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--tipo",
            "reuniao",
            "--pagina",
            "2",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        s2.status.success(),
        "{}",
        String::from_utf8_lossy(&s2.stderr)
    );
    let v2 = json(&s2);
    assert_eq!(v2["requisicoes"], 2);
    assert_eq!(v2["lista"]["faixa_observada"]["inicio"], 3);
    assert_eq!(v2["lista"]["faixa_observada"]["fim"], 4);
    assert_eq!(v2["lista"]["itens"][0]["numero"], "4003");

    let s3 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--tipo",
            "assinatura",
            "--pagina",
            "4",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(!s3.status.success());
    let err = String::from_utf8_lossy(&s3.stderr);
    assert!(err.contains("PaginaDeBlocosNaoOferecida"), "stderr: {err}");

    let pedidos = tunel.join().expect("túnel");
    simulador.join().expect("simulador");
    assert_eq!(pedidos.len(), pedidos_esperados);
    assert!(pedidos[2].starts_with("POST "));
    assert!(pedidos[4].starts_with("POST "));
    assert!(pedidos[5].starts_with("GET "));
}

#[test]
fn listar_com_filtros_por_estado_grupo_palavras_e_restauracao() {
    let pasta = Pasta::nova();
    let (cert, tls) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!("{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}", "a".repeat(64)),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");

    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let backend_addr = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();

    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    let vazio = TabelaObservada::nova(Some(0), None, Vec::new()).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: vazio.clone(),
            gerados: vazio,
        },
    )
    .unwrap();
    blocos::guardar_na_pagina(
        &mut banco,
        &instalacao,
        CENARIO,
        1,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 4,
            faixa: Some((1, 2)),
            linhas: vec![
                LinhaBloco {
                    numero: "3001".into(),
                    estado: "Gerado".into(),
                    descricao: "Urgente contrato 1".into(),
                },
                LinhaBloco {
                    numero: "3002".into(),
                    estado: "Disponibilizado".into(),
                    descricao: "Folha mensal".into(),
                },
            ],
        },
    )
    .unwrap();
    blocos::guardar_na_pagina(
        &mut banco,
        &instalacao,
        CENARIO,
        2,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 4,
            faixa: Some((3, 4)),
            linhas: vec![
                LinhaBloco {
                    numero: "3003".into(),
                    estado: "Gerado".into(),
                    descricao: "Urgente aditivo 2".into(),
                },
                LinhaBloco {
                    numero: "3004".into(),
                    estado: "Concluído".into(),
                    descricao: "Urgente arquivado".into(),
                },
            ],
        },
    )
    .unwrap();
    iesei::grupos_bloco::semear(
        &mut banco,
        iesei::grupos_bloco::Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: "TESTE",
        },
        &[iesei::grupos_bloco::Grupo {
            id: "41".into(),
            nome: "Contratos".into(),
        }],
    )
    .unwrap();
    iesei::blocos_filtros::associar_grupo(
        &banco,
        &instalacao,
        CENARIO,
        Tipo::Assinatura,
        "3001",
        "41",
    )
    .unwrap();
    iesei::blocos_filtros::associar_grupo(
        &banco,
        &instalacao,
        CENARIO,
        Tipo::Assinatura,
        "3003",
        "41",
    )
    .unwrap();

    // 1) --estado concluido (1+1+1 = 3 com indice frio -> wait: 2 GET + 1 POST filtro + 1 POST restaurar = 4)
    // 2) --grupo Contratos --palavras Urgente --todas (1 GET + 1 POST filtro + 1 POST pg2? (2/page => total 2 on 1 page!) + 1 POST restaurar = 3)
    // 3) --palavras ZZZZ_INEXISTENTE (1 GET + 1 POST filtro + 1 POST restaurar = 3)
    // 4) --grupo Inexistente (1 GET = 1)
    // 5) unfiltered lista (1 GET = 1, comprova filtro restaurado!)
    let total_esperado = 4 + 3 + 3 + 1 + 1;
    let tunel = iniciar_tunel(proxy, tls, backend_addr, total_esperado);
    let simulador = thread::spawn(move || {
        for _ in 0..total_esperado {
            let mut stream = aceitar(&backend);
            atender_http(&mut stream, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
    });

    // 1. Filtrar por estado concluido
    let out1 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--estado",
            "concluido",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        out1.status.success(),
        "{}",
        String::from_utf8_lossy(&out1.stderr)
    );
    let j1 = json(&out1);
    assert_eq!(j1["requisicoes"], 4);
    assert_eq!(j1["lista"]["total_declarado"], 1);
    assert_eq!(j1["lista"]["itens"][0]["numero"], "3004");

    // 2. Filtrar por grupo (nome) + palavras + --todas
    let out2 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--grupo",
            "Contratos",
            "--palavras",
            "Urgente",
            "--todas",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        out2.status.success(),
        "{}",
        String::from_utf8_lossy(&out2.stderr)
    );
    let j2 = json(&out2);
    assert_eq!(j2["requisicoes"], 3);
    assert_eq!(j2["lista"]["total_declarado"], 2);
    let nums: Vec<_> = j2["lista"]["itens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["numero"].as_str().unwrap())
        .collect();
    assert_eq!(nums, ["3001", "3003"]);

    // 3. Filtro sem resultados -> Nenhum registro encontrado.
    let out3 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--palavras",
            "ZZZZ_INEXISTENTE",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        out3.status.success(),
        "{}",
        String::from_utf8_lossy(&out3.stderr)
    );
    let j3 = json(&out3);
    assert_eq!(j3["requisicoes"], 3);
    assert_eq!(j3["lista"]["total_declarado"], 0);
    assert_eq!(j3["lista"]["itens"], serde_json::json!([]));

    // 4. Grupo desconhecido falha antes do POST
    let out4 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "listar",
            "--grupo",
            "Inexistente",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(!out4.status.success());
    assert!(
        String::from_utf8_lossy(&out4.stderr).contains("GrupoDeBlocoNaoEncontrado"),
        "{}",
        String::from_utf8_lossy(&out4.stderr)
    );

    // 5. Leitura normal após filtros confirma que a sessão foi restaurada
    let out5 = rodar_cli(
        &["--json", "--unidade", "TESTE", "bloco", "listar"],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        out5.status.success(),
        "{}",
        String::from_utf8_lossy(&out5.stderr)
    );
    let j5 = json(&out5);
    assert_eq!(j5["requisicoes"], 1);
    assert_eq!(j5["lista"]["total_declarado"], 4);

    let pedidos = tunel.join().expect("túnel");
    simulador.join().expect("simulador");
    assert_eq!(pedidos.len(), total_esperado);
}
