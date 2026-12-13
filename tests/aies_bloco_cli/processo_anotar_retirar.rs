//! Anotação e retirada processual em blocos internos e de reunião via CLI real.
use super::*;
use iesei::processos::{self, ProcessoSimulado};

const BLOCO_INTERNO: &str = "050";
const BLOCO_REUNIAO: &str = "060";
const BLOCO_ASSINATURA: &str = "007";
const BLOCO_AMBIGUO: &str = "099";
const NUP_ALVO: &str = "00001.000001/2026-01";
const NUP_VIZINHO: &str = "00001.000002/2026-01";
const TEXTO: &str = "  Pauta revisada\nCom urgência  ";

fn estado(com_ambiguo: bool) -> (Connection, Instalacao) {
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
    for (id, nup) in [("1001", NUP_ALVO), ("1002", NUP_VIZINHO)] {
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
    blocos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 1,
            faixa: Some((1, 1)),
            linhas: vec![LinhaBloco {
                numero: BLOCO_ASSINATURA.into(),
                estado: "Gerado".into(),
                descricao: "Assinatura".into(),
            }],
        },
    )
    .unwrap();
    bloco_detalhe::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &Detalhe {
            tipo: Tipo::Assinatura,
            numero: BLOCO_ASSINATURA.into(),
            total: 1,
            faixa: Some((1, 1)),
            itens: vec![Item {
                processo: NUP_ALVO.into(),
                documento: Some("009".into()),
                tipo: Some("Ofício".into()),
                anotacoes: String::new(),
            }],
        },
    )
    .unwrap();
    let mut internos = vec![LinhaBloco {
        numero: BLOCO_INTERNO.into(),
        estado: "Gerado".into(),
        descricao: "Interno".into(),
    }];
    let mut reunioes = vec![LinhaBloco {
        numero: BLOCO_REUNIAO.into(),
        estado: "Gerado".into(),
        descricao: "Reunião".into(),
    }];
    if com_ambiguo {
        internos.push(LinhaBloco {
            numero: BLOCO_AMBIGUO.into(),
            estado: "Gerado".into(),
            descricao: "Ambíguo I".into(),
        });
        reunioes.push(LinhaBloco {
            numero: BLOCO_AMBIGUO.into(),
            estado: "Gerado".into(),
            descricao: "Ambíguo R".into(),
        });
    }
    for (tipo, linhas) in [(Tipo::Interno, internos), (Tipo::Reuniao, reunioes)] {
        let total = linhas.len();
        blocos::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &Pagina {
                tipo,
                total,
                faixa: Some((1, total)),
                linhas,
            },
        )
        .unwrap();
    }
    for (tipo, numero) in [
        (Tipo::Interno, BLOCO_INTERNO),
        (Tipo::Reuniao, BLOCO_REUNIAO),
    ] {
        bloco_detalhe::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &Detalhe {
                tipo,
                numero: numero.into(),
                total: 2,
                faixa: Some((1, 2)),
                itens: vec![
                    Item {
                        processo: NUP_ALVO.into(),
                        documento: None,
                        tipo: None,
                        anotacoes: "Original".into(),
                    },
                    Item {
                        processo: NUP_VIZINHO.into(),
                        documento: None,
                        tipo: None,
                        anotacoes: "Preservar".into(),
                    },
                ],
            },
        )
        .unwrap();
    }
    if com_ambiguo {
        for tipo in [Tipo::Interno, Tipo::Reuniao] {
            bloco_detalhe::guardar(
                &mut banco,
                &instalacao,
                CENARIO,
                &Detalhe {
                    tipo,
                    numero: BLOCO_AMBIGUO.into(),
                    total: 1,
                    faixa: Some((1, 1)),
                    itens: vec![Item {
                        processo: NUP_ALVO.into(),
                        documento: None,
                        tipo: None,
                        anotacoes: String::new(),
                    }],
                },
            )
            .unwrap();
        }
    }
    (banco, instalacao)
}

struct Ambiente<'a> {
    pasta: &'a Pasta,
    cert: &'a Path,
    porta: u16,
    controle: &'a Path,
    cookie: &'a Path,
    origem: &'a Path,
}

fn rodar_cli(amb: &Ambiente<'_>, com_indice: bool, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
    cmd.args(["--json", "--unidade", "GERA", "bloco"])
        .args(args)
        .env("IES_URL_CONTROLE_FILE", amb.controle)
        .env("IES_COOKIE_FILE", amb.cookie)
        .env("IES_ORIGEM_FILE", amb.origem)
        .env("SSL_CERT_FILE", amb.cert)
        .env("https_proxy", format!("http://127.0.0.1:{}", amb.porta))
        .env("HOME", &amb.pasta.0)
        .env_remove("HTTPS_PROXY")
        .env_remove("all_proxy")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_SEM_INDICE")
        .env_remove("IES_INDICE_FILE");
    if com_indice {
        cmd.env(
            "IES_INDICE_FILE",
            amb.pasta.0.join("indice").join("ies.sqlite3"),
        );
    } else {
        cmd.env("IES_SEM_INDICE", "1");
    }
    cmd.output().unwrap()
}

#[test]
fn cli_anota_limpa_e_retira_processo_em_interno_e_reuniao() {
    // Sem índice:
    // Interno: anotar preview (5), anotar confirm (8), limpar confirm (8), retirar preview (4), retirar confirm (7), repetir (4)
    // Reunião: anotar confirm (8), retirar confirm (7), assinatura tipo inadequado (4)
    const PEDIDOS: usize = 5 + 8 + 8 + 4 + 7 + 4 + 8 + 7 + 4;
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
        let (banco, instalacao) = estado(false);
        for _ in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        for (tipo, numero) in [
            (Tipo::Interno, BLOCO_INTERNO),
            (Tipo::Reuniao, BLOCO_REUNIAO),
        ] {
            let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, numero)
                .unwrap()
                .unwrap();
            assert_eq!(detalhe.total, 1);
            assert_eq!(detalhe.itens.len(), 1);
            assert_eq!(detalhe.itens[0].processo, NUP_VIZINHO);
            assert_eq!(detalhe.itens[0].anotacoes, "Preservar");
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);

    let amb = Ambiente {
        pasta: &pasta,
        cert: &cert,
        porta,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
    };
    let executar = |args: &[&str]| rodar_cli(&amb, false, args);

    let previa = json(&executar(&[
        "anotar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
        "--texto",
        TEXTO,
    ]));
    assert_eq!(previa["bloco"], BLOCO_INTERNO);
    assert_eq!(previa["tipo_bloco"], "interno");
    assert_eq!(previa["processo"], NUP_ALVO);
    assert_eq!(previa["anotacao_anterior"], "Original");
    assert_eq!(previa["anotacao"], TEXTO);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["alterado"], false);
    assert_eq!(previa["requisicoes"], 5);

    let confirmada = json(&executar(&[
        "anotar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
        "--texto",
        TEXTO,
        "--confirmar",
    ]));
    assert_eq!(confirmada["tipo_bloco"], "interno");
    assert_eq!(confirmada["confirmado"], true);
    assert_eq!(confirmada["alterado"], true);
    assert_eq!(confirmada["requisicoes"], 8);

    let limpa = json(&executar(&[
        "anotar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
        "--texto",
        "",
        "--confirmar",
    ]));
    assert_eq!(limpa["anotacao_anterior"], TEXTO);
    assert_eq!(limpa["anotacao"], "");
    assert_eq!(limpa["alterado"], true);
    assert_eq!(limpa["requisicoes"], 8);

    let previa_ret = json(&executar(&[
        "retirar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
    ]));
    assert_eq!(previa_ret["tipo_bloco"], "interno");
    assert_eq!(previa_ret["processo"], NUP_ALVO);
    assert_eq!(previa_ret["total_anterior"], 2);
    assert_eq!(previa_ret["confirmado"], false);
    assert_eq!(previa_ret["retirado"], false);
    assert_eq!(previa_ret["requisicoes"], 4);

    let ret_ok = json(&executar(&[
        "retirar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
        "--confirmar",
    ]));
    assert_eq!(ret_ok["tipo_bloco"], "interno");
    assert_eq!(ret_ok["retirado"], true);
    assert_eq!(ret_ok["requisicoes"], 7);

    let repetida = executar(&[
        "retirar",
        BLOCO_INTERNO,
        "--processo",
        NUP_ALVO,
        "--confirmar",
    ]);
    falha(&repetida, "ProcessoAusenteNoBloco");

    let reuniao_anot = json(&executar(&[
        "anotar",
        BLOCO_REUNIAO,
        "--processo",
        NUP_ALVO,
        "--texto",
        "Item de pauta",
        "--confirmar",
    ]));
    assert_eq!(reuniao_anot["tipo_bloco"], "reuniao");
    assert_eq!(reuniao_anot["processo"], NUP_ALVO);
    assert_eq!(reuniao_anot["alterado"], true);
    assert_eq!(reuniao_anot["requisicoes"], 8);

    let reuniao_ret = json(&executar(&[
        "retirar",
        BLOCO_REUNIAO,
        "--processo",
        NUP_ALVO,
        "--confirmar",
    ]));
    assert_eq!(reuniao_ret["tipo_bloco"], "reuniao");
    assert_eq!(reuniao_ret["retirado"], true);
    assert_eq!(reuniao_ret["requisicoes"], 7);

    let assinatura_recusada = executar(&[
        "anotar",
        BLOCO_ASSINATURA,
        "--processo",
        NUP_ALVO,
        "--texto",
        "Nao deve",
    ]);
    falha(&assinatura_recusada, "TipoInadequado");

    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    assert_eq!(pedidos.len(), PEDIDOS);
    assert!(pedidos.iter().all(|p| !p.contains("seiRandom")));
}

#[test]
fn cli_recusa_bloco_ambiguo_entre_interno_e_reuniao_e_reusa_indice() {
    // Ambiguidade sem índice: 1 Controle + 1 interno_listar + 1 reuniao_listar = 3
    // Com índice: preview (5 requests aquece interno+reuniao);
    // confirm sem Controle (interno_listar + reuniao_listar + detalhe + alterar + POST + reler_tipo + detalhe = 7).
    const PEDIDOS: usize = 3 + 5 + 7;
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
        let (banco, instalacao) = estado(true);
        for _ in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let detalhe =
            bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Interno, BLOCO_INTERNO)
                .unwrap()
                .unwrap();
        assert_eq!(detalhe.itens[0].anotacoes, "Via índice");
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);

    let amb = Ambiente {
        pasta: &pasta,
        cert: &cert,
        porta,
        controle: &controle,
        cookie: &cookie,
        origem: &origem,
    };

    let ambigua = rodar_cli(
        &amb,
        false,
        &[
            "anotar",
            BLOCO_AMBIGUO,
            "--processo",
            NUP_ALVO,
            "--texto",
            "x",
        ],
    );
    falha(&ambigua, "IdentidadeDoBlocoAmbigua");

    let aquecer = json(&rodar_cli(
        &amb,
        true,
        &[
            "anotar",
            BLOCO_INTERNO,
            "--processo",
            NUP_ALVO,
            "--texto",
            "Via índice",
        ],
    ));
    assert_eq!(aquecer["requisicoes"], 5);

    let reusado = json(&rodar_cli(
        &amb,
        true,
        &[
            "anotar",
            BLOCO_INTERNO,
            "--processo",
            NUP_ALVO,
            "--texto",
            "Via índice",
            "--confirmar",
        ],
    ));
    assert_eq!(reusado["alterado"], true);
    assert_eq!(reusado["requisicoes"], 7);

    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    assert_eq!(pedidos.len(), PEDIDOS);
}
