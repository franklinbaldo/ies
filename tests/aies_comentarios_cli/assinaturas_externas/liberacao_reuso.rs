use super::super::{Modo, NUP, com_bancada};
use super::{DOCUMENTO, USUARIO, estado_assinatura, json};
use serde_json::Value;

const LIBERAR: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "documento",
    "--processo",
    NUP,
    "liberar-assinatura-externa",
    DOCUMENTO,
    "--usuario",
    USUARIO,
    "--dias",
    "15",
];

#[test]
fn lista_aquecida_reduz_liberacao_sem_alterar_validacao_ou_confirmacao() {
    let ((aquecimento, previa_quente, confirmado_quente), eventos_quentes) =
        com_bancada(Modo::Desconhecida, estado_assinatura, |chamar| {
            let args = [LIBERAR, &["__indice"]].concat();
            let aquecimento = json(&chamar(&args));
            assert_eq!(aquecimento["estado"], "previa");
            let previa = chamar(&args);
            let confirmado = chamar(&[args.as_slice(), &["--confirmar"]].concat());
            (aquecimento, previa, confirmado)
        });
    let ((previa_fria, confirmado_frio), eventos_frios) =
        com_bancada(Modo::Desconhecida, estado_assinatura, |chamar| {
            let previa = chamar(&[LIBERAR, &["__sem_indice"]].concat());
            let confirmado = chamar(&[LIBERAR, &["__sem_indice", "--confirmar"]].concat());
            (previa, confirmado)
        });
    let inicio = usize::try_from(aquecimento["requisicoes"].as_u64().unwrap()).unwrap();
    let eventos_quentes = &eventos_quentes[inicio..];

    let previa_quente = json(&previa_quente);
    let confirmado_quente = json(&confirmado_quente);
    let previa_fria = json(&previa_fria);
    let confirmado_frio = json(&confirmado_frio);
    for campo in [
        "numero",
        "processo",
        "estado",
        "usuario",
        "dias",
        "id_liberacao",
    ] {
        assert_eq!(previa_quente[campo], previa_fria[campo]);
        assert_eq!(confirmado_quente[campo], confirmado_frio[campo]);
    }
    assert_eq!(previa_quente["numero"], DOCUMENTO);
    assert_eq!(previa_quente["processo"], NUP);
    assert_eq!(previa_quente["usuario"], USUARIO);
    assert_eq!(previa_quente["estado"], "previa");
    assert_eq!(previa_quente["id_liberacao"], Value::Null);
    assert_eq!(confirmado_quente["estado"], "liberado");
    assert_eq!(confirmado_quente["id_liberacao"], "1");
    assert_eq!(
        confirmado_quente["id_liberacao"],
        confirmado_frio["id_liberacao"]
    );
    assert_eq!(previa_fria["requisicoes"], 5);
    assert_eq!(previa_quente["requisicoes"], 2);
    assert_eq!(confirmado_frio["requisicoes"], 7);
    assert_eq!(confirmado_quente["requisicoes"], 4);
    assert_eq!(
        previa_fria["requisicoes"].as_u64().unwrap()
            - previa_quente["requisicoes"].as_u64().unwrap(),
        3
    );
    assert_eq!(
        confirmado_frio["requisicoes"].as_u64().unwrap()
            - confirmado_quente["requisicoes"].as_u64().unwrap(),
        3
    );

    let posts_quentes: Vec<_> = eventos_quentes
        .iter()
        .enumerate()
        .filter(|(_, evento)| evento.as_str() == "POST assinatura_externa_liberar")
        .collect();
    let [(posicao, _)] = posts_quentes.as_slice() else {
        panic!("esperado um POST de liberação: {eventos_quentes:?}")
    };
    assert_eq!(
        eventos_quentes[*posicao + 1],
        "GET assinatura_externa_gerenciar"
    );
    assert_eq!(
        eventos_quentes
            .iter()
            .filter(|evento| evento.as_str() == "POST assinatura_externa_liberar")
            .count(),
        1
    );
    assert_eq!(
        eventos_frios
            .iter()
            .filter(|evento| evento.as_str() == "POST assinatura_externa_liberar")
            .count(),
        1
    );
    assert!(eventos_frios.contains(&"GET procedimento_controlar".to_owned()));
    assert_eq!(
        eventos_quentes,
        [
            "GET assinatura_externa_gerenciar",
            "POST usuario_externo_auto_completar",
            "GET assinatura_externa_gerenciar",
            "POST usuario_externo_auto_completar",
            "POST assinatura_externa_liberar",
            "GET assinatura_externa_gerenciar",
        ]
    );
    for eventos in [eventos_quentes, eventos_frios.as_slice()] {
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| evento.as_str() == "POST usuario_externo_auto_completar")
                .count(),
            2
        );
    }
}
