use super::apoio::{self, NUP_A, json};
use serde_json::Value;

const ARGUMENTOS: &[&str] = &[
    "--json",
    "--unidade",
    "TESTE",
    "processo",
    "enviar-email",
    NUP_A,
    "--de",
    "unidade@example.test",
    "--para",
    "destino@example.test",
    "--assunto",
    "Correspondência",
    "--mensagem",
    "Ensaio sem SMTP.",
];

fn medida(confirmar: bool, classe: &str) -> (Value, Vec<String>) {
    let args = if confirmar {
        [ARGUMENTOS, &["--confirmar"]].concat()
    } else {
        ARGUMENTOS.to_vec()
    };
    let (saida, trilha) = match classe {
        "frio" => apoio::executar_email_indice_frio(confirmar, &args),
        "quente" => apoio::executar_email_indice_quente(confirmar, &args),
        _ => unreachable!(),
    };
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    (json(&saida), trilha)
}

#[test]
fn processo_email_com_unidade_reusa_trabalho_e_arvore_sem_mudar_confirmacao() {
    let (previa_fria, eventos_prev_frios) = medida(false, "frio");
    let (previa_quente, eventos_prev_quentes) = medida(false, "quente");
    let (confirmacao_fria, eventos_conf_frios) = medida(true, "frio");
    let (confirmacao_quente, eventos_conf_quentes) = medida(true, "quente");

    for (frio, quente) in [
        (&previa_fria, &previa_quente),
        (&confirmacao_fria, &confirmacao_quente),
    ] {
        for campo in ["processo", "id_procedimento", "estado", "correspondencia"] {
            assert_eq!(frio[campo], quente[campo], "resultado {campo}");
        }
    }
    assert_eq!(previa_fria["estado"], "previa");
    assert!(previa_fria["correspondencia"].is_null());
    assert_eq!(confirmacao_fria["estado"], "confirmado");
    assert_eq!(confirmacao_fria["correspondencia"], "2");
    assert_eq!(previa_fria["requisicoes"], 6, "{eventos_prev_frios:?}");
    assert_eq!(previa_quente["requisicoes"], 4);
    assert_eq!(confirmacao_fria["requisicoes"], 9, "{eventos_conf_frios:?}");
    assert_eq!(confirmacao_quente["requisicoes"], 7);
    assert_eq!(
        eventos_prev_frios,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_enviar_email",
            "GET procedimento_enviar_email",
        ]
    );
    assert_eq!(
        eventos_prev_quentes,
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_enviar_email",
            "GET procedimento_enviar_email",
        ]
    );
    assert_eq!(
        eventos_conf_frios,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_enviar_email",
            "GET procedimento_enviar_email",
            "GET procedimento_consultar_historico",
            "POST procedimento_enviar_email",
            "GET procedimento_consultar_historico",
        ]
    );
    assert_eq!(
        eventos_conf_quentes,
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET procedimento_enviar_email",
            "GET procedimento_enviar_email",
            "GET procedimento_consultar_historico",
            "POST procedimento_enviar_email",
            "GET procedimento_consultar_historico",
        ]
    );
    for eventos in [&eventos_conf_frios, &eventos_conf_quentes] {
        let posts: Vec<_> = eventos
            .iter()
            .enumerate()
            .filter(|(_, evento)| evento.as_str() == "POST procedimento_enviar_email")
            .collect();
        assert_eq!(posts.len(), 1, "{eventos:?}");
        assert_eq!(
            &eventos[posts[0].0 + 1..],
            ["GET procedimento_consultar_historico"]
        );
    }
    assert!(
        !eventos_prev_quentes
            .iter()
            .any(|evento| evento.starts_with("POST "))
    );
    assert!(eventos_prev_frios.contains(&"GET procedimento_controlar".to_owned()));
    assert!(!eventos_prev_quentes.contains(&"GET procedimento_controlar".to_owned()));
    assert!(eventos_prev_quentes.contains(&"GET procedimento_trabalhar".to_owned()));
    assert!(eventos_prev_quentes.contains(&"GET procedimento_visualizar".to_owned()));
}
