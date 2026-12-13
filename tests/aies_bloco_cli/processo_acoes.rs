//! Ações de anotar e retirar por processo em blocos interno e de reunião pela CLI real.
use super::*;
use iesei::processos::{self, ProcessoSimulado};

const BLOCO_INT: &str = "101";
const BLOCO_REU: &str = "102";
const NUP: &str = "00001.000001/2026-01";
const NUP2: &str = "00001.000002/2026-06";

fn estado() -> (Connection, Instalacao) {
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
    for (id, nup) in [("501", NUP), ("502", NUP2)] {
        processos::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &ProcessoSimulado {
                id: id.into(),
                numero: nup.into(),
                unidade_origem: "GERA".into(),
                aberto_em: vec!["GERA".into()],
                anotacao_origem: None,
                destinos: vec![],
            },
        )
        .unwrap();
    }
    for (tipo, bloco, itens) in [
        (
            Tipo::Interno,
            BLOCO_INT,
            vec![
                Item {
                    processo: NUP.into(),
                    documento: None,
                    tipo: None,
                    anotacoes: "Inicial".into(),
                },
                Item {
                    processo: NUP2.into(),
                    documento: None,
                    tipo: None,
                    anotacoes: "Vizinho".into(),
                },
            ],
        ),
        (
            Tipo::Reuniao,
            BLOCO_REU,
            vec![Item {
                processo: NUP.into(),
                documento: None,
                tipo: None,
                anotacoes: "Pauta".into(),
            }],
        ),
    ] {
        blocos::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &Pagina {
                tipo,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![LinhaBloco {
                    numero: bloco.into(),
                    estado: "Gerado".into(),
                    descricao: "Bloco processual".into(),
                }],
            },
        )
        .unwrap();
        bloco_detalhe::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &Detalhe {
                tipo,
                numero: bloco.into(),
                total: itens.len(),
                faixa: Some((1, itens.len())),
                itens,
            },
        )
        .unwrap();
    }
    (banco, instalacao)
}

#[test]
fn cli_anota_e_retira_processo_em_blocos_interno_e_reuniao() {
    // 1. interno: anotar previa(4) + anotar confirmar(7) + anotar idempotente(4)
    //    + retirar previa(3) + retirar confirmar(6)
    // 2. reuniao: anotar confirmar(7) + retirar confirmar(6)
    let pedidos_totais = 4 + 7 + 4 + 3 + 6 + 7 + 6;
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
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = estado();
        for _ in 0..pedidos_totais {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let d_int = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Interno, BLOCO_INT)
            .unwrap()
            .unwrap();
        assert_eq!(d_int.itens.len(), 1);
        assert_eq!(d_int.itens[0].processo, NUP2);
        assert_eq!(d_int.itens[0].anotacoes, "Vizinho");
        let d_reu = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Reuniao, BLOCO_REU)
            .unwrap()
            .unwrap();
        assert!(d_reu.itens.is_empty());
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, pedidos_totais);
    let executar_cli = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args(["--json", "--unidade", "GERA", "bloco"])
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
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
            .env_remove("IES_INDICE_FILE");
        cmd.output().unwrap()
    };

    let mut reais = Vec::new();
    // Interno: anotar prévia
    let out = executar_cli(&[
        "anotar",
        BLOCO_INT,
        "--tipo",
        "interno",
        "--processo",
        NUP,
        "--texto",
        "Revisado",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["tipo"], "interno");
    assert_eq!(j["processo"], NUP);
    assert_eq!(j["anotacao_anterior"], "Inicial");
    assert_eq!(j["alterado"], false);

    // Interno: anotar confirmar
    let out = executar_cli(&[
        "anotar",
        BLOCO_INT,
        "--tipo",
        "interno",
        "--processo",
        NUP,
        "--texto",
        "Revisado",
        "--confirmar",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["alterado"], true);
    assert_eq!(j["anotacao"], "Revisado");

    // Interno: anotar idempotente
    let out = executar_cli(&[
        "anotar",
        BLOCO_INT,
        "--tipo",
        "interno",
        "--processo",
        NUP,
        "--texto",
        "Revisado",
        "--confirmar",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["alterado"], false);

    // Interno: retirar prévia e confirmar
    let out = executar_cli(&["retirar", BLOCO_INT, "--tipo", "interno", "--processo", NUP]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["retirado"], false);

    let out = executar_cli(&[
        "retirar",
        BLOCO_INT,
        "--tipo",
        "interno",
        "--processo",
        NUP,
        "--confirmar",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["tipo"], "interno");
    assert_eq!(j["processo"], NUP);
    assert_eq!(j["retirado"], true);

    // Reunião: anotar e retirar com confirmação
    let out = executar_cli(&[
        "anotar",
        BLOCO_REU,
        "--tipo",
        "reuniao",
        "--processo",
        NUP,
        "--texto",
        "Aprovado",
        "--confirmar",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["alterado"], true);

    let out = executar_cli(&[
        "retirar",
        BLOCO_REU,
        "--tipo",
        "reuniao",
        "--processo",
        NUP,
        "--confirmar",
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let j = json(&out);
    reais.push(j["requisicoes"].as_u64().unwrap());
    assert_eq!(j["retirado"], true);
    assert_eq!(reais, [4, 7, 4, 3, 6, 7, 6]);

    // Rejeições de combinação inválida antes da rede
    let err = executar_cli(&[
        "retirar",
        BLOCO_INT,
        "--tipo",
        "assinatura",
        "--processo",
        NUP,
    ]);
    assert!(!err.status.success());
    let err = executar_cli(&[
        "anotar",
        BLOCO_INT,
        "--tipo",
        "interno",
        "--documento",
        "009",
        "--texto",
        "x",
    ]);
    assert!(!err.status.success());

    tunel.join().unwrap();
    simulador.join().unwrap();
}
