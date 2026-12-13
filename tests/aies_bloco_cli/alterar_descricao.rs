//! Alteração de descrição de bloco via CLI real, TLS local, anti-IES e SQLite.
use super::*;

const BLOCO: &str = "7";

fn estado_bloco_7() -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: instalacao.clone(),
            unidade: UnidadeExibida::nova("GERA").unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO.into(),
                estado: "Gerado".into(),
                descricao: "Alvo".into(),
            }],
        },
    )
    .unwrap();
    iesei::bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &iesei::bloco_detalhe::Detalhe {
            tipo: Tipo::Assinatura,
            numero: BLOCO.into(),
            total: 0,
            faixa: None,
            itens: vec![],
        },
    )
    .unwrap();
    for sql in [
        "INSERT INTO sim_bloco_cadastro_sintetico VALUES (?1,?2,'assinatura',?3,'teste')",
        "INSERT INTO sim_bloco_geradora_sintetica VALUES (?1,?2,'assinatura',?3,'GERA')",
    ] {
        banco.execute(sql, [ORIGEM, CENARIO, BLOCO]).unwrap();
    }
    (banco, instalacao)
}

#[test]
fn cli_altera_descricao_e_permanece_idempotente_com_releitura() {
    // Prévia (1 ctrl + 1 lista + 1 alterar = 3)
    // Confirmar (1 ctrl + 1 lista + 1 alterar + 1 detalhe + 1 POST + 1 ctrl + 1 lista + 1 alterar + 1 detalhe = 9)
    // Idempotente (1 ctrl + 1 lista + 1 alterar = 3)
    const PEDIDOS: usize = 3 + 9 + 3;
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = estado_bloco_7();
        for _ in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let lista = blocos::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura)
            .unwrap()
            .unwrap();
        assert_eq!(lista.linhas[0].descricao, "Descrição atualizada");
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);

    let rodar = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(["--json", "--unidade", "GERA", "bloco", "alterar", BLOCO])
            .args(args)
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
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        json(&out)
    };

    let previa = rodar(&["--descricao", "Descrição atualizada"]);
    assert_eq!(previa["bloco"], BLOCO);
    assert_eq!(previa["descricao_anterior"], "Alvo");
    assert_eq!(previa["descricao"], "Descrição atualizada");
    assert_eq!(previa["mudaria"], true);
    assert_eq!(previa["alterado"], false);

    let confirmada = rodar(&["--descricao", "Descrição atualizada", "--confirmar"]);
    assert_eq!(confirmada["bloco"], BLOCO);
    assert_eq!(confirmada["mudaria"], true);
    assert_eq!(confirmada["alterado"], true);

    let idemp = rodar(&["--descricao", "Descrição atualizada", "--confirmar"]);
    assert_eq!(idemp["descricao_anterior"], "Descrição atualizada");
    assert_eq!(idemp["mudaria"], false);
    assert_eq!(idemp["alterado"], false);

    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    assert_eq!(pedidos.len(), PEDIDOS);
}
