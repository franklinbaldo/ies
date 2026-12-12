//! Paginação sintética end-to-end via CLI real, HTTPS local, anti-IES e SQLite.
use super::{
    CENARIO, Command, Connection, ControleResumido, Instalacao, Linha, LinhaBloco, ORIGEM, Pagina,
    Pasta, TabelaObservada, TcpListener, Tipo, UnidadeExibida, aceitar, atender_http,
    banco_cassettes, blocos, certificado, iniciar_tunel, json, thread,
};

fn rodar_cli(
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

fn registrar_paginas_multi_tipo(banco: &mut Connection, instalacao: &Instalacao) {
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
