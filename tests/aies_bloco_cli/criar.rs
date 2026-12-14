//! #876: hipótese sintética de prévia, não replay do POST original.
use super::fluxo::{executar_criar_com_escopo, executar_fluxo_modo};
use super::{CENARIO, Cenario, Command, ORIGEM, executar_fluxo, json};
use rusqlite::{Connection, params};

#[test]
fn criar_bloco_previa_nao_grava_nem_adivinha_identidade() {
    // RED de gramática antes do TLS; não mascarar a lacuna com timeout.
    let ajuda = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(["bloco", "criar", "--help"])
        .output()
        .unwrap();
    assert!(
        ajuda.status.success(),
        "gramática bloco criar ausente: {}",
        String::from_utf8_lossy(&ajuda.stderr)
    );
    // A descrição já existe no SQLite. A prévia não pode adotar seu ID.
    let (saida, pedidos) = executar_fluxo(Cenario::Previa);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["tipo_bloco"], "assinatura");
    assert_eq!(valor["descricao"], "Despachos de teste");
    assert_eq!(valor["grupo_padrao"], "null");
    assert_eq!(valor["confirmado"], false);
    assert_eq!(valor["alterado"], false);
    assert!(valor.get("bloco").is_none());
    assert!(!valor.to_string().contains("infra_hash"));
    assert!(!valor.to_string().contains("PHPSESSID"));
}

pub(super) fn conferir_sqlite(banco: &Connection) {
    let (total, inicio, fim): (i64, i64, i64) = banco
        .query_row(
            "SELECT total,inicio,fim FROM sim_bloco_pagina
             WHERE origem=?1 AND cenario=?2 AND tipo='assinatura' AND pagina=1",
            params![ORIGEM, CENARIO],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((total, inicio, fim), (3, 1, 3));
    let mut stmt = banco
        .prepare(
            "SELECT numero,estado,descricao FROM sim_bloco_linha
             WHERE origem=?1 AND cenario=?2 AND tipo='assinatura' AND pagina=1
             ORDER BY posicao",
        )
        .unwrap();
    let linhas: Vec<(String, String, String)> = stmt
        .query_map(params![ORIGEM, CENARIO], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(
        linhas,
        vec![
            (
                "2195".to_owned(),
                "Gerado".to_owned(),
                "Despachos de teste".to_owned()
            ),
            (
                "2196".to_owned(),
                "Disponibilizado".to_owned(),
                "Assinaturas pendentes".to_owned()
            ),
            (
                "2197".to_owned(),
                "Gerado".to_owned(),
                "Despachos de teste".to_owned()
            ),
        ]
    );
}

#[test]
fn criar_bloco_confirmado_preserva_homonimo_e_persiste_novo_id() {
    let (saida, pedidos) = executar_fluxo(Cenario::Confirmar);
    let valor = json(&saida);
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], true);
    assert_eq!(valor["bloco"]["numero"], "2197");
    assert_eq!(valor["bloco"]["descricao"], "Despachos de teste");
    assert_eq!(valor["bloco"]["estado"], "Gerado");
    assert!(pedidos[3].starts_with("POST "));
    assert!(pedidos[3].contains("acao=bloco_assinatura_cadastrar"));
    assert!(pedidos[5].contains("acao=bloco_assinatura_listar"));
}

#[test]
fn criar_bloco_com_escopo_frio_rele_a_lista_sem_reabrir_controle() {
    let (saida, pedidos) = executar_criar_com_escopo(false);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["bloco"]["numero"], "2197");
    assert_eq!(valor["confirmado"], true);
    assert_eq!(pedidos.len(), 5);
    assert!(pedidos[0].contains("acao=procedimento_controlar"));
    assert!(pedidos[1].contains("acao=bloco_assinatura_listar"));
    assert!(pedidos[2].contains("acao=bloco_assinatura_cadastrar"));
    assert!(pedidos[3].starts_with("POST "));
    assert!(pedidos[3].contains("acao=bloco_assinatura_cadastrar"));
    assert!(pedidos[4].contains("acao=bloco_assinatura_listar"));
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    for indice in [0, 1, 4] {
        assert!(pedidos[indice].contains("infra_sistema=100000100"));
        assert!(pedidos[indice].contains("infra_unidade_atual=110000001"));
    }
}

#[test]
fn criar_bloco_com_indice_aquecido_rele_a_lista_independentemente() {
    let (saida, pedidos) = executar_criar_com_escopo(true);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["bloco"]["numero"], "2197");
    assert_eq!(valor["confirmado"], true);
    assert_eq!(pedidos.len(), 4);
    assert!(pedidos[0].contains("acao=bloco_assinatura_listar"));
    assert!(pedidos[1].contains("acao=bloco_assinatura_cadastrar"));
    assert!(pedidos[2].starts_with("POST "));
    assert!(pedidos[2].contains("acao=bloco_assinatura_cadastrar"));
    assert!(pedidos[3].contains("acao=bloco_assinatura_listar"));
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    for indice in [0, 3] {
        assert!(pedidos[indice].contains("infra_sistema=100000100"));
        assert!(pedidos[indice].contains("infra_unidade_atual=110000001"));
    }
}

#[test]
fn criar_bloco_confirmar_recusa_lista_parcial_sem_post() {
    let (saida, pedidos) = executar_fluxo(Cenario::RecusarParcial);
    assert!(!saida.status.success());
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn criar_bloco_saida_humana_contem_numero_relido() {
    let (saida, pedidos) = executar_fluxo_modo(Cenario::Confirmar, false);
    assert!(saida.status.success());
    assert_eq!(
        std::str::from_utf8(&saida.stdout).unwrap(),
        "IES: bloco de assinatura 2197 criado e conferido: Despachos de teste.\n"
    );
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
}

#[test]
fn criar_bloco_saida_humana_previa_nao_anuncia_numero() {
    let (saida, pedidos) = executar_fluxo_modo(Cenario::Previa, false);
    assert!(saida.status.success());
    assert_eq!(
        std::str::from_utf8(&saida.stdout).unwrap(),
        "IES: prévia de novo bloco de assinatura: Despachos de teste. Nada gravado.\n"
    );
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn criar_bloco_saida_humana_recusa_sem_anunciar_sucesso() {
    let (saida, pedidos) = executar_fluxo_modo(Cenario::RecusarParcial, false);
    assert!(!saida.status.success());
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn criar_bloco_interno_e_reuniao_confirmado_via_anti_ies() {
    for (tipo_ies, tipo_str, acao_cad, acao_list, numero_esperado, desc) in [
        (
            super::Tipo::Interno,
            "interno",
            "bloco_interno_cadastrar",
            "bloco_interno_listar",
            "3002",
            "Interno teste",
        ),
        (
            super::Tipo::Reuniao,
            "reuniao",
            "bloco_reuniao_cadastrar",
            "bloco_reuniao_listar",
            "4002",
            "Reuniao teste",
        ),
    ] {
        let pasta = super::Pasta::nova();
        let (cert, identidade) = super::certificado(&pasta.0);
        let origem = pasta.privado("origem", ORIGEM);
        let controle = pasta.privado(
            "url",
            &format!(
                "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
                "a".repeat(64)
            ),
        );
        let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
        let servidor = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let endereco = servidor.local_addr().unwrap();
        let proxy = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let porta = proxy.local_addr().unwrap().port();
        let num_inicial = if tipo_ies == super::Tipo::Interno {
            "3001"
        } else {
            "4001"
        };
        let sim = std::thread::spawn(move || {
            let mut banco = Connection::open_in_memory().unwrap();
            super::banco_cassettes::iniciar(&banco).unwrap();
            let instalacao = super::Instalacao::interpretar(ORIGEM).unwrap();
            super::banco_cassettes::guardar(
                &mut banco,
                CENARIO,
                &super::ControleResumido {
                    instalacao: instalacao.clone(),
                    unidade: super::UnidadeExibida::nova("TESTE").unwrap(),
                    recebidos: super::TabelaObservada::<super::Linha>::nova(Some(0), None, vec![])
                        .unwrap(),
                    gerados: super::TabelaObservada::<super::Linha>::nova(Some(0), None, vec![])
                        .unwrap(),
                },
            )
            .unwrap();
            super::blocos::guardar_na_pagina(
                &mut banco,
                &instalacao,
                CENARIO,
                1,
                &super::Pagina {
                    tipo: tipo_ies,
                    total: 1,
                    faixa: Some((1, 1)),
                    linhas: vec![super::LinhaBloco {
                        numero: num_inicial.into(),
                        estado: "Gerado".into(),
                        descricao: "Inicial".into(),
                    }],
                },
            )
            .unwrap();
            for _ in 0..5 {
                let mut fluxo = super::aceitar(&servidor);
                super::atender_http(&mut fluxo, Some((&banco, &instalacao, CENARIO))).unwrap();
            }
        });
        let tunel = super::iniciar_tunel(proxy, identidade, endereco, 5);
        let saida = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args([
                "--json",
                "bloco",
                "criar",
                "--tipo",
                tipo_str,
                "--descricao",
                desc,
                "--confirmar",
            ])
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env("IES_SEM_INDICE", "1")
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .env_remove("IES_INDICE_FILE")
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "stderr={}\nstdout={}",
            String::from_utf8_lossy(&saida.stderr),
            String::from_utf8_lossy(&saida.stdout)
        );
        let pedidos = tunel.join().unwrap();
        sim.join().unwrap();
        let valor = json(&saida);
        assert_eq!(valor["tipo_bloco"], tipo_str);
        assert_eq!(valor["confirmado"], true);
        assert_eq!(valor["bloco"]["numero"], numero_esperado);
        assert_eq!(valor["bloco"]["tipo"], tipo_str);
        assert!(pedidos[3].starts_with("POST "));
        assert!(pedidos[3].contains(acao_cad));
        assert!(pedidos[4].contains(acao_list));
    }
}

#[test]
fn criar_bloco_com_grupo_e_para_confirma_e_recusa_interno_com_para() {
    let pasta = super::Pasta::nova();
    let recusa = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "bloco",
            "criar",
            "--tipo",
            "interno",
            "--descricao",
            "Interno invalido",
            "--para",
            "DESTINO",
        ])
        .output()
        .unwrap();
    assert!(!recusa.status.success());
    assert!(
        String::from_utf8_lossy(&recusa.stderr).contains("BlocoInternoNaoTemDestinos"),
        "{}",
        String::from_utf8_lossy(&recusa.stderr)
    );

    let (cert, identidade) = super::certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let proxy = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let sim = std::thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        super::banco_cassettes::iniciar(&banco).unwrap();
        let instalacao = super::Instalacao::interpretar(ORIGEM).unwrap();
        super::banco_cassettes::guardar(
            &mut banco,
            CENARIO,
            &super::ControleResumido {
                instalacao: instalacao.clone(),
                unidade: super::UnidadeExibida::nova("TESTE").unwrap(),
                recebidos: super::TabelaObservada::<super::Linha>::nova(Some(0), None, vec![])
                    .unwrap(),
                gerados: super::TabelaObservada::<super::Linha>::nova(Some(0), None, vec![])
                    .unwrap(),
            },
        )
        .unwrap();
        super::blocos::guardar_na_pagina(
            &mut banco,
            &instalacao,
            CENARIO,
            1,
            &super::Pagina {
                tipo: super::Tipo::Assinatura,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![super::LinhaBloco {
                    numero: "2196".into(),
                    estado: "Gerado".into(),
                    descricao: "Inicial".into(),
                }],
            },
        )
        .unwrap();
        let escopo = iesei::grupos_bloco::Escopo {
            instalacao: &instalacao,
            cenario: CENARIO,
            unidade: "TESTE",
        };
        iesei::grupos_bloco::semear(
            &mut banco,
            escopo,
            &[iesei::grupos_bloco::Grupo {
                id: "11".into(),
                nome: "Contratos".into(),
            }],
        )
        .unwrap();
        banco
            .execute(
                "INSERT INTO sim_grupo_envio_catalogo(origem,cenario,unidade,proximo_id)
                 VALUES(?1,?2,'TESTE',1)",
                params![instalacao.url_base(), CENARIO],
            )
            .unwrap();
        banco
            .execute(
                "INSERT INTO sim_grupo_envio_unidade(origem,cenario,unidade,id_unidade,nome)
                 VALUES(?1,?2,'TESTE','7','DESTINO - Área B')",
                params![instalacao.url_base(), CENARIO],
            )
            .unwrap();
        // Preview (controle + listar + cadastrar + ajax) + Confirm (controle + listar + cadastrar + ajax + post + listar + alterar) = 11
        for _ in 0..11 {
            let mut fluxo = super::aceitar(&servidor);
            super::atender_http(&mut fluxo, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let cad = iesei::bloco_destino_sintetico::ler(&banco, &instalacao, CENARIO, "2197")
            .unwrap()
            .unwrap();
        assert_eq!(cad.grupo, "11");
        assert_eq!(cad.destinos.len(), 1);
        assert_eq!(cad.destinos[0].id, "7");
    });
    let tunel = super::iniciar_tunel(proxy, identidade, endereco, 11);
    let rodar = |confirmar: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args([
            "--json",
            "bloco",
            "criar",
            "--descricao",
            "Com grupo e destino",
            "--grupo",
            "Contratos",
            "--para",
            "DESTINO",
        ]);
        if confirmar {
            cmd.arg("--confirmar");
        }
        cmd.env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env("IES_SEM_INDICE", "1")
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .env_remove("IES_INDICE_FILE")
            .output()
            .unwrap()
    };
    let prev = rodar(false);
    assert!(
        prev.status.success(),
        "prev stderr={}",
        String::from_utf8_lossy(&prev.stderr)
    );
    let pv = json(&prev);
    assert_eq!(pv["confirmado"], false);
    assert_eq!(pv["grupo"], "11");
    assert_eq!(pv["destinos"][0]["id"], "7");

    let conf = rodar(true);
    assert!(
        conf.status.success(),
        "conf stderr={}",
        String::from_utf8_lossy(&conf.stderr)
    );
    let cv = json(&conf);
    assert_eq!(cv["confirmado"], true);
    assert_eq!(cv["grupo"], "11");
    assert_eq!(cv["destinos"][0]["id"], "7");
    assert_eq!(cv["bloco"]["numero"], "2197");

    let pedidos = tunel.join().unwrap();
    sim.join().unwrap();
    assert!(
        pedidos
            .iter()
            .any(|p| p.contains("acao=bloco_assinatura_alterar"))
    );
}
