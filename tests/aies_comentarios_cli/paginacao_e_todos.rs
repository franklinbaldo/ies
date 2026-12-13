//! Testes E2E de `processo comentarios --todos`, `--pagina` e `--todas` no anti-IES.
use super::{CENARIO, Modo, NUP, com_bancada, estado};
use iesei::comentarios::{self, Comentario, Observacao, Visao};
use serde_json::{Value, json};

#[test]
fn cli_alterna_para_ver_todos_e_revela_comentarios_de_documento() {
    let ((), eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Completa);
            comentarios::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                &Observacao {
                    visao: Visao::Todos,
                    total_declarado: 2,
                    itens: vec![
                        Comentario {
                            id: "42".into(),
                            data_hora: "10/11/2026 08:00".into(),
                            unidade: "TESTE".into(),
                            usuario: "operador".into(),
                            texto: "Comentário no processo".into(),
                            protocolo: None,
                            tipo: None,
                        },
                        Comentario {
                            id: "43".into(),
                            data_hora: "10/11/2026 09:00".into(),
                            unidade: "TESTE".into(),
                            usuario: "operador".into(),
                            texto: "Comentário no documento".into(),
                            protocolo: Some("1000001".into()),
                            tipo: Some("Despacho".into()),
                        },
                    ],
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let padrao = chamar(&["--json", "processo", "comentarios", NUP]);
            assert!(
                padrao.status.success(),
                "{}",
                String::from_utf8_lossy(&padrao.stderr)
            );
            let p_json: Value = serde_json::from_slice(&padrao.stdout).unwrap();
            assert_eq!(p_json["visao"], "P");
            assert_eq!(p_json["total"], 1);
            assert_eq!(p_json["lista_completa"], true);
            assert_eq!(p_json["comentarios"][0]["id"], "42");

            let todos = chamar(&["--json", "processo", "comentarios", NUP, "--todos"]);
            assert!(
                todos.status.success(),
                "{}",
                String::from_utf8_lossy(&todos.stderr)
            );
            let t_json: Value = serde_json::from_slice(&todos.stdout).unwrap();
            assert_eq!(t_json["visao"], "T");
            assert_eq!(t_json["total"], 2);
            assert_eq!(t_json["lista_completa"], true);
            assert_eq!(t_json["comentarios"].as_array().unwrap().len(), 2);
            assert_eq!(t_json["comentarios"][1]["id"], "43");
            assert_eq!(t_json["comentarios"][1]["protocolo"], "1000001");
            assert_eq!(t_json["comentarios"][1]["tipo"], "Despacho");
        },
    );
    let posts_lista = eventos
        .iter()
        .filter(|e| *e == "POST comentario_listar")
        .count();
    assert_eq!(
        posts_lista, 1,
        "apenas --todos deve enviar POST hdnVisualizacao=T; eventos={eventos:?}"
    );
}

#[test]
fn cli_pagina_comentarios_com_pagina_e_todas_em_lista_com_55_registros() {
    let ((), _eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Completa);
            let itens: Vec<Comentario> = (1..=55)
                .map(|i| Comentario {
                    id: format!("{}", 100 + i),
                    data_hora: "10/11/2026 08:00".into(),
                    unidade: "TESTE".into(),
                    usuario: "operador".into(),
                    texto: format!("Comentário {i}"),
                    protocolo: None,
                    tipo: None,
                })
                .collect();
            comentarios::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                &Observacao {
                    visao: Visao::Processo,
                    total_declarado: itens.len(),
                    itens,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let p1 = chamar(&["--json", "processo", "comentarios", NUP]);
            assert!(
                p1.status.success(),
                "{}",
                String::from_utf8_lossy(&p1.stderr)
            );
            let j1: Value = serde_json::from_slice(&p1.stdout).unwrap();
            assert_eq!(j1["total"], 55);
            assert_eq!(j1["lista_completa"], false);
            assert_eq!(j1["faixa_observada"], json!({"inicio": 1, "fim": 50}));
            assert_eq!(j1["comentarios"].as_array().unwrap().len(), 50);

            let p2 = chamar(&["--json", "processo", "comentarios", NUP, "--pagina", "2"]);
            assert!(
                p2.status.success(),
                "{}",
                String::from_utf8_lossy(&p2.stderr)
            );
            let j2: Value = serde_json::from_slice(&p2.stdout).unwrap();
            assert_eq!(j2["total"], 55);
            assert_eq!(j2["pagina"], 2);
            assert_eq!(j2["lista_completa"], false);
            assert_eq!(j2["faixa_observada"], json!({"inicio": 51, "fim": 55}));
            let itens2 = j2["comentarios"].as_array().unwrap();
            assert_eq!(itens2.len(), 5);
            assert_eq!(itens2[0]["id"], "151");
            assert_eq!(itens2[4]["id"], "155");

            let todas = chamar(&["--json", "processo", "comentarios", NUP, "--todas"]);
            assert!(
                todas.status.success(),
                "{}",
                String::from_utf8_lossy(&todas.stderr)
            );
            let jt: Value = serde_json::from_slice(&todas.stdout).unwrap();
            assert_eq!(jt["total"], 55);
            assert_eq!(jt["lista_completa"], true);
            assert_eq!(jt["faixa_observada"], json!({"inicio": 1, "fim": 55}));
            assert_eq!(jt["comentarios"].as_array().unwrap().len(), 55);

            let fora = chamar(&["--json", "processo", "comentarios", NUP, "--pagina", "3"]);
            assert!(!fora.status.success(), "página 3 inexistente deve falhar");
        },
    );
}

#[test]
fn cli_pagina_comentarios_documentais_com_pagina_e_todas_com_55_registros() {
    use iesei::documentos_simulados::{self, Processo, Tipo};
    let ((), _eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            documentos_simulados::registrar_processo(
                &banco,
                &origem,
                CENARIO,
                &Processo {
                    id: "10".into(),
                    nup: NUP.into(),
                    unidade: "TESTE".into(),
                },
            )
            .unwrap();
            documentos_simulados::registrar_tipo(
                &banco,
                &origem,
                CENARIO,
                "10",
                &Tipo {
                    id: "7".into(),
                    nome: "Despacho".into(),
                },
            )
            .unwrap();
            let doc =
                documentos_simulados::criar(&banco, &origem, CENARIO, "10", "7", "alvo").unwrap();
            assert_eq!(doc.numero_sei, "1000001");
            let itens: Vec<Comentario> = (1..=55)
                .map(|i| Comentario {
                    id: format!("{}", 200 + i),
                    data_hora: "10/11/2026 08:00".into(),
                    unidade: "TESTE".into(),
                    usuario: "operador".into(),
                    texto: format!("Comentário doc {i}"),
                    protocolo: Some("1000001".into()),
                    tipo: Some("Despacho".into()),
                })
                .collect();
            comentarios::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                &Observacao {
                    visao: Visao::Todos,
                    total_declarado: itens.len(),
                    itens,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let p1 = chamar(&[
                "--json",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                "1000001",
            ]);
            assert!(
                p1.status.success(),
                "{}",
                String::from_utf8_lossy(&p1.stderr)
            );
            let j1: Value = serde_json::from_slice(&p1.stdout).unwrap();
            assert_eq!(j1["visao"], "A");
            assert_eq!(j1["total"], 55);
            assert_eq!(j1["lista_completa"], false);
            assert_eq!(j1["faixa_observada"], json!({"inicio": 1, "fim": 50}));
            assert_eq!(j1["comentarios"].as_array().unwrap().len(), 50);

            let p2 = chamar(&[
                "--json",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                "1000001",
                "--pagina",
                "2",
            ]);
            assert!(
                p2.status.success(),
                "{}",
                String::from_utf8_lossy(&p2.stderr)
            );
            let j2: Value = serde_json::from_slice(&p2.stdout).unwrap();
            assert_eq!(j2["total"], 55);
            assert_eq!(j2["pagina"], 2);
            assert_eq!(j2["lista_completa"], false);
            assert_eq!(j2["faixa_observada"], json!({"inicio": 51, "fim": 55}));
            assert_eq!(j2["comentarios"].as_array().unwrap().len(), 5);
            assert_eq!(j2["comentarios"][0]["id"], "251");

            let todas = chamar(&[
                "--json",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                "1000001",
                "--todas",
            ]);
            assert!(
                todas.status.success(),
                "{}",
                String::from_utf8_lossy(&todas.stderr)
            );
            let jt: Value = serde_json::from_slice(&todas.stdout).unwrap();
            assert_eq!(jt["total"], 55);
            assert_eq!(jt["lista_completa"], true);
            assert_eq!(jt["faixa_observada"], json!({"inicio": 1, "fim": 55}));
            assert_eq!(jt["comentarios"].as_array().unwrap().len(), 55);

            let fora = chamar(&[
                "--json",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                "1000001",
                "--pagina",
                "3",
            ]);
            assert!(!fora.status.success(), "página 3 inexistente deve falhar");
        },
    );
}
