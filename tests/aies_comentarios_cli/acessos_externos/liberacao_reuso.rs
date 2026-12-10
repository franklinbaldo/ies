use super::super::{CENARIO, Modo, NUP, com_bancada, estado};
use super::item;
use iesei::processo_acessos_externos::guardar;
use iesei::processo_acessos_externos::liberacao::{Contato, Oferta, guardar as ofertar};
use serde_json::Value;

const LISTAR: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "processo",
    "acessos-externos",
    NUP,
];
const LIBERAR: &[&str] = &[
    "--json",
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
const REVOGAR: &[&str] = &[
    "--json",
    "processo",
    "cancelar-acesso-externo",
    NUP,
    "--motivo",
    "Fim do ensaio",
    "--acesso",
];

fn preparar() -> (rusqlite::Connection, iesei::instalacao::Instalacao) {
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
    ofertar(
        &mut banco,
        &origem,
        CENARIO,
        "10",
        "TESTE",
        &Oferta {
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
        },
    )
    .unwrap();
    (banco, origem)
}

fn json(saida: &std::process::Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn lista_guardada_reduz_abertura_sem_reusar_consultas_de_contato() {
    let ((previa_quente, confirmado_quente), eventos_quentes) =
        com_bancada(Modo::Completa, preparar, |chamar| {
            assert!(chamar(LISTAR).status.success());
            let previa = chamar(LIBERAR);
            let confirmado = chamar(&[LIBERAR, &["--confirmar"]].concat());
            (previa, confirmado)
        });
    let ((previa_fria, confirmado_frio), eventos_frios) =
        com_bancada(Modo::Desconhecida, preparar, |chamar| {
            let previa = chamar(LIBERAR);
            let confirmado = chamar(&[LIBERAR, &["--confirmar"]].concat());
            (previa, confirmado)
        });

    let previa_quente = json(&previa_quente);
    let confirmado_quente = json(&confirmado_quente);
    let previa_fria = json(&previa_fria);
    let confirmado_frio = json(&confirmado_frio);
    for campo in [
        "processo",
        "destinatario",
        "id_contato",
        "email",
        "id_remetente",
        "motivo",
    ] {
        assert_eq!(previa_quente[campo], previa_fria[campo]);
        assert_eq!(confirmado_quente[campo], confirmado_frio[campo]);
    }
    assert_eq!(previa_quente["estado"], "previa");
    assert_eq!(confirmado_quente["estado"], "liberado");
    assert_eq!(
        confirmado_quente["id_acesso_externo"],
        confirmado_frio["id_acesso_externo"]
    );
    assert_eq!(previa_quente["id_contato"], "007");
    assert_eq!(previa_quente["email"], "nova@example.test");
    assert_eq!(previa_quente["requisicoes"], 3);
    assert_eq!(confirmado_quente["requisicoes"], 5);
    assert_eq!(previa_fria["requisicoes"], 6);
    assert_eq!(confirmado_frio["requisicoes"], 8);

    let trilha_quente = &eventos_quentes[4..];
    assert_eq!(
        trilha_quente,
        [
            "GET acesso_externo_gerenciar",
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
            "GET acesso_externo_gerenciar",
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
            "POST acesso_externo_disponibilizar",
            "GET acesso_externo_gerenciar",
        ]
    );
    assert_eq!(
        eventos_frios,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
            "POST acesso_externo_disponibilizar",
            "GET acesso_externo_gerenciar",
        ]
    );
    assert_eq!(
        eventos_quentes
            .iter()
            .filter(|evento| evento.starts_with("POST acesso_externo_disponibilizar"))
            .count(),
        1
    );
    let indice_post = eventos_quentes
        .iter()
        .position(|evento| evento == "POST acesso_externo_disponibilizar")
        .unwrap();
    assert_eq!(
        eventos_quentes[indice_post + 1],
        "GET acesso_externo_gerenciar"
    );
}

#[test]
fn listar_liberar_e_revogar_o_mesmo_acesso_reusa_a_arvore() {
    let ensaiar = |opcao_indice| {
        com_bancada(Modo::Completa, preparar, |chamar| {
            let inicial = json(&chamar(&[LISTAR, &[opcao_indice]].concat()));
            let previa_liberacao = json(&chamar(&[LIBERAR, &[opcao_indice]].concat()));
            let liberado = json(&chamar(&[LIBERAR, &["--confirmar", opcao_indice]].concat()));
            let id = liberado["id_acesso_externo"].as_str().unwrap();
            let previa_revogacao = json(&chamar(&[REVOGAR, &[id, opcao_indice]].concat()));
            let revogado = json(&chamar(
                &[REVOGAR, &[id, "--confirmar", opcao_indice]].concat(),
            ));
            let final_ = json(&chamar(&[LISTAR, &[opcao_indice]].concat()));
            [
                inicial,
                previa_liberacao,
                liberado,
                previa_revogacao,
                revogado,
                final_,
            ]
        })
    };

    let (sem_indice, trilha_fria) = ensaiar("__sem_indice");
    let (com_indice, trilha_quente) = ensaiar("__indice");
    for (etapas, trilha, esperadas) in [
        (sem_indice, trilha_fria, [4, 6, 8, 5, 7, 4]),
        (com_indice, trilha_quente, [4, 3, 5, 2, 4, 1]),
    ] {
        let [
            inicial,
            previa_liberacao,
            liberado,
            previa_revogacao,
            revogado,
            final_,
        ] = &etapas;
        let contagens = etapas
            .each_ref()
            .map(|etapa| usize::try_from(etapa["requisicoes"].as_u64().unwrap()).unwrap());
        assert_eq!(contagens, esperadas, "{trilha:?}");
        assert_eq!(trilha.len(), contagens.iter().sum::<usize>());
        assert_eq!(inicial["total"], 1);
        assert_eq!(previa_liberacao["estado"], "previa");
        assert_eq!(liberado["estado"], "liberado");
        assert_eq!(previa_revogacao["estado"], "previa");
        assert_eq!(revogado["estado"], "cancelado");
        let itens = final_["itens"].as_array().unwrap();
        assert_eq!(itens.len(), 2);
        assert!(itens.contains(&inicial["itens"][0]));
        let cancelado = itens
            .iter()
            .find(|item| item["id"] == liberado["id_acesso_externo"])
            .unwrap();
        assert_eq!(cancelado["email"], "nova@example.test");
        assert_eq!(cancelado["cancelada_em"], revogado["cancelada_em"]);
        assert!(!cancelado["cancelada_em"].as_str().unwrap().is_empty());
        let mut confirmacoes = trilha.windows(2).filter(|par| {
            matches!(
                par[0].as_str(),
                "POST acesso_externo_disponibilizar" | "POST acesso_externo_cancelar"
            )
        });
        assert_eq!(
            confirmacoes.next().unwrap(),
            [
                "POST acesso_externo_disponibilizar",
                "GET acesso_externo_gerenciar"
            ]
        );
        assert_eq!(
            confirmacoes.next().unwrap(),
            [
                "POST acesso_externo_cancelar",
                "GET acesso_externo_gerenciar"
            ]
        );
        assert!(confirmacoes.next().is_none());
    }
}

#[test]
fn listagem_anterior_aquece_o_indice_para_nova_jornada_na_mesma_sessao() {
    let ((aquecimento, etapas), trilha) = com_bancada(Modo::Completa, preparar, |chamar| {
        let aquecimento = json(&chamar(&[LISTAR, &["__indice"]].concat()));
        let inicial = json(&chamar(&[LISTAR, &["__indice"]].concat()));
        let previa_liberacao = json(&chamar(&[LIBERAR, &["__indice"]].concat()));
        let liberado = json(&chamar(&[LIBERAR, &["--confirmar", "__indice"]].concat()));
        let id = liberado["id_acesso_externo"].as_str().unwrap();
        let previa_revogacao = json(&chamar(&[REVOGAR, &[id, "__indice"]].concat()));
        let revogado = json(&chamar(
            &[REVOGAR, &[id, "--confirmar", "__indice"]].concat(),
        ));
        let final_ = json(&chamar(&[LISTAR, &["__indice"]].concat()));
        (
            aquecimento,
            [
                inicial,
                previa_liberacao,
                liberado,
                previa_revogacao,
                revogado,
                final_,
            ],
        )
    });

    let [
        inicial,
        previa_liberacao,
        liberado,
        previa_revogacao,
        revogado,
        final_,
    ] = &etapas;
    let contagens = etapas
        .each_ref()
        .map(|etapa| usize::try_from(etapa["requisicoes"].as_u64().unwrap()).unwrap());
    assert_eq!(aquecimento["requisicoes"], 4);
    assert_eq!(aquecimento["total"], 1);
    assert_eq!(aquecimento["itens"], inicial["itens"]);
    assert_eq!(contagens, [1, 3, 5, 2, 4, 1]);
    assert_eq!(trilha.len(), 4 + contagens.iter().sum::<usize>());
    assert_eq!(inicial["total"], 1);
    assert_eq!(previa_liberacao["estado"], "previa");
    assert_eq!(liberado["estado"], "liberado");
    assert_eq!(previa_revogacao["estado"], "previa");
    assert_eq!(revogado["estado"], "cancelado");

    let itens = final_["itens"].as_array().unwrap();
    assert_eq!(itens.len(), 2);
    assert!(itens.contains(&aquecimento["itens"][0]));
    let cancelado = itens
        .iter()
        .find(|item| item["id"] == liberado["id_acesso_externo"])
        .unwrap();
    assert_eq!(cancelado["email"], "nova@example.test");
    assert_eq!(cancelado["cancelada_em"], revogado["cancelada_em"]);
    assert!(!cancelado["cancelada_em"].as_str().unwrap().is_empty());

    let mut confirmacoes = trilha.windows(2).filter(|par| {
        matches!(
            par[0].as_str(),
            "POST acesso_externo_disponibilizar" | "POST acesso_externo_cancelar"
        )
    });
    assert_eq!(
        confirmacoes.next().unwrap(),
        [
            "POST acesso_externo_disponibilizar",
            "GET acesso_externo_gerenciar"
        ]
    );
    assert_eq!(
        confirmacoes.next().unwrap(),
        [
            "POST acesso_externo_cancelar",
            "GET acesso_externo_gerenciar"
        ]
    );
    assert!(confirmacoes.next().is_none());
}
