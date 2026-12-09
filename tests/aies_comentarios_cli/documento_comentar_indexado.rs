use super::{CENARIO, Modo, NUP, com_bancada, estado};
use iesei::comentarios::{self, Observacao, Visao};
use iesei::documentos_simulados::{self, Processo, Tipo};
use rusqlite::Connection;
use serde_json::Value;

const DOCUMENTO: &str = "1000001";
const TEXTO: &str = "Comentário medido na bancada";
const ABRIR: &[&str] = &["--json", "documento", "--processo", NUP];

fn preparar() -> (Connection, iesei::instalacao::Instalacao) {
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
    documentos_simulados::criar(&banco, &origem, CENARIO, "10", "7", "alvo").unwrap();
    comentarios::guardar(
        &mut banco,
        &origem,
        CENARIO,
        "10",
        &Observacao {
            visao: Visao::Todos,
            total_declarado: 0,
            itens: vec![],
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

fn fluxo_indexado() -> ((Value, Value), Vec<String>) {
    com_bancada(Modo::Completa, preparar, |chamar| {
        assert!(
            chamar(&[ABRIR, &["comentarios", DOCUMENTO]].concat())
                .status
                .success()
        );
        let comentario = [ABRIR, &["comentar", DOCUMENTO, "--texto", TEXTO]].concat();
        let previa = chamar(&comentario);
        let confirmado = chamar(&[comentario.as_slice(), &["--confirmar"]].concat());
        (json(&previa), json(&confirmado))
    })
}

fn fluxo_sem_indice() -> ((Value, Value), Vec<String>) {
    com_bancada(Modo::Desconhecida, preparar, |chamar| {
        let comentario = [ABRIR, &["comentar", DOCUMENTO, "--texto", TEXTO]].concat();
        let previa = chamar(&comentario);
        let confirmado = chamar(&[comentario.as_slice(), &["--confirmar"]].concat());
        (json(&previa), json(&confirmado))
    })
}

#[test]
fn arvore_indexada_reduz_comentario_documental_sem_pular_releitura() {
    let ((previa_indexada, confirmado_indexado), eventos_indexados) = fluxo_indexado();
    let ((previa_sem_indice, confirmado_sem_indice), eventos_sem_indice) = fluxo_sem_indice();
    for campo in [
        "numero",
        "id_documento",
        "id_procedimento",
        "texto",
        "confirmado",
    ] {
        assert_eq!(previa_indexada[campo], previa_sem_indice[campo]);
        assert_eq!(confirmado_indexado[campo], confirmado_sem_indice[campo]);
    }
    assert_eq!(previa_indexada["confirmado"], false);
    assert_eq!(confirmado_indexado["confirmado"], true);
    assert_eq!(
        confirmado_indexado["id_comentario"],
        confirmado_sem_indice["id_comentario"]
    );
    assert_eq!(previa_indexada["requisicoes"], 3);
    assert_eq!(confirmado_indexado["requisicoes"], 5);
    assert_eq!(previa_sem_indice["requisicoes"], 5);
    assert_eq!(confirmado_sem_indice["requisicoes"], 7);
    assert_eq!(
        eventos_indexados,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "POST comentario_cadastrar",
            "GET comentario_listar",
        ]
    );
    assert_eq!(
        eventos_sem_indice,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "POST comentario_cadastrar",
            "GET comentario_listar",
        ]
    );
    assert_eq!(
        eventos_indexados
            .iter()
            .filter(|evento| evento.starts_with("POST "))
            .count(),
        1
    );
    let pos_post = eventos_indexados
        .iter()
        .position(|evento| *evento == "POST comentario_cadastrar")
        .unwrap();
    assert_eq!(eventos_indexados[pos_post + 1], "GET comentario_listar");
}
