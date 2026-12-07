//! CLI real, proxy TLS local, anti-IES e SQLite: hipótese sintética #874.
use super::*;
use iesei::documentos_simulados::{Processo, registrar_processo};
use iesei::pesquisa_processo::{Criterios, Pagina, registrar_pagina, registrar_sem_resultado};
use rusqlite::params;

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    let unidade = UnidadeExibida::nova("TESTE").unwrap();
    for termo in [
        "Ana",
        "Bia",
        "Caio",
        "Duda",
        "Ambiguo",
        "SemSugestoes",
        "Alias",
        "Tab",
        "Lf",
        "Cr",
        "Crlf",
    ] {
        banco
            .execute(
                "INSERT INTO pesquisa_contato_consulta VALUES (?1,?2,'TESTE',?3)",
                params![instalacao.url_base(), CENARIO, termo],
            )
            .unwrap();
    }
    for (termo, pos, id, rotulo) in [
        ("Ana", 0, "007", "Ana"),
        ("Bia", 0, "7", "Bia"),
        ("Caio", 0, "8", "Caio"),
        ("Duda", 0, "9", "Duda"),
        ("Ambiguo", 0, "007", "Ana"),
        ("Ambiguo", 1, "7", "Bia"),
        ("Alias", 0, "00 7", "Pessoa"),
        ("Tab", 0, "00\t7", "Pessoa"),
        ("Lf", 0, "00\n7", "Pessoa"),
        ("Cr", 0, "00\r7", "Pessoa"),
        ("Crlf", 0, "00\r\n7", "Pessoa"),
    ] {
        banco
            .execute(
                "INSERT INTO pesquisa_contato_item VALUES (?1,?2,'TESTE',?3,?4,?5,?6)",
                params![instalacao.url_base(), CENARIO, termo, pos, id, rotulo],
            )
            .unwrap();
    }
    // As duas coortes têm total e faixa iguais, mas NUPs completamente distintos.
    for (id, papel, base) in [
        ("007", "interessado", 100),
        ("7", "interessado", 200),
        ("007", "remetente", 300),
        ("007", "destinatario", 400),
        ("007", "interessado,remetente", 500),
        ("007", "interessado,destinatario", 600),
        ("007", "remetente,destinatario", 700),
        ("007", "interessado,remetente,destinatario", 800),
    ] {
        let criterios = Criterios {
            tipo_id: "",
            de: "",
            ate: "",
            id_contato: id,
            papel,
            descricao: "",
            observacao: "",
        };
        for n in base + 1..=base + 4 {
            registrar_processo(
                banco,
                instalacao,
                CENARIO,
                &Processo {
                    id: n.to_string(),
                    nup: format!("00002.{n:06}/2026-00"),
                    unidade: "TESTE".into(),
                },
            )
            .unwrap();
        }
        for numero in 1..=2 {
            let inicio = (numero - 1) * 2 + 1;
            registrar_pagina(
                banco,
                instalacao,
                CENARIO,
                &unidade,
                criterios,
                &Pagina {
                    numero: u32::try_from(numero).unwrap(),
                    inicio,
                    fim: inicio + 1,
                    total: 4,
                    ids: vec![(base + inicio).to_string(), (base + inicio + 1).to_string()],
                },
            )
            .unwrap();
        }
    }
    for papel in ["interessado", "remetente"] {
        registrar_sem_resultado(
            banco,
            instalacao,
            CENARIO,
            &unidade,
            Criterios {
                tipo_id: "",
                de: "",
                ate: "",
                id_contato: "8",
                papel,
                descricao: "",
                observacao: "",
            },
        )
        .unwrap();
    }
    registrar_sem_resultado(
        banco,
        instalacao,
        CENARIO,
        &unidade,
        Criterios {
            tipo_id: "",
            de: "",
            ate: "",
            id_contato: "00 7",
            papel: "interessado",
            descricao: "",
            observacao: "",
        },
    )
    .unwrap();
}

#[test]
fn cli_interessado_nao_converte_controles_em_outra_identidade() {
    for (termo, pedidos, codigo) in [
        ("Alias", 4, 0),
        ("Tab", 3, 1),
        ("Lf", 3, 1),
        ("Cr", 3, 1),
        ("Crlf", 3, 1),
    ] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &["--json", "processo", "buscar", "--interessado", termo],
            EstadoDeBusca::ContatoProcessual(pedidos),
        );
        assert_eq!(saida.status.code(), Some(codigo), "{termo}");
        if codigo == 0 {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["interessado"]["id"], "00 7");
            assert_eq!(json["interessado"]["rotulo"], "Pessoa");
            assert_eq!(json["resultado"], "sem_resultado");
        } else {
            assert_eq!(saida.stdout, b"", "{termo}");
        }
    }
}

#[test]
fn cli_interessado_isola_identidade_nas_duas_paginas() {
    for (nome, id, base) in [("Ana", "007", 100), ("Bia", "7", 200)] {
        for (pagina, inicio, requisicoes) in [("1", 1, 4), ("2", 3, 5)] {
            let pasta = Pasta::nova();
            let saida = executar_com_estado(
                &pasta,
                &[
                    "--json",
                    "processo",
                    "buscar",
                    "--interessado",
                    nome,
                    "--pagina",
                    pagina,
                ],
                EstadoDeBusca::ContatoProcessual(requisicoes),
            );
            assert_eq!(
                saida.status.code(),
                Some(0),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(
                json["interessado"],
                serde_json::json!({"id":id,"rotulo":nome,"papel":"interessado"})
            );
            assert_eq!(json["resultado"], "lista");
            assert_eq!(json["termo"], "");
            assert_eq!(json["unidade"], "TESTE");
            assert_eq!(json["requisicoes"], requisicoes);
            assert_eq!(json["total_declarado"], 4);
            assert_eq!(
                json["faixa_observada"],
                serde_json::json!({"inicio":inicio,"fim":inicio+1})
            );
            assert_eq!(json["linhas_ausentes_da_faixa"], 0);
            assert_eq!(
                json["processos"],
                serde_json::json!([
                    {"numero":format!("00002.{:06}/2026-00",base+inicio)},
                    {"numero":format!("00002.{:06}/2026-00",base+inicio+1)}
                ])
            );
        }
    }
}

#[test]
fn cli_interessado_zero_observado_nao_e_coorte_ausente_ou_autocomplete_vazio() {
    for (nome, pedidos, codigo) in [
        ("Caio", 4, 0),
        ("Duda", 4, 1),
        ("Ambiguo", 3, 1),
        ("SemSugestoes", 3, 1),
        ("ConsultaDesconhecida", 3, 1),
    ] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &["--json", "processo", "buscar", "--interessado", nome],
            EstadoDeBusca::ContatoProcessual(pedidos),
        );
        assert_eq!(
            saida.status.code(),
            Some(codigo),
            "{nome}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if codigo == 0 {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["resultado"], "sem_resultado");
            assert_eq!(json["interessado"]["id"], "8");
            assert_eq!(json["total_declarado"], 0);
            assert_eq!(json["processos"], serde_json::json!([]));
            assert_eq!(json["requisicoes"], 4);
        } else {
            assert_eq!(saida.stdout, b"", "{nome}");
        }
    }
}

#[test]
fn cli_contato_com_papel_interessado_reusa_coorte_e_paginacao() {
    for (nome, base) in [("Ana", 100), ("Bia", 200)] {
        for (pagina, inicio, requisicoes) in [("1", 1, 4), ("2", 3, 5)] {
            let pasta = Pasta::nova();
            let saida = executar_com_estado(
                &pasta,
                &[
                    "--json",
                    "processo",
                    "buscar",
                    "--contato",
                    nome,
                    "--papel-contato",
                    "interessado",
                    "--pagina",
                    pagina,
                ],
                EstadoDeBusca::ContatoProcessual(requisicoes),
            );
            assert_eq!(
                saida.status.code(),
                Some(0),
                "{}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            let id = if nome == "Ana" { "007" } else { "7" };
            assert_eq!(
                json["contato"],
                serde_json::json!({"id":id,"rotulo":nome,"papeis":["interessado"]})
            );
            assert!(json.get("interessado").is_none());
            assert_eq!(json["resultado"], "lista");
            assert_eq!(json["requisicoes"], requisicoes);
            assert_eq!(json["total_declarado"], 4);
            assert_eq!(
                json["faixa_observada"],
                serde_json::json!({"inicio":inicio,"fim":inicio+1})
            );
            assert_eq!(
                json["processos"],
                serde_json::json!([
                    {"numero":format!("00002.{:06}/2026-00",base+inicio)},
                    {"numero":format!("00002.{:06}/2026-00",base+inicio+1)}
                ])
            );
        }
    }
}

#[test]
fn cli_contato_com_papel_interessado_distingue_zero_e_desconhecido() {
    for (nome, codigo) in [("Caio", 0), ("Duda", 1)] {
        let pasta = Pasta::nova();
        let saida = executar_com_estado(
            &pasta,
            &[
                "--json",
                "processo",
                "buscar",
                "--contato",
                nome,
                "--papel-contato",
                "interessado",
            ],
            EstadoDeBusca::ContatoProcessual(4),
        );
        assert_eq!(
            saida.status.code(),
            Some(codigo),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if codigo == 0 {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["resultado"], "sem_resultado");
            assert_eq!(json["total_declarado"], 0);
            assert_eq!(json["requisicoes"], 4);
            assert!(json.get("faixa_observada").is_none());
        } else {
            assert!(saida.stdout.is_empty());
        }
    }
}

#[test]
fn cli_contato_isola_todos_os_conjuntos_de_papeis_na_paginacao() {
    for (papeis, esperados, base) in [
        (&["remetente"][..], &["remetente"][..], 300),
        (&["destinatario"][..], &["destinatario"][..], 400),
        (
            &["remetente", "interessado"][..],
            &["interessado", "remetente"][..],
            500,
        ),
        (
            &["interessado", "destinatario"][..],
            &["interessado", "destinatario"][..],
            600,
        ),
        (
            &["destinatario", "remetente"][..],
            &["remetente", "destinatario"][..],
            700,
        ),
        (
            &["interessado", "remetente", "destinatario"][..],
            &["interessado", "remetente", "destinatario"][..],
            800,
        ),
        (
            &[][..],
            &["interessado", "remetente", "destinatario"][..],
            800,
        ),
    ] {
        for (pagina, inicio, requisicoes) in [("1", 1, 4), ("2", 3, 5)] {
            let pasta = Pasta::nova();
            let mut args = vec!["--json", "processo", "buscar", "--contato", "Ana"];
            for papel in papeis {
                args.extend(["--papel-contato", *papel]);
            }
            args.extend(["--pagina", pagina]);
            let saida =
                executar_com_estado(&pasta, &args, EstadoDeBusca::ContatoProcessual(requisicoes));
            assert_eq!(
                saida.status.code(),
                Some(0),
                "{papeis:?}: {}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(
                json["contato"],
                serde_json::json!({"id":"007","rotulo":"Ana","papeis":esperados})
            );
            assert!(json.get("interessado").is_none());
            assert_eq!(json["resultado"], "lista");
            assert_eq!(json["requisicoes"], requisicoes);
            assert_eq!(json["total_declarado"], 4);
            assert_eq!(
                json["faixa_observada"],
                serde_json::json!({"inicio":inicio,"fim":inicio+1})
            );
            assert_eq!(
                json["processos"],
                serde_json::json!([
                    {"numero":format!("00002.{:06}/2026-00",base+inicio)},
                    {"numero":format!("00002.{:06}/2026-00",base+inicio+1)}
                ])
            );
        }
    }
}

#[test]
fn cli_contato_nao_infere_zero_de_outro_conjunto_de_papeis() {
    for (papeis, codigo) in [
        (&["remetente"][..], 0),
        (&["destinatario"][..], 1),
        (&["remetente", "interessado"][..], 1),
        (&[][..], 1),
    ] {
        let pasta = Pasta::nova();
        let mut args = vec!["--json", "processo", "buscar", "--contato", "Caio"];
        for papel in papeis {
            args.extend(["--papel-contato", *papel]);
        }
        let saida = executar_com_estado(&pasta, &args, EstadoDeBusca::ContatoProcessual(4));
        assert_eq!(
            saida.status.code(),
            Some(codigo),
            "{papeis:?}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        if codigo == 0 {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(
                json["contato"],
                serde_json::json!({"id":"8","rotulo":"Caio","papeis":["remetente"]})
            );
            assert_eq!(json["resultado"], "sem_resultado");
            assert_eq!(json["total_declarado"], 0);
            assert_eq!(json["processos"], serde_json::json!([]));
        } else {
            assert!(saida.stdout.is_empty());
        }
    }
}

#[test]
fn cli_catalogo_contato_lista_sem_selecionar_ou_pesquisar() {
    for (termo, esperado) in [
        (
            "Ambiguo",
            serde_json::json!([{"id":"007","rotulo":"Ana"},{"id":"7","rotulo":"Bia"}]),
        ),
        ("SemSugestoes", serde_json::json!([])),
    ] {
        let saida = executar_com_estado(
            &Pasta::nova(),
            &["contato", "buscar", termo, "--json"],
            EstadoDeBusca::ContatoProcessual(3),
        );
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["unidade"], "TESTE");
        assert_eq!(json["requisicoes"], 3);
        assert_eq!(json["sugestoes"], esperado);
    }
}
