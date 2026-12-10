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

fn data_hora_publicada(valor: &Value) {
    let Some(texto) = valor["cancelada_em"].as_str() else {
        panic!("data de cancelamento ausente: {valor}");
    };
    let bytes = texto.as_bytes();
    assert!(
        bytes.len() == 16
            && bytes[0..2].iter().all(u8::is_ascii_digit)
            && bytes[2] == b'/'
            && bytes[3..5].iter().all(u8::is_ascii_digit)
            && bytes[5] == b'/'
            && bytes[6..10].iter().all(u8::is_ascii_digit)
            && bytes[10] == b' '
            && bytes[11..13].iter().all(u8::is_ascii_digit)
            && bytes[13] == b':'
            && bytes[14..16].iter().all(u8::is_ascii_digit),
        "data de cancelamento fora do formato publicado: {texto:?}"
    );
}

#[test]
fn lista_guardada_reduz_cancelamento_sem_mudar_post_ou_releitura() {
    for unidade in [&[][..], &["--unidade", "TESTE"][..]] {
        conferir_cancelamento(unidade);
    }
}

fn conferir_cancelamento(unidade: &[&str]) {
    let ensaiar = |opcao_indice| {
        com_bancada(Modo::Completa, preparar, |chamar| {
            let lista = json(&chamar(&[unidade, LISTAR, &[opcao_indice]].concat()));
            let previa = json(&chamar(&[unidade, CANCELAR, &[opcao_indice]].concat()));
            let confirmado = json(&chamar(
                &[unidade, CANCELAR, &["--confirmar", opcao_indice]].concat(),
            ));
            (lista, previa, confirmado)
        })
    };
    let ((lista_com_indice, previa_com_indice, confirmado_com_indice), eventos_quentes) =
        ensaiar("__indice");
    let ((lista_sem_indice, previa_sem_indice, confirmado_sem_indice), eventos_frios) =
        ensaiar("__sem_indice");

    assert_eq!(lista_com_indice, lista_sem_indice);
    assert_eq!(lista_com_indice["requisicoes"], 4);
    for campo in ["processo", "id_acesso_externo", "motivo", "estado"] {
        assert_eq!(previa_com_indice[campo], previa_sem_indice[campo]);
        assert_eq!(confirmado_com_indice[campo], confirmado_sem_indice[campo]);
    }
    assert_eq!(previa_com_indice["estado"], "previa");
    assert_eq!(confirmado_com_indice["estado"], "cancelado");
    data_hora_publicada(&confirmado_com_indice);
    data_hora_publicada(&confirmado_sem_indice);
    assert_eq!(previa_com_indice["requisicoes"], 2);
    assert_eq!(confirmado_com_indice["requisicoes"], 4);
    assert_eq!(previa_sem_indice["requisicoes"], 5);
    assert_eq!(confirmado_sem_indice["requisicoes"], 7);
    assert_eq!(
        eventos_quentes,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_gerenciar",
            "GET acesso_externo_cancelar",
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
