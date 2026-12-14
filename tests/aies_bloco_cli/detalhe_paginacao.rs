//! Paginação do detalhe de bloco e busca multipágina via CLI real, anti-IES e SQLite.
use super::paginacao::{registrar_paginas_multi_tipo, rodar_cli};
use super::{
    CENARIO, Connection, ControleResumido, Instalacao, Linha, ORIGEM, Pasta, TabelaObservada,
    TcpListener, Tipo, UnidadeExibida, aceitar, atender_http, banco_cassettes, certificado,
    iniciar_tunel, json, thread,
};

#[test]
fn cli_resolve_bloco_outra_pagina_e_pagina_detalhe() {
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

    let itens_2199: Vec<super::Item> = (1..=55)
        .map(|i| super::Item {
            processo: format!("00000.{i:06}/2026-01"),
            documento: Some(format!("{i:07}")),
            tipo: Some("Despacho".into()),
            anotacoes: format!("Nota {i}"),
        })
        .collect();

    // s1 (--tipo assinatura, pag 3 da lista + pag 1->2 detalhe):
    //   1 GET controle + 1 GET lista + 2 POST p2/p3 + 1 POST restore p1 + 1 GET det + 1 POST det p2 = 7
    // s2 (--tipo assinatura, --todas, com lista indexada):
    //   1 GET lista + 2 POST p2/p3 + 1 POST restore p1 + 1 GET det + 1 POST det p2 + 1 POST det restore p1 = 7
    // s3 (sem --tipo, bloco 4003 na pag 2 reuniao, todos os menus indexados):
    //   1 GET assinatura + 2 POST + 1 POST restore + 1 GET reuniao + 1 POST p2 + 1 POST restore + 1 GET interno + 1 GET det 4003 = 9
    // s4 (--pagina 9 fora do intervalo, com assinatura indexada e recusa em 0 POST no detalhe):
    //   1 GET lista + 2 POST p2/p3 + 1 POST restore p1 + 1 GET det = 5
    let pedidos_esperados = 7 + 7 + 9 + 5;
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
        super::bloco_detalhe::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &super::Detalhe {
                numero: "2199".into(),
                tipo: Tipo::Assinatura,
                total: 55,
                faixa: Some((1, 55)),
                itens: itens_2199,
            },
        )
        .unwrap();
        super::bloco_detalhe::guardar(
            &mut banco,
            &instalacao,
            CENARIO,
            &super::Detalhe {
                numero: "4003".into(),
                tipo: Tipo::Reuniao,
                total: 1,
                faixa: Some((1, 1)),
                itens: vec![super::Item {
                    processo: "00000.004003/2026-01".into(),
                    documento: None,
                    tipo: None,
                    anotacoes: "Pauta".into(),
                }],
            },
        )
        .unwrap();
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
            "2199",
            "--tipo",
            "assinatura",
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
        s1.status.success(),
        "{}",
        String::from_utf8_lossy(&s1.stderr)
    );
    let v1 = json(&s1);
    assert_eq!(v1["bloco"]["numero"], "2199");
    assert_eq!(v1["bloco"]["pagina_atual"], 2);
    assert_eq!(v1["bloco"]["total_declarado"], 55);
    assert_eq!(v1["bloco"]["faixa_observada"]["inicio"], 51);
    assert_eq!(v1["bloco"]["faixa_observada"]["fim"], 55);
    assert_eq!(v1["bloco"]["itens"].as_array().unwrap().len(), 5);
    assert_eq!(v1["bloco"]["itens"][0]["documento"], "0000051");

    let s2 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "2199",
            "--tipo",
            "assinatura",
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
        s2.status.success(),
        "{}",
        String::from_utf8_lossy(&s2.stderr)
    );
    let v2 = json(&s2);
    assert!(v2["bloco"].get("pagina_atual").is_none());
    assert_eq!(v2["bloco"]["faixa_observada"]["inicio"], 1);
    assert_eq!(v2["bloco"]["faixa_observada"]["fim"], 55);
    assert_eq!(v2["bloco"]["itens"].as_array().unwrap().len(), 55);

    let s3 = rodar_cli(
        &["--json", "--unidade", "TESTE", "bloco", "4003"],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(
        s3.status.success(),
        "{}",
        String::from_utf8_lossy(&s3.stderr)
    );
    let v3 = json(&s3);
    assert_eq!(v3["bloco"]["numero"], "4003");
    assert_eq!(v3["bloco"]["tipo"], "reuniao");
    assert_eq!(v3["bloco"]["itens"][0]["processo"], "00000.004003/2026-01");

    let s4 = rodar_cli(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "bloco",
            "2199",
            "--tipo",
            "assinatura",
            "--pagina",
            "9",
        ],
        &pasta,
        &controle,
        &cookie,
        &origem,
        &cert,
        porta,
    );
    assert!(!s4.status.success());
    let err = String::from_utf8_lossy(&s4.stderr);
    assert!(err.contains("PaginaDeBlocosNaoOferecida"), "stderr: {err}");

    let pedidos = tunel.join().expect("túnel");
    simulador.join().expect("simulador");
    assert_eq!(pedidos.len(), pedidos_esperados);
}
