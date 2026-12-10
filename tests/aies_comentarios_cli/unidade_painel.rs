use super::{CENARIO, Modo, com_bancada, estado, falha};
use iesei::unidade_painel::{Linha, Quadro, guardar};
use serde_json::{Value, json};

#[test]
fn cli_le_quadros_do_painel_da_unidade_ativa() {
    let ((saida, texto), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &banco,
                &origem,
                CENARIO,
                "TESTE",
                &[
                    Quadro {
                        titulo: "Retornos & prazos".into(),
                        rotulo: "Tipo".into(),
                        colunas: vec!["Processos".into(), String::new()],
                        linhas: vec![
                            Linha {
                                rotulo: "Aguardando retorno".into(),
                                valores: vec![],
                            },
                            Linha {
                                rotulo: "Em andamento".into(),
                                valores: vec!["12".into(), "0".into()],
                            },
                        ],
                    },
                    Quadro {
                        titulo: "Grupos".into(),
                        rotulo: "Grupo".into(),
                        colunas: vec!["Blocos".into()],
                        linhas: vec![Linha {
                            rotulo: "Revisão".into(),
                            valores: vec!["4".into()],
                        }],
                    },
                ],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            (
                chamar(&["--json", "--unidade", "TESTE", "unidade", "painel"]),
                chamar(&["--unidade", "TESTE", "unidade", "painel"]),
            )
        },
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let lida: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(lida["unidade"], "TESTE");
    assert_eq!(lida["requisicoes"], 2);
    assert_eq!(lida["quadros"][0]["titulo"], "Retornos & prazos");
    assert_eq!(lida["quadros"][0]["colunas"], json!(["Processos", ""]));
    assert_eq!(lida["quadros"][0]["linhas"][0]["valores"], json!([]));
    assert_eq!(
        lida["quadros"][0]["linhas"][1]["valores"],
        json!(["12", "0"])
    );
    assert_eq!(lida["quadros"][1]["linhas"][0]["rotulo"], "Revisão");
    assert!(texto.status.success());
    let texto = String::from_utf8(texto.stdout).unwrap();
    for trecho in [
        "Painel de controle da unidade TESTE",
        "Instalação: https://",
        "Retornos & prazos",
        "Tipo | Processos",
        "! Aviso do SEI: Aguardando retorno",
        "Em andamento | 12 | 0",
        "ies unidade recebidos",
    ] {
        assert!(texto.contains(trecho), "{texto}");
    }
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET painel_controle_visualizar",
            "GET painel_controle_visualizar"
        ]
    );
}

fn estado_com_painel() -> (rusqlite::Connection, iesei::instalacao::Instalacao) {
    let (banco, origem) = estado(Modo::Desconhecida);
    guardar(
        &banco,
        &origem,
        CENARIO,
        "TESTE",
        &[Quadro {
            titulo: "Prazos".into(),
            rotulo: "Tipo".into(),
            colunas: vec!["Processos".into()],
            linhas: vec![Linha {
                rotulo: "Em andamento".into(),
                valores: vec!["12".into()],
            }],
        }],
    )
    .unwrap();
    (banco, origem)
}

#[test]
fn cli_status_web_guarda_oferta_para_painel() {
    for (indice, custo_painel, trilha) in [
        (
            "__sem_indice",
            2,
            vec![
                "GET procedimento_controlar",
                "GET procedimento_controlar",
                "GET painel_controle_visualizar",
            ],
        ),
        (
            "__indice",
            1,
            vec![
                "GET procedimento_controlar",
                "GET painel_controle_visualizar",
            ],
        ),
    ] {
        let ((local, web, painel), eventos) =
            com_bancada(Modo::Desconhecida, estado_com_painel, |chamar| {
                (
                    chamar(&["--json", "status", indice]),
                    chamar(&["--json", "status", "--verificar-controle-web", indice]),
                    chamar(&["--json", "unidade", "painel", indice]),
                )
            });
        for saida in [&local, &web, &painel] {
            assert!(
                saida.status.success(),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        let local: Value = serde_json::from_slice(&local.stdout).unwrap();
        assert_eq!(local["acesso_remoto"], false);
        let web: Value = serde_json::from_slice(&web.stdout).unwrap();
        assert_eq!(web["controle_web"], "observado");
        assert_eq!(web["unidade_exibida"], "TESTE");
        let painel: Value = serde_json::from_slice(&painel.stdout).unwrap();
        assert_eq!(painel["unidade"], "TESTE");
        assert_eq!(painel["quadros"][0]["linhas"][0]["valores"], json!(["12"]));
        assert_eq!(painel["requisicoes"], custo_painel);
        assert_eq!(eventos, trilha);
    }
}

#[test]
fn cli_painel_reusa_oferta_guardada_por_unidade_atual() {
    let ((painel, outra), eventos) = com_bancada(Modo::Desconhecida, estado_com_painel, |chamar| {
        assert!(chamar(&["--json", "unidade", "atual"]).status.success());
        (
            chamar(&["--json", "unidade", "painel"]),
            chamar(&["--json", "--unidade", "OUTRA", "unidade", "painel"]),
        )
    });
    assert!(painel.status.success());
    let lida: Value = serde_json::from_slice(&painel.stdout).unwrap();
    assert_eq!(lida["unidade"], "TESTE");
    assert_eq!(lida["quadros"][0]["linhas"][0]["valores"], json!(["12"]));
    assert_eq!(lida["requisicoes"], 1);
    falha(&outra, "UnidadeDiferente");
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET painel_controle_visualizar",
            "GET procedimento_controlar"
        ]
    );
}

#[test]
fn cli_painel_recusa_o_cenario_sem_oferta() {
    let ((saida, texto), eventos) = com_bancada(
        Modo::Desconhecida,
        || estado(Modo::Desconhecida),
        |chamar| {
            (
                chamar(&["--json", "unidade", "painel"]),
                chamar(&["unidade", "painel"]),
            )
        },
    );
    falha(&saida, "PainelNaoOferecido");
    assert_eq!(texto.status.code(), Some(1));
    assert!(texto.stdout.is_empty());
    let erro = String::from_utf8(texto.stderr).unwrap();
    assert!(erro.contains("Painel de controle indisponível"), "{erro}");
    assert!(erro.contains("PainelNaoOferecido"), "{erro}");
    assert_eq!(
        eventos,
        ["GET procedimento_controlar", "GET procedimento_controlar"]
    );
}

#[test]
fn cli_painel_nao_usa_observacoes_de_outro_escopo() {
    let (saida, eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (banco, origem) = estado(Modo::Desconhecida);
            let quadros = [Quadro {
                titulo: "Quadro de outro escopo".into(),
                rotulo: "Tipo".into(),
                colunas: vec!["Processos".into()],
                linhas: vec![Linha {
                    rotulo: "Em andamento".into(),
                    valores: vec!["37".into()],
                }],
            }];
            guardar(&banco, &origem, CENARIO, "OUTRA", &quadros).unwrap();
            guardar(&banco, &origem, "outro-cenario", "TESTE", &quadros).unwrap();
            (banco, origem)
        },
        |chamar| chamar(&["--json", "--unidade", "TESTE", "unidade", "painel"]),
    );
    falha(&saida, "PainelNaoOferecido");
    assert_eq!(eventos, ["GET procedimento_controlar"]);
}
