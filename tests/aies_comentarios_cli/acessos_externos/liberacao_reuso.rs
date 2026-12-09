use super::super::super::{CENARIO, Modo, NUP, com_bancada, estado};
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
fn trabalho_guardado_reduz_abertura_sem_unidade_sem_reusar_consultas_de_contato() {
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
    assert_eq!(previa_quente["requisicoes"], 5);
    assert_eq!(confirmado_quente["requisicoes"], 7);
    assert_eq!(previa_fria["requisicoes"], 6);
    assert_eq!(confirmado_frio["requisicoes"], 8);

    let trilha_quente = &eventos_quentes[4..];
    assert_eq!(
        trilha_quente,
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "POST contato_auto_completar_acesso_externo",
            "POST acesso_externo_dados_destinatario",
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
