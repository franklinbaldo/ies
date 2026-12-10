//! Exercita a consulta publicada pela barra do processo no binário real.
use super::{CENARIO, Modo, NUP, com_bancada, estado, falha};
use iesei::pontos_de_controle::{Observacao, Ponto, Registro, guardar};
use serde_json::{Value, json};

#[path = "pontos_de_controle/leituras_compostas.rs"]
mod leituras_compostas;

#[path = "pontos_de_controle/alterar_apos_consulta.rs"]
mod alterar_apos_consulta;

const COMANDO: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "processo",
    "pontos-de-controle",
    NUP,
];

#[test]
fn cli_ler_ponto_opcoes_e_historico_sem_escrita() {
    for (ponto_atual, historico) in [
        (None, None),
        (
            Some("01"),
            Some(vec![Registro {
                data_hora: "10/11/2026 08:00".into(),
                usuario: "Operador <T>".into(),
                ponto_de_controle: "1 - Iniciado & conferido".into(),
            }]),
        ),
        (
            None,
            Some(vec![Registro {
                data_hora: "10/11/2026 09:00".into(),
                usuario: "Operador <T>".into(),
                ponto_de_controle: "[Ponto de Controle removido]".into(),
            }]),
        ),
    ] {
        let esperado = historico.as_ref().map(|linhas| linhas.iter().map(|r| json!({
            "data_hora": r.data_hora, "usuario": r.usuario, "ponto_de_controle": r.ponto_de_controle,
        })).collect::<Vec<_>>());
        let (saida, eventos) = com_bancada(
            Modo::Desconhecida,
            move || {
                let (mut banco, origem) = estado(Modo::Desconhecida);
                guardar(
                    &mut banco,
                    &origem,
                    CENARIO,
                    "10",
                    "TESTE",
                    &Observacao {
                        ponto_atual: ponto_atual.map(str::to_owned),
                        opcoes: [
                            ("01", "1 - Iniciado & conferido"),
                            ("2", "2 - inclusão de documentos"),
                            ("3", "3 - Conclusão do Processo"),
                        ]
                        .map(|(id, rotulo)| Ponto {
                            id: id.into(),
                            rotulo: rotulo.into(),
                        })
                        .into(),
                        historico,
                    },
                )
                .unwrap();
                (banco, origem)
            },
            |chamar| chamar(COMANDO),
        );
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let resposta: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(resposta["nup"], NUP);
        assert_eq!(resposta["id_procedimento"], "10");
        assert_eq!(resposta["unidade"], "TESTE");
        assert_eq!(resposta["ponto_atual"], json!(ponto_atual));
        assert_eq!(
            resposta["opcoes"],
            json!([
                {"id":"01", "rotulo":"1 - Iniciado & conferido"},
                {"id":"2", "rotulo":"2 - inclusão de documentos"},
                {"id":"3", "rotulo":"3 - Conclusão do Processo"},
            ])
        );
        assert_eq!(resposta["historico"], json!(esperado));
        assert_eq!(resposta["requisicoes"], eventos.len());
        assert_eq!(
            eventos,
            [
                "GET procedimento_controlar",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET andamento_situacao_gerenciar"
            ]
        );
    }
}

#[test]
fn oferta_guardada_reduz_leitura_de_pontos_com_unidade_conferida() {
    let (saidas, eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &Observacao {
                    ponto_atual: Some("01".into()),
                    opcoes: vec![Ponto {
                        id: "01".into(),
                        rotulo: "1 - Iniciado".into(),
                    }],
                    historico: None,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let sem_indice = [COMANDO, &["__sem_indice"]].concat();
            let mut outra_unidade = COMANDO.to_vec();
            outra_unidade[2] = "OUTRA";
            (
                chamar(COMANDO),
                chamar(COMANDO),
                chamar(&sem_indice),
                chamar(&outra_unidade),
            )
        },
    );
    let json = |saida: &std::process::Output| -> Value {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice(&saida.stdout).unwrap()
    };
    let primeira = json(&saidas.0);
    let segunda = json(&saidas.1);
    let sem_indice = json(&saidas.2);
    for chave in [
        "nup",
        "id_procedimento",
        "unidade",
        "ponto_atual",
        "opcoes",
        "historico",
    ] {
        assert_eq!(primeira[chave], segunda[chave], "campo {chave}");
    }
    assert_eq!(primeira["unidade"], "TESTE");
    for chave in [
        "nup",
        "id_procedimento",
        "unidade",
        "ponto_atual",
        "opcoes",
        "historico",
    ] {
        assert_eq!(primeira[chave], sem_indice[chave], "campo {chave}");
    }
    assert_eq!(primeira["requisicoes"], 4);
    assert_eq!(segunda["requisicoes"], 1);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert!(!saidas.3.status.success());
    assert_eq!(
        eventos[..9],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
            "GET andamento_situacao_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
        ]
    );
    assert!(!eventos[9..].is_empty());
    assert!(
        eventos[9..]
            .iter()
            .all(|evento| evento != "GET andamento_situacao_gerenciar")
    );
}

#[test]
fn abertura_do_processo_antecipa_a_oferta_de_pontos() {
    let (saidas, eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &Observacao {
                    ponto_atual: Some("01".into()),
                    opcoes: vec![Ponto {
                        id: "01".into(),
                        rotulo: "1 - Iniciado".into(),
                    }],
                    historico: None,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let ler = |indice| chamar(&["--json", "processo", "pontos-de-controle", NUP, indice]);
            let abertura = chamar(&[
                "--json",
                "processo",
                NUP,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
                "__indice",
            ]);
            assert!(
                abertura.status.success(),
                "{}",
                String::from_utf8_lossy(&abertura.stderr)
            );
            [ler("__indice"), ler("__indice"), ler("__sem_indice")]
        },
    );
    let [primeira, segunda, sem_indice] = saidas.map(|saida| {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice::<Value>(&saida.stdout).unwrap()
    });
    for chave in [
        "nup",
        "id_procedimento",
        "ponto_atual",
        "opcoes",
        "historico",
    ] {
        assert_eq!(primeira[chave], segunda[chave], "{chave}");
        assert_eq!(primeira[chave], sem_indice[chave], "{chave}");
    }
    assert_eq!(primeira["requisicoes"], 1);
    assert_eq!(segunda["requisicoes"], 1);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert!(segunda["unidade"].is_null());
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
            "GET andamento_situacao_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET andamento_situacao_gerenciar",
        ]
    );
}

#[test]
fn cli_recusa_tela_publicada_apenas_em_outra_unidade() {
    let (saida, eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "OUTRA",
                &Observacao {
                    ponto_atual: None,
                    opcoes: vec![Ponto {
                        id: "1".into(),
                        rotulo: "1 - Iniciado".into(),
                    }],
                    historico: None,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| chamar(COMANDO),
    );
    falha(&saida, "PontosDeControleNaoOferecidos");
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar"
        ]
    );
}

#[test]
fn cli_altera_e_retira_ponto_com_releitura_do_historico() {
    const ALTERAR: &[&str] = &[
        "--json",
        "--unidade",
        "TESTE",
        "processo",
        "ponto-de-controle",
        NUP,
    ];
    let ((), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &Observacao {
                    ponto_atual: None,
                    opcoes: vec![
                        Ponto {
                            id: "01".into(),
                            rotulo: "1 - Iniciado".into(),
                        },
                        Ponto {
                            id: "02".into(),
                            rotulo: "2 - Em análise".into(),
                        },
                    ],
                    historico: None,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let json = |args: &[&str]| {
                let saida = chamar(args);
                assert!(
                    saida.status.success(),
                    "{}",
                    String::from_utf8_lossy(&saida.stderr)
                );
                serde_json::from_slice::<Value>(&saida.stdout).unwrap()
            };
            let previa = json(&[ALTERAR, &["--ponto", "1 - Iniciado"]].concat());
            assert_eq!(previa["estado"], "previa");
            assert_eq!(previa["ponto_solicitado"], "01");
            assert!(json(COMANDO)["ponto_atual"].is_null());

            let confirmou = json(&[ALTERAR, &["--ponto", "01", "--confirmar"]].concat());
            assert_eq!(confirmou["estado"], "confirmado");
            let selecionado = json(COMANDO);
            assert_eq!(selecionado["ponto_atual"], "01");
            assert_eq!(
                selecionado["historico"][0]["ponto_de_controle"],
                "1 - Iniciado"
            );
            let repetiu = json(&[ALTERAR, &["--ponto", "01", "--confirmar"]].concat());
            assert_eq!(repetiu["estado"], "sem_alteracao");
            let sem_oferta = chamar(&[ALTERAR, &["--ponto", "99", "--confirmar"]].concat());
            falha(&sem_oferta, "PontoDeControleNaoOferecido");

            let retirou = json(&[ALTERAR, &["--retirar", "--confirmar"]].concat());
            assert_eq!(retirou["estado"], "confirmado");
            assert_eq!(retirou["ponto_anterior"], "01");
            let retirado = json(COMANDO);
            assert!(retirado["ponto_atual"].is_null());
            assert_eq!(retirado["opcoes"], selecionado["opcoes"]);
            let historico = retirado["historico"].as_array().unwrap();
            assert_eq!(historico.len(), 2);
            assert_eq!(
                historico[0]["ponto_de_controle"],
                "[Ponto de Controle removido]"
            );
            assert_eq!(historico[1], selecionado["historico"][0]);
        },
    );
    let posts = eventos
        .iter()
        .enumerate()
        .filter(|(_, evento)| evento.starts_with("POST "))
        .collect::<Vec<_>>();
    assert_eq!(posts.len(), 2, "{eventos:?}");
    for (posicao, post) in posts {
        assert_eq!(post, "POST andamento_situacao_gerenciar");
        assert_eq!(eventos[posicao + 1], "GET andamento_situacao_gerenciar");
    }
}

fn ponto_de_controle_estado() -> (rusqlite::Connection, iesei::instalacao::Instalacao) {
    let (mut banco, origem) = estado(Modo::Completa);
    guardar(
        &mut banco,
        &origem,
        CENARIO,
        "10",
        "TESTE",
        &Observacao {
            ponto_atual: Some("01".into()),
            opcoes: vec![
                Ponto {
                    id: "01".into(),
                    rotulo: "1 - Iniciado".into(),
                },
                Ponto {
                    id: "02".into(),
                    rotulo: "2 - Em análise".into(),
                },
            ],
            historico: None,
        },
    )
    .unwrap();
    (banco, origem)
}

fn medir_alteracao(
    retirada: bool,
    confirmar: bool,
    aquecer_indice: bool,
    sem_indice: bool,
) -> (Value, Vec<String>) {
    let (resultado, todos_eventos) =
        com_bancada(Modo::Completa, ponto_de_controle_estado, |chamar| {
            let prefixo = if aquecer_indice {
                let aquecimento = chamar(COMANDO);
                assert!(aquecimento.status.success());
                serde_json::from_slice::<Value>(&aquecimento.stdout).unwrap()["requisicoes"]
                    .as_u64()
                    .unwrap() as usize
            } else {
                0
            };
            let mut args = vec![
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "ponto-de-controle",
                NUP,
            ];
            if retirada {
                args.push("--retirar");
            } else {
                args.extend(["--ponto", "02"]);
            }
            if confirmar {
                args.push("--confirmar");
            }
            if sem_indice {
                args.push("__sem_indice");
            }
            let saida = chamar(&args);
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let json = serde_json::from_slice::<Value>(&saida.stdout).unwrap();
            (json, prefixo)
        });
    let (mut json, prefixo) = resultado;
    let requisicoes = json["requisicoes"].as_u64().unwrap() as usize;
    json.as_object_mut().unwrap().remove("requisicoes");
    let eventos = todos_eventos[prefixo..prefixo + requisicoes].to_vec();
    assert_eq!(requisicoes, eventos.len());
    (json, eventos)
}

#[test]
fn alterar_e_retirar_mede_arvore_fria_e_aquecida_sem_repetir_leitura_antes_do_post() {
    for retirada in [false, true] {
        for confirmar in [false, true] {
            let fria = medir_alteracao(retirada, confirmar, false, true);
            let aquecida = medir_alteracao(retirada, confirmar, true, false);
            assert_eq!(fria.0, aquecida.0);
            assert_eq!(
                fria.1.len(),
                if confirmar { 6 } else { 4 },
                "contagem fria; retirada={retirada} confirmar={confirmar}: {:?}",
                fria.1
            );
            assert_eq!(
                aquecida.1.len(),
                if confirmar { 3 } else { 1 },
                "contagem aquecida; retirada={retirada} confirmar={confirmar}: {:?}",
                aquecida.1
            );
            assert_eq!(
                fria.1
                    .iter()
                    .filter(|evento| evento.as_str() == "GET andamento_situacao_gerenciar")
                    .count(),
                1 + usize::from(confirmar)
            );
            assert_eq!(
                aquecida
                    .1
                    .iter()
                    .filter(|evento| evento.as_str() == "GET andamento_situacao_gerenciar")
                    .count(),
                1 + usize::from(confirmar)
            );
            assert_eq!(
                fria.1
                    .iter()
                    .filter(|evento| evento.as_str() == "POST andamento_situacao_gerenciar")
                    .count(),
                usize::from(confirmar)
            );
            assert_eq!(
                aquecida
                    .1
                    .iter()
                    .filter(|evento| evento.as_str() == "POST andamento_situacao_gerenciar")
                    .count(),
                usize::from(confirmar)
            );
            if confirmar {
                let pos = fria
                    .1
                    .iter()
                    .position(|evento| evento == "POST andamento_situacao_gerenciar")
                    .unwrap();
                assert_eq!(fria.1[pos + 1], "GET andamento_situacao_gerenciar");
                let pos = aquecida
                    .1
                    .iter()
                    .position(|evento| evento == "POST andamento_situacao_gerenciar")
                    .unwrap();
                assert_eq!(aquecida.1[pos + 1], "GET andamento_situacao_gerenciar");
            }
        }
    }
}
