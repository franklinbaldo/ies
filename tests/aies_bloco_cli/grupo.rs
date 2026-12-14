//! E2E CLI <-> anti-IES <-> SQLite para `bloco criar --grupo/--para` e `bloco alterar --grupo`.
use super::*;
use iesei::blocos::{Linha as LinhaBloco, Pagina, Tipo};
use iesei::grupos_bloco::{self, Escopo, Grupo};
use iesei::grupos_envio::{self, Membro};
use rusqlite::Connection;

fn rodar(
    args: &[&str],
    pasta: &Pasta,
    controle: &Path,
    cookie: &Path,
    origem: &Path,
    cert: &Path,
    porta: u16,
) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ies"))
        .args(args)
        .env("IES_URL_CONTROLE_FILE", controle)
        .env("IES_COOKIE_FILE", cookie)
        .env("IES_ORIGEM_FILE", origem)
        .env("SSL_CERT_FILE", cert)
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
}

fn semear_base(banco: &mut Connection, origem: &Instalacao) {
    banco_cassettes::iniciar(banco).unwrap();
    let vazia = TabelaObservada::nova(Some(0), None, vec![]).unwrap();
    banco_cassettes::guardar(
        banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova("TESTE").unwrap(),
            recebidos: vazia.clone(),
            gerados: vazia,
        },
    )
    .unwrap();
    for (tipo, num) in [
        (Tipo::Assinatura, "2195"),
        (Tipo::Interno, "3001"),
        (Tipo::Reuniao, "4001"),
    ] {
        blocos::guardar(
            banco,
            origem,
            CENARIO,
            &Pagina {
                tipo,
                total: 1,
                faixa: Some((1, 1)),
                linhas: vec![LinhaBloco {
                    numero: num.into(),
                    estado: "Gerado".into(),
                    descricao: "Inicial".into(),
                }],
            },
        )
        .unwrap();
        bloco_detalhe::guardar(
            banco,
            origem,
            CENARIO,
            &Detalhe {
                numero: num.into(),
                tipo,
                total: 0,
                faixa: None,
                itens: vec![],
            },
        )
        .unwrap();
        let tabela = if tipo == Tipo::Assinatura {
            "sim_bloco_cadastro_sintetico"
        } else {
            "sim_bloco_cadastro_tipado"
        };
        banco
            .execute(
                &format!("INSERT INTO {tabela}(origem,cenario,tipo,numero,grupo) VALUES(?1,?2,?3,?4,'null')"),
                rusqlite::params![origem.url_base(), CENARIO, tipo.nome(), num],
            )
            .unwrap();
    }
    grupos_bloco::semear(
        banco,
        Escopo {
            instalacao: origem,
            cenario: CENARIO,
            unidade: "TESTE",
        },
        &[
            Grupo {
                id: "10".into(),
                nome: "Revisão Jurídica".into(),
            },
            Grupo {
                id: "11".into(),
                nome: "Urgente".into(),
            },
        ],
    )
    .unwrap();
    grupos_envio::semear(
        banco,
        grupos_envio::Escopo {
            instalacao: origem,
            cenario: CENARIO,
            unidade: "TESTE",
        },
        &[
            Membro {
                id: "110000002".into(),
                nome: "GAB - Gabinete".into(),
            },
            Membro {
                id: "110000003".into(),
                nome: "DIR - Diretoria".into(),
            },
        ],
    )
    .unwrap();
}

#[test]
fn criar_bloco_com_grupo_e_para_persiste_e_confere_em_assinatura_e_reuniao() {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();

    let esperados = 4 + 9 + 8;
    let sim = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        semear_base(&mut banco, &origem);
        for _ in 0..esperados {
            let mut fluxo = aceitar(&servidor);
            atender_http(&mut fluxo, Some((&banco, &origem, CENARIO))).unwrap();
        }
    });
    let tunel = iniciar_tunel(proxy, identidade, endereco, esperados);

    // 1. Preview assinatura with --grupo and --para
    let prev = rodar(
        &[
            "--json",
            "bloco",
            "criar",
            "--tipo",
            "assinatura",
            "--descricao",
            "Bloco com grupo",
            "--grupo",
            "Revisão Jurídica",
            "--para",
            "GAB",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        prev.status.success(),
        "{}",
        String::from_utf8_lossy(&prev.stderr)
    );
    let jp = json(&prev);
    assert_eq!(jp["confirmado"], false);
    assert_eq!(jp["grupo_padrao"], "10");
    assert_eq!(jp["destinos"][0]["id"], "110000002");

    // 2. Confirm assinatura with --grupo and --para
    let conf = rodar(
        &[
            "--json",
            "bloco",
            "criar",
            "--tipo",
            "assinatura",
            "--descricao",
            "Bloco com grupo",
            "--grupo",
            "Revisão Jurídica",
            "--para",
            "GAB",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        conf.status.success(),
        "{}",
        String::from_utf8_lossy(&conf.stderr)
    );
    let jc = json(&conf);
    assert_eq!(jc["confirmado"], true);
    assert_eq!(jc["grupo_padrao"], "10");
    assert_eq!(jc["destinos"][0]["id"], "110000002");
    assert_eq!(jc["bloco"]["numero"], "2196");

    // 3. Confirm interno with --grupo
    let conf_int = rodar(
        &[
            "--json",
            "bloco",
            "criar",
            "--tipo",
            "interno",
            "--descricao",
            "Interno com grupo",
            "--grupo",
            "11",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        conf_int.status.success(),
        "{}",
        String::from_utf8_lossy(&conf_int.stderr)
    );
    let ji = json(&conf_int);
    assert_eq!(ji["confirmado"], true);
    assert_eq!(ji["grupo_padrao"], "11");
    assert_eq!(ji["bloco"]["numero"], "3002");

    // 4. Reject --para on interno without HTTP
    let recusa = rodar(
        &[
            "--json",
            "bloco",
            "criar",
            "--tipo",
            "interno",
            "--descricao",
            "Invalido",
            "--para",
            "GAB",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(!recusa.status.success());

    let pedidos = tunel.join().unwrap();
    sim.join().unwrap();
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 4);
}

#[test]
fn alterar_bloco_grupo_em_assinatura_interno_e_limpeza_para_nenhum() {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();

    // Alter signature block group (set -> 10): ctrl, list, alt, det, post, ctrl, list, alt, det = 9
    // Clear signature block group (set -> Nenhum): 9
    // Alter interno block group (set -> 11): 9
    let esperados = 9 * 3;
    let sim = thread::spawn(move || {
        let mut banco = Connection::open_in_memory().unwrap();
        let origem = Instalacao::interpretar(ORIGEM).unwrap();
        semear_base(&mut banco, &origem);
        for _ in 0..esperados {
            let mut fluxo = aceitar(&servidor);
            atender_http(&mut fluxo, Some((&banco, &origem, CENARIO))).unwrap();
        }
    });
    let tunel = iniciar_tunel(proxy, identidade, endereco, esperados);

    let set_sig = rodar(
        &[
            "--json",
            "bloco",
            "alterar",
            "2195",
            "--tipo",
            "assinatura",
            "--grupo",
            "Revisão Jurídica",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        set_sig.status.success(),
        "{}",
        String::from_utf8_lossy(&set_sig.stderr)
    );
    let js = json(&set_sig);
    assert_eq!(js["grupo_anterior"], "null");
    assert_eq!(js["grupo"], "10");
    assert_eq!(js["mudaria"], true);
    assert_eq!(js["alterado"], true);

    let clear_sig = rodar(
        &[
            "--json",
            "bloco",
            "alterar",
            "2195",
            "--tipo",
            "assinatura",
            "--grupo",
            "Nenhum",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        clear_sig.status.success(),
        "{}",
        String::from_utf8_lossy(&clear_sig.stderr)
    );
    let jc = json(&clear_sig);
    assert_eq!(jc["grupo_anterior"], "10");
    assert_eq!(jc["grupo"], "null");
    assert_eq!(jc["alterado"], true);

    let set_int = rodar(
        &[
            "--json",
            "bloco",
            "alterar",
            "3001",
            "--tipo",
            "interno",
            "--grupo",
            "11",
            "--confirmar",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        set_int.status.success(),
        "{}",
        String::from_utf8_lossy(&set_int.stderr)
    );
    let ji = json(&set_int);
    assert_eq!(ji["grupo_anterior"], "null");
    assert_eq!(ji["grupo"], "11");
    assert_eq!(ji["alterado"], true);

    let pedidos = tunel.join().unwrap();
    sim.join().unwrap();
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 3);
}
