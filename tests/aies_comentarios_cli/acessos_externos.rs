use super::{CENARIO, Modo, NUP, com_bancada, estado, falha};
use iesei::processo_acessos_externos::{Item, guardar};
use serde_json::Value;

#[path = "acessos_externos/liberacao_reuso.rs"]
mod liberacao_reuso;

#[path = "acessos_externos/cancelamento_arvore.rs"]
mod cancelamento_arvore;

#[path = "acessos_externos/jornada_com_pontos.rs"]
mod jornada_com_pontos;
#[path = "acessos_externos/parcial.rs"]
mod parcial;

const COMANDO: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "processo",
    "acessos-externos",
    NUP,
];
const COMANDO_SEM_UNIDADE: &[&str] = &["--json", "processo", "acessos-externos", NUP];

fn item(id: &str, cancelada_em: &str) -> Item {
    Item {
        id: id.into(),
        destinatario: "Pessoa & teste".into(),
        email: "pessoa@example.invalid".into(),
        unidade_que_liberou: "TESTE".into(),
        liberada_em: "10/11/2026 08:00".into(),
        validade: "10/12/2026".into(),
        visualizacao: String::new(),
        cancelada_em: cancelada_em.into(),
    }
}

#[test]
fn cli_lista_acessos_externos_ativos_e_cancelados_sem_post() {
    for itens in [vec![], vec![item("007", ""), item("7", "10/11/2026 08:30")]] {
        let total = itens.len();
        let (saida, eventos) = com_bancada(
            Modo::Desconhecida,
            move || {
                let (mut banco, origem) = estado(Modo::Desconhecida);
                guardar(&mut banco, &origem, CENARIO, "10", "TESTE", &itens).unwrap();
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
        assert_eq!(resposta["processo"], NUP);
        assert_eq!(resposta["total"], total);
        assert_eq!(resposta["requisicoes"], eventos.len());
        if total == 2 {
            assert_eq!(resposta["itens"][0]["id"], "007");
            assert_eq!(resposta["itens"][0]["email"], "pessoa@example.invalid");
            assert_eq!(resposta["itens"][0]["destinatario"], "Pessoa & teste");
            assert_eq!(resposta["itens"][1]["id"], "7");
            assert_eq!(resposta["itens"][1]["cancelada_em"], "10/11/2026 08:30");
        }
        assert_eq!(
            eventos,
            [
                "GET procedimento_controlar",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET acesso_externo_gerenciar"
            ]
        );
    }
}

#[test]
fn oferta_guardada_reduz_a_segunda_leitura_com_unidade_conferida() {
    let ((primeira, segunda, sem_indice, outra_unidade), eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[item("007", "")],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let sem_indice = [COMANDO, &["__sem_indice"]].concat();
            let outra_unidade = [
                "--json",
                "--unidade",
                "OUTRA",
                "processo",
                "acessos-externos",
                NUP,
            ];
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
    let primeira = json(&primeira);
    let segunda = json(&segunda);
    let sem_indice = json(&sem_indice);
    assert_eq!(primeira["itens"], segunda["itens"]);
    assert_eq!(primeira["total"], segunda["total"]);
    assert_eq!(primeira["processo"], segunda["processo"]);
    assert_eq!(primeira["itens"], sem_indice["itens"]);
    assert_eq!(primeira["total"], sem_indice["total"]);
    assert_eq!(primeira["processo"], sem_indice["processo"]);
    assert_eq!(primeira["requisicoes"], 4);
    assert_eq!(segunda["requisicoes"], 1);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert!(!outra_unidade.status.success());
    assert_eq!(
        eventos[..9],
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
        ]
    );
    assert!(!eventos[9..].is_empty());
    assert!(
        eventos[9..]
            .iter()
            .all(|evento| evento != "GET acesso_externo_gerenciar")
    );
}

#[test]
fn abertura_do_processo_antecipa_a_oferta_de_acessos() {
    let ((primeira, segunda, sem_indice), eventos) = com_bancada(
        Modo::Completa,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[item("007", "")],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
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
            let sem_indice = [COMANDO_SEM_UNIDADE, &["__sem_indice"]].concat();
            (
                chamar(COMANDO_SEM_UNIDADE),
                chamar(COMANDO_SEM_UNIDADE),
                chamar(&sem_indice),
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
    let primeira = json(&primeira);
    let segunda = json(&segunda);
    let sem_indice = json(&sem_indice);
    for campo in ["itens", "total", "processo"] {
        assert_eq!(primeira[campo], segunda[campo]);
        assert_eq!(primeira[campo], sem_indice[campo]);
    }
    assert_eq!(primeira["requisicoes"], 1);
    assert_eq!(segunda["requisicoes"], 1);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
        ]
    );
}

#[test]
fn cli_recusa_acesso_externo_sem_oferta_na_unidade() {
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
                &[item("007", "")],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| chamar(COMANDO),
    );
    falha(&saida, "AcessoExternoNaoOferecido");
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
fn cli_cancela_apenas_o_acesso_pedido_com_um_post() {
    let ((previa, antes, confirmada, depois, repetida), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[item("007", ""), item("7", "")],
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let mut args = vec![
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "cancelar-acesso-externo",
                NUP,
                "--acesso",
                "007",
                "--motivo",
                "Revogação solicitada",
            ];
            let previa = chamar(&args);
            let antes = chamar(COMANDO);
            args.push("--confirmar");
            let confirmada = chamar(&args);
            let depois = chamar(COMANDO);
            let repetida = chamar(&args);
            (previa, antes, confirmada, depois, repetida)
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
    assert_eq!(json(&previa)["estado"], "previa");
    assert_eq!(json(&antes)["itens"][0]["cancelada_em"], "");
    let confirmada = json(&confirmada);
    assert_eq!(confirmada["estado"], "cancelado");
    assert_eq!(confirmada["id_acesso_externo"], "007");
    let depois = json(&depois);
    assert_eq!(
        depois["itens"][0]["cancelada_em"],
        confirmada["cancelada_em"]
    );
    assert_eq!(depois["itens"][1]["id"], "7");
    assert_eq!(depois["itens"][1]["cancelada_em"], "");
    falha(&repetida, "AcessoExternoJaCancelado");
    let idx = eventos
        .iter()
        .position(|evento| evento == "POST acesso_externo_cancelar")
        .unwrap();
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.starts_with("POST "))
            .count(),
        1
    );
    assert_eq!(
        eventos.get(idx + 1).map(String::as_str),
        Some("GET acesso_externo_gerenciar")
    );
}

#[test]
fn cli_libera_acesso_uma_vez_e_rele_o_destinatario_exato() {
    use iesei::processo_acessos_externos::liberacao::{Contato, Oferta, guardar as ofertar};

    let ((previa, antes, confirmada, depois), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[item("007", "")],
            )
            .unwrap();
            let oferta = Oferta {
                remetente: "unidade@example.test".into(),
                contatos: vec![
                    Contato {
                        id: "007".into(),
                        nome: "Pessoa Nova".into(),
                        email: "nova@example.test".into(),
                        participante: "032".into(),
                        externo: "080".into(),
                    },
                    Contato {
                        id: "7".into(),
                        nome: "Pessoa Nova Silva".into(),
                        email: "vizinha@example.test".into(),
                        participante: "32".into(),
                        externo: "80".into(),
                    },
                ],
            };
            ofertar(&mut banco, &origem, CENARIO, "10", "TESTE", &oferta).unwrap();
            (banco, origem)
        },
        |chamar| {
            let mut args = vec![
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "30",
                "--motivo",
                "Ensaio de bancada",
            ];
            let previa = chamar(&args);
            let antes = chamar(COMANDO);
            args.push("--confirmar");
            let confirmada = chamar(&args);
            let depois = chamar(COMANDO);
            (previa, antes, confirmada, depois)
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
    let antes = json(&antes);
    let previa = json(&previa);
    assert_eq!(previa["estado"], "previa");
    assert_eq!(previa["destinatario"], "Pessoa Nova");
    assert_eq!(previa["id_contato"], "007");
    assert_eq!(previa["email"], "nova@example.test");
    assert_eq!(previa["id_remetente"], "1");
    assert_eq!(previa["motivo"], "Ensaio de bancada");
    assert_eq!(previa["dias"], 30);
    assert!(previa["id_acesso_externo"].is_null());
    assert!(previa.get("senha").is_none());
    assert_eq!(antes["total"], 1);
    let confirmada = json(&confirmada);
    assert_eq!(confirmada["estado"], "liberado");
    assert_eq!(confirmada["id_acesso_externo"], "8");
    let depois = json(&depois);
    assert_eq!(depois["total"], 2);
    assert_eq!(depois["itens"][0], antes["itens"][0]);
    assert_eq!(depois["itens"][1]["email"], "nova@example.test");
    let post = "POST acesso_externo_disponibilizar";
    let indice = eventos.iter().position(|evento| evento == post).unwrap();
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == post)
            .count(),
        1
    );
    assert_eq!(
        &eventos[indice - 2..=indice + 1],
        [
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
            post,
            "GET acesso_externo_gerenciar",
        ],
    );
}

#[test]
fn cli_recusa_destinatario_ambiguo_e_email_divergente_sem_liberar() {
    use iesei::processo_acessos_externos::liberacao::{Contato, Oferta, guardar as ofertar};

    let ((antes, ambigua, divergente, depois), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
            guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                "TESTE",
                &[item("007", "")],
            )
            .unwrap();
            let contato = |id: &str, nome: &str, email: &str| Contato {
                id: id.into(),
                nome: nome.into(),
                email: email.into(),
                participante: id.into(),
                externo: id.into(),
            };
            let oferta = Oferta {
                remetente: "unidade@example.test".into(),
                contatos: vec![
                    contato("007", "Pessoa Homonima", "primeira@example.test"),
                    contato("7", "Pessoa Homonima", "segunda@example.test"),
                    contato("8", "Pessoa Unica", "correto@example.test"),
                ],
            };
            ofertar(&mut banco, &origem, CENARIO, "10", "TESTE", &oferta).unwrap();
            (banco, origem)
        },
        |chamar| {
            let antes = chamar(COMANDO);
            let tentar = |nome: &str, email: &str| {
                chamar(&[
                    "--json",
                    "--unidade",
                    "TESTE",
                    "processo",
                    "liberar-acesso-externo",
                    NUP,
                    "--destinatario",
                    nome,
                    "--email",
                    email,
                    "--dias",
                    "30",
                    "--motivo",
                    "Ensaio de bancada",
                    "--confirmar",
                ])
            };
            let ambigua = tentar("Pessoa Homonima", "primeira@example.test");
            let divergente = tentar("Pessoa Unica", "outro@example.test");
            let depois = chamar(COMANDO);
            (antes, ambigua, divergente, depois)
        },
    );
    for (saida, mensagem) in [
        (&ambigua, "Destinatário não identificado de forma única"),
        (&divergente, "O e-mail solicitado diverge do cadastro"),
    ] {
        assert!(!saida.status.success());
        assert!(saida.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&saida.stderr);
        assert!(stderr.contains(mensagem), "stderr: {stderr}");
    }
    let json = |saida: &std::process::Output| -> Value {
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice(&saida.stdout).unwrap()
    };
    let antes = json(&antes);
    let depois = json(&depois);
    assert_eq!(antes["total"], 1);
    assert_eq!(antes["itens"], depois["itens"]);
    assert_eq!(antes["total"], depois["total"]);
    assert!(
        !eventos
            .iter()
            .any(|e| e == "POST acesso_externo_disponibilizar")
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "POST contato_auto_completar_acesso_externo")
            .count(),
        2
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "POST acesso_externo_dados_destinatario")
            .count(),
        1
    );
}
