//! Exercita a consulta por marcador com CLI real, TLS e estado SQLite compartilhado.
use super::*;
use iesei::cadastro_marcadores_sintetico::ESQUEMA;

fn preparar_caixa(banco: &mut Connection, instalacao: &Instalacao, anterior: &str) {
    banco.execute_batch(ESQUEMA).unwrap();
    banco
        .execute(
            "INSERT INTO marcador_cadastro_escopo VALUES (?1,?2,'TESTE')",
            [ORIGEM, CENARIO],
        )
        .unwrap();
    banco
        .execute("INSERT INTO marcador_cadastro_cor VALUES ('0','Preto')", [])
        .unwrap();
    banco
        .execute(
            "INSERT INTO marcador_cadastro_item
         (id, origem, cenario, unidade, nome, chave_nome, codigo, descricao, ativo)
         VALUES (501, ?1, ?2, 'TESTE', 'Revisão', 'revisão', '0', '', 1)",
            [ORIGEM, CENARIO],
        )
        .unwrap();
    let mut controle = banco_cassettes::ler(banco, instalacao, CENARIO)
        .unwrap()
        .unwrap();
    let segundo_nup = "00002.000001/2026-02";
    controle.gerados = TabelaObservada::nova(
        Some(1),
        FaixaObservada::nova(1, 1),
        vec![Linha {
            id: "11".into(),
            numero: segundo_nup.into(),
            visualizado: true,
            sigiloso: false,
        }],
    )
    .unwrap();
    banco_cassettes::guardar(banco, CENARIO, &controle).unwrap();
    processos::guardar(
        banco,
        instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "11".into(),
            numero: segundo_nup.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    marcadores::registrar(
        banco,
        instalacao,
        CENARIO,
        "11",
        "TESTE",
        &Observacao {
            total_declarado: 1,
            itens: vec![Marcador {
                id: "501".into(),
                nome: "Outro".into(),
                cor: "azul".into(),
                texto: None,
                usuario: None,
                data_hora: "04/11/2026 09:00".into(),
            }],
        },
    )
    .unwrap();
    banco
        .execute(
            "INSERT INTO sim_filtro_caixa_marcador VALUES (?1,?2,'TESTE',?3)",
            [ORIGEM, CENARIO, anterior],
        )
        .unwrap();
    preparar_coorte(banco);
}

fn preparar_coorte(banco: &Connection) {
    banco
        .execute(
            "INSERT INTO sim_caixa_marcador_escopo VALUES (?1,?2,'TESTE')",
            [ORIGEM, CENARIO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO sim_caixa_marcador_item VALUES
             (?1,?2,'TESTE','501','Revisão',1),
             (?1,?2,'TESTE','0501','Revisão',0),
             (?1,?2,'TESTE','502','Vazio',1)",
            [ORIGEM, CENARIO],
        )
        .unwrap();
    banco
        .execute(
            "INSERT INTO sim_caixa_marcador_processo VALUES
             (?1,?2,'TESTE','501','recebidos','10'),
             (?1,?2,'TESTE','0501','gerados','11')",
            [ORIGEM, CENARIO],
        )
        .unwrap();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Falha {
    Nenhuma,
    Leitura,
    Tabela,
    PaginaRecusada,
    PaginaRecusadaCampoDivergente,
    RestauracaoSemEfeito,
    Releitura,
}

struct Pedido {
    evento: String,
    modo_m: bool,
    corpo: String,
}

fn ampliar_coorte(banco: &mut Connection, instalacao: &Instalacao) {
    let mut controle = banco_cassettes::ler(banco, instalacao, CENARIO)
        .unwrap()
        .unwrap();
    let linhas: Vec<_> = (1..=186)
        .map(|indice| Linha {
            id: (indice + 9).to_string(),
            numero: format!("00018.{indice:06}/2026-01"),
            visualizado: true,
            sigiloso: false,
        })
        .collect();
    for linha in &linhas[1..] {
        banco.execute(
            "INSERT INTO sim_caixa_marcador_processo VALUES (?1,?2,'TESTE','501','recebidos',?3)",
            [ORIGEM, CENARIO, &linha.id],
        ).unwrap();
    }
    controle.recebidos =
        TabelaObservada::nova(Some(186), FaixaObservada::nova(1, 186), linhas).unwrap();
    banco_cassettes::guardar(banco, CENARIO, &controle).unwrap();
}

fn realizar(
    id: &str,
    falha: Falha,
    anterior: &'static str,
    pagina: Option<&str>,
) -> (Output, Vec<Pedido>, String) {
    let (pasta, cert, tls_id, origem, controle, cookie) = preparar_sessao();
    let backend = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    backend.set_nonblocking(true).unwrap();
    let endereco = backend.local_addr().unwrap();
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    proxy.set_nonblocking(true).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let parar = Arc::new(AtomicBool::new(false));
    let sinal = Arc::clone(&parar);
    let paginada = pagina.is_some();
    let servidor = thread::spawn(move || {
        let (mut banco, instalacao) = estado(false, false);
        preparar_caixa(&mut banco, &instalacao, anterior);
        if paginada {
            ampliar_coorte(&mut banco, &instalacao);
        }
        while let Some(mut cliente) = aceitar(&backend, &sinal) {
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        banco.query_row(
            "SELECT id_marcador FROM sim_filtro_caixa_marcador WHERE origem=?1 AND cenario=?2 AND unidade='TESTE'",
            [ORIGEM, CENARIO], |linha| linha.get::<_, String>(0),
        ).unwrap()
    });
    let sinal = Arc::clone(&parar);
    let tunel = thread::spawn(move || {
        let tls = TlsAcceptor::new(tls_id).unwrap();
        let mut pedidos = Vec::new();
        let mut resposta_menu = Vec::new();
        while let Some(mut tcp) = aceitar(&proxy, &sinal) {
            let (connect, _) = pedido_http(&mut tcp);
            assert!(connect.starts_with(b"CONNECT"));
            tcp.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
                .unwrap();
            let mut canal = tls.accept(tcp).unwrap();
            let (req, evento) = pedido_http(&mut canal);
            let modo_m = String::from_utf8_lossy(&req)
                .lines()
                .next()
                .unwrap()
                .contains("tipo_filtro=M");
            let passo = pedidos.len();
            let mut resposta = if passo == 3 && falha == Falha::RestauracaoSemEfeito {
                assert!(evento.starts_with("POST"));
                assert!(resposta_menu.starts_with(b"HTTP/1.1 200 "));
                resposta_menu.clone()
            } else {
                let mut destino = TcpStream::connect(endereco).unwrap();
                destino.write_all(&req).unwrap();
                destino.shutdown(Shutdown::Write).unwrap();
                let mut resposta = Vec::new();
                destino.read_to_end(&mut resposta).unwrap();
                resposta
            };
            if passo == 1 {
                resposta_menu.clone_from(&resposta);
            }
            if matches!((passo, falha), (2, Falha::Leitura) | (4, Falha::Releitura)) {
                assert!(resposta.starts_with(b"HTTP/1.1 200 "));
                resposta = b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec();
            }
            if passo == 2 && falha == Falha::Tabela {
                // Corrompe apenas a contagem, mantendo o formulário e o Content-Length.
                let legenda = b"<caption>1 registros - 1 a 1:</caption>";
                let posicao = resposta
                    .windows(legenda.len())
                    .position(|janela| janela == legenda)
                    .expect("legenda da caixa filtrada");
                resposta[posicao + b"<caption>".len()] = b'2';
            }
            if passo == 3
                && matches!(
                    falha,
                    Falha::PaginaRecusada | Falha::PaginaRecusadaCampoDivergente
                )
            {
                // Total divergente, com os campos da segunda página intactos.
                let legenda = b"<caption>186 registros - 11 a 20:</caption>";
                let posicao = resposta
                    .windows(legenda.len())
                    .position(|janela| janela == legenda)
                    .expect("legenda da segunda página filtrada");
                resposta[posicao + b"<caption>18".len()] = b'5';
                if falha == Falha::PaginaRecusadaCampoDivergente {
                    // Mantém comprimento HTTP; muda todas as referências ao campo.
                    let campo = b"hdnIdMarcador110000001";
                    let mut mudancas = 0;
                    while let Some(posicao) = resposta
                        .windows(campo.len())
                        .position(|janela| janela == campo)
                    {
                        resposta[posicao + campo.len() - 1] = b'2';
                        mudancas += 1;
                    }
                    assert!(mudancas > 0);
                }
            }
            let texto = String::from_utf8_lossy(&req);
            let corpo = texto.split_once("\r\n\r\n").unwrap().1.to_owned();
            pedidos.push(Pedido {
                evento,
                modo_m,
                corpo,
            });
            canal.write_all(&resposta).unwrap();
            canal.flush().unwrap();
        }
        pedidos
    });
    let mut argumentos = vec!["--json", "marcador", "listar-processos", "--id", id];
    if let Some(pagina) = pagina {
        argumentos.extend(["--categoria", "recebidos", "--pagina", pagina]);
    }
    let saida = executar_cli(
        &pasta,
        [
            controle.as_path(),
            cookie.as_path(),
            origem.as_path(),
            cert.as_path(),
        ],
        porta,
        &argumentos,
    );
    parar.store(true, Ordering::SeqCst);
    (saida, tunel.join().unwrap(), servidor.join().unwrap())
}

#[test]
fn caixa_por_marcador_filtra_e_restaura_ou_recusa_sem_publicar_resultados() {
    for (id, falha, esperados, anterior) in [
        ("501", Falha::Nenhuma, 5, ""),
        ("501", Falha::Leitura, 5, ""),
        ("501", Falha::Tabela, 5, ""),
        ("999", Falha::Nenhuma, 2, ""),
        ("501", Falha::Nenhuma, 5, "0501"),
        ("501", Falha::Leitura, 5, "0501"),
        ("0501", Falha::Nenhuma, 5, ""),
        ("502", Falha::Nenhuma, 5, ""),
        ("501", Falha::RestauracaoSemEfeito, 5, ""),
        ("501", Falha::Releitura, 5, "0501"),
    ] {
        let (saida, pedidos, filtro) = realizar(id, falha, anterior, None);
        let trilha: Vec<_> = pedidos
            .iter()
            .map(|pedido| (pedido.evento.as_str(), pedido.modo_m))
            .collect();
        let roteiro = [
            ("GET procedimento_controlar", false),
            ("GET procedimento_controlar", true),
            ("POST procedimento_controlar", false),
            ("POST procedimento_controlar", anterior.is_empty()),
            ("GET procedimento_controlar", true),
        ];
        assert_eq!(trilha, roteiro[..esperados]);
        let filtro_esperado = if falha == Falha::RestauracaoSemEfeito {
            id
        } else {
            anterior
        };
        assert_eq!(filtro, filtro_esperado);
        if falha != Falha::Nenhuma || id == "999" {
            assert!(!saida.status.success());
            assert!(saida.stdout.is_empty());
            let erro = String::from_utf8_lossy(&saida.stderr);
            if falha == Falha::Tabela {
                assert!(
                    pedidos[3]
                        .corpo
                        .contains("hdnInfraSelecoes=Recebidos%2CGerados")
                );
                assert!(!erro.contains("Restauracao do filtro nao confirmada"));
                assert!(erro.contains("filtro anterior restaurado e confirmado"));
                assert!(erro.contains("Contagem do marcador diverge da caixa"));
            }
            if falha == Falha::Leitura {
                assert!(!erro.contains("filtro anterior restaurado"));
            }
            if id == "999" {
                assert!(erro.contains("Marcador ausente"));
            }
            if matches!(falha, Falha::RestauracaoSemEfeito | Falha::Releitura) {
                assert!(
                    erro.contains("Restauracao do filtro nao confirmada"),
                    "{erro}"
                );
                assert!(
                    erro.contains("confira na interface antes de repetir"),
                    "{erro}"
                );
            }
            continue;
        }
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let v: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(v["marcador"]["id"], id);
        assert_eq!(
            v["marcador"]["nome"],
            if id == "502" { "Vazio" } else { "Revisão" }
        );
        assert_eq!(v["filtro_restaurado"], true);
        assert_eq!(v["completa"], true);
        assert_eq!(
            v["marcador"]["processos_declarados"],
            usize::from(id != "502")
        );
        assert_eq!(v["recebidos"]["total_declarado"], usize::from(id == "501"));
        assert_eq!(v["gerados"]["total_declarado"], usize::from(id == "0501"));
        if id == "501" {
            assert_eq!(v["recebidos"]["processos"][0]["numero"], NUP);
        } else if id == "0501" {
            assert_eq!(
                v["gerados"]["processos"][0]["numero"],
                "00002.000001/2026-02"
            );
        }
    }
}

#[path = "caixa_campos_goias.rs"]
mod campos_goias;

#[test]
fn caixa_por_marcador_pagina_goias_e_restaura_a_partir_da_segunda_pagina() {
    let (saida, pedidos, filtro) = realizar("501", Falha::Nenhuma, "", Some("2"));
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(filtro, "");
    let trilha: Vec<_> = pedidos
        .iter()
        .map(|p| (p.evento.as_str(), p.modo_m))
        .collect();
    assert_eq!(
        trilha,
        [
            ("GET procedimento_controlar", false),
            ("GET procedimento_controlar", true),
            ("POST procedimento_controlar", false),
            ("POST procedimento_controlar", false),
            ("POST procedimento_controlar", true),
            ("GET procedimento_controlar", true),
        ]
    );
    let corpos: Vec<_> = pedidos
        .iter()
        .filter(|p| p.evento.starts_with("POST"))
        .map(|p| {
            p.corpo
                .split('&')
                .map(|par| par.split_once('=').unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    let [aplicar, pagina, restaurar] = corpos.as_slice() else {
        panic!("três POSTs")
    };
    assert_eq!(
        aplicar.iter().map(|(nome, _)| *nome).collect::<Vec<_>>(),
        campos_goias::MENU
    );
    for corpo in [aplicar, pagina, restaurar] {
        assert!(
            campos_goias::CONTROLE
                .iter()
                .all(|campo| corpo.contains(campo))
        );
    }
    assert!(aplicar.contains(&("hdnInfraSelecoes", "Marcadores")));
    assert!(aplicar.contains(&("hdnMarcadoresCampoOrd", "Nome")));
    assert!(aplicar.contains(&("hdnMarcadoresTipoOrd", "ASC")));
    for corpo in [pagina, restaurar] {
        assert_eq!(
            corpo.iter().map(|(nome, _)| *nome).collect::<Vec<_>>(),
            campos_goias::PAGINADO
        );
        assert!(corpo.contains(&("hdnRecebidosPaginaAtual", "1")));
        assert!(corpo.contains(&("hdnGeradosPaginaAtual", "0")));
        assert!(corpo.contains(&("hdnInfraSelecoes", "Recebidos%2CGerados")));
    }
    assert!(pagina.contains(&("selRecebidosPaginacaoSuperior", "0")));
    assert!(pagina.contains(&("selRecebidosPaginacaoInferior", "0")));
    assert!(restaurar.contains(&("selRecebidosPaginacaoSuperior", "1")));
    assert!(restaurar.contains(&("selRecebidosPaginacaoInferior", "1")));
    assert!(pagina.contains(&("hdnIdMarcador110000001", "501")));
    assert!(restaurar.contains(&("hdnIdMarcador110000001", "")));
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(
        valor["paginacao"],
        serde_json::json!({"categoria":"recebidos","pagina":2})
    );
    assert_eq!(valor["recebidos"]["faixa"], serde_json::json!([11, 20]));
    assert_eq!(valor["recebidos"]["total_declarado"], 186);
    assert_eq!(
        valor["recebidos"]["processos"].as_array().unwrap().len(),
        10
    );
    assert_eq!(
        valor["recebidos"]["processos"][0]["numero"],
        "00018.000011/2026-01"
    );
    assert_eq!(
        valor["recebidos"]["processos"][9]["numero"],
        "00018.000020/2026-01"
    );
    assert_eq!(valor["gerados"]["total_declarado"], 0);
    assert_eq!(valor["filtro_restaurado"], true);
    assert_eq!(valor["completa"], false);
}

#[test]
fn caixa_por_marcador_restaura_do_formulario_de_pagina_recusada() {
    let (saida, pedidos, filtro) = realizar("501", Falha::PaginaRecusada, "", Some("2"));
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    assert_eq!(filtro, "");
    assert_eq!(pedidos.len(), 6);
    assert_eq!(pedidos[4].evento, "POST procedimento_controlar");
    assert!(pedidos[4].modo_m);
    assert!(pedidos[4].corpo.contains("selRecebidosPaginacaoSuperior=1"));
    assert!(pedidos[4].corpo.contains("selRecebidosPaginacaoInferior=1"));
    assert_eq!(pedidos[5].evento, "GET procedimento_controlar");
    assert!(pedidos[5].modo_m);
    assert!(
        !String::from_utf8_lossy(&saida.stderr).contains("Restauracao do filtro nao confirmada")
    );
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        erro.contains("filtro anterior restaurado e confirmado"),
        "{erro}"
    );
    assert!(erro.contains("TotalDeclaradoAlteradoAposPaginar"), "{erro}");
}

#[test]
fn caixa_por_marcador_restaura_da_primeira_pagina_se_campo_recente_diverge() {
    for anterior in ["", "0501"] {
        let (saida, pedidos, filtro) = realizar(
            "501",
            Falha::PaginaRecusadaCampoDivergente,
            anterior,
            Some("2"),
        );
        assert!(!saida.status.success());
        assert!(saida.stdout.is_empty());
        assert_eq!(filtro, anterior);
        let trilha: Vec<_> = pedidos
            .iter()
            .map(|p| (p.evento.as_str(), p.modo_m))
            .collect();
        assert_eq!(
            trilha,
            [
                ("GET procedimento_controlar", false),
                ("GET procedimento_controlar", true),
                ("POST procedimento_controlar", false),
                ("POST procedimento_controlar", false),
                ("POST procedimento_controlar", anterior.is_empty()),
                ("GET procedimento_controlar", true),
            ]
        );
        let corpo: Vec<_> = pedidos[4]
            .corpo
            .split('&')
            .map(|par| par.split_once('=').unwrap())
            .collect();
        assert!(corpo.contains(&("selRecebidosPaginacaoSuperior", "0")));
        assert!(corpo.contains(&("selRecebidosPaginacaoInferior", "0")));
        assert!(corpo.contains(&("hdnIdMarcador110000001", anterior)));
        assert!(
            !corpo
                .iter()
                .any(|(nome, _)| *nome == "hdnIdMarcador110000002")
        );
        assert!(
            !String::from_utf8_lossy(&saida.stderr)
                .contains("Restauracao do filtro nao confirmada")
        );
        let erro = String::from_utf8_lossy(&saida.stderr);
        assert!(
            erro.contains("filtro anterior restaurado e confirmado"),
            "{erro}"
        );
        assert!(erro.contains("TotalDeclaradoAlteradoAposPaginar"), "{erro}");
    }
}

#[path = "caixa_reuso_filtro.rs"]
mod reuso_filtro;
