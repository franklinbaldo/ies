use super::super::{CENARIO, Modo, NUP, com_bancada, estado};
use super::item;
use iesei::processo_acessos_externos::guardar;
use serde_json::Value;

const LISTAR: &[&str] = &["--json", "processo", "acessos-externos", NUP];
const CANCELAR: &[&str] = &[
    "--json",
    "processo",
    "cancelar-acesso-externo",
    NUP,
    "--acesso",
    "007",
    "--motivo",
    "Revogação solicitada",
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
fn arvore_guardada_reduz_cancelamento_sem_mudar_post_ou_releitura() {
    let ((previa_com_indice, confirmado_com_indice), eventos_quentes) =
        com_bancada(Modo::Completa, preparar, |chamar| {
            assert!(chamar(LISTAR).status.success());
            let previa = chamar(CANCELAR);
            let confirmado = chamar(&[CANCELAR, &["--confirmar"]].concat());
            (previa, confirmado)
        });
    let ((previa_sem_indice, confirmado_sem_indice), eventos_frios) =
        com_bancada(Modo::Desconhecida, preparar, |chamar| {
            let previa = chamar(CANCELAR);
            let confirmado = chamar(&[CANCELAR, &["--confirmar"]].concat());
            (previa, confirmado)
        });

    let previa_com_indice = json(&previa_com_indice);
    let confirmado_com_indice = json(&confirmado_com_indice);
    let previa_sem_indice = json(&previa_sem_indice);
    let confirmado_sem_indice = json(&confirmado_sem_indice);
    for campo in ["processo", "id_acesso_externo", "motivo", "estado"] {
        assert_eq!(previa_com_indice[campo], previa_sem_indice[campo]);
        assert_eq!(confirmado_com_indice[campo], confirmado_sem_indice[campo]);
    }
    assert_eq!(previa_com_indice["estado"], "previa");
    assert_eq!(confirmado_com_indice["estado"], "cancelado");
    assert_eq!(
        confirmado_com_indice["cancelada_em"],
        confirmado_sem_indice["cancelada_em"]
    );
    assert_eq!(previa_com_indice["requisicoes"], 3);
    assert_eq!(confirmado_com_indice["requisicoes"], 5);
    assert_eq!(previa_sem_indice["requisicoes"], 5);
    assert_eq!(confirmado_sem_indice["requisicoes"], 7);
    assert_eq!(
        eventos_quentes,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_cancelar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_cancelar",
            "POST acesso_externo_cancelar",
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
            "GET acesso_externo_cancelar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_cancelar",
            "POST acesso_externo_cancelar",
            "GET acesso_externo_gerenciar",
        ]
    );
    assert_eq!(
        eventos_quentes
            .iter()
            .filter(|evento| evento.starts_with("POST "))
            .count(),
        1
    );
    let pos_post = eventos_quentes
        .iter()
        .position(|evento| *evento == "POST acesso_externo_cancelar")
        .unwrap();
    assert_eq!(
        eventos_quentes[pos_post + 1],
        "GET acesso_externo_gerenciar"
    );
}
