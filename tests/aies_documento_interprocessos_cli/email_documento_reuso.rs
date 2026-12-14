use super::super::apoio::{self, DOC_A, NUP_A, json};
use serde_json::Value;

const ARGUMENTOS: &[&str] = &[
    "--json",
    "documento",
    "--processo",
    NUP_A,
    "enviar-email",
    DOC_A,
    "--de",
    "unidade@example.test",
    "--para",
    "destino@example.test",
    "--assunto",
    "Ensaio com acentuação",
    "--mensagem",
    "Sem envio externo.",
];

fn medir(confirmar: bool, quente: bool) -> (Value, Vec<String>) {
    let args = if confirmar {
        [ARGUMENTOS, &["--confirmar"]].concat()
    } else {
        ARGUMENTOS.to_vec()
    };
    let (saida, trilha) = if quente {
        apoio::executar_email_indice_quente(confirmar, &args)
    } else {
        apoio::executar_email_indice_frio(confirmar, &args)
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
fn documento_email_confirma_apos_previa_sem_reabrir_janela() {
    for unidade in [None, Some("TESTE")] {
        let mut args = ARGUMENTOS.to_vec();
        if let Some(unidade) = unidade {
            args.extend(["--unidade", unidade]);
        }
        let confirmar = [args.as_slice(), &["--confirmar"]].concat();
        let (previa, confirmado, primeira, segunda) =
            apoio::executar_email_apos_previa(&args, &confirmar);
        assert!(previa.status.success(), "{previa:?}; {primeira:?}");
        assert!(confirmado.status.success(), "{confirmado:?}; {segunda:?}");
        let previa = json(&previa);
        let confirmado = json(&confirmado);
        assert_eq!(previa["estado"], "previa");
        assert_eq!(previa["requisicoes"], 6, "{primeira:?}");
        assert_eq!(primeira.len(), 6);
        assert_eq!(confirmado["estado"], "confirmado");
        assert_eq!(confirmado["correspondencia"], "2");
        let trilha = [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_enviar_email",
            "GET procedimento_consultar_historico",
            "POST documento_enviar_email",
            "GET procedimento_consultar_historico",
        ];
        let esperada = &trilha[usize::from(unidade.is_none())..];
        assert_eq!(confirmado["requisicoes"], esperada.len(), "{segunda:?}");
        let observada: Vec<_> = segunda.iter().map(String::as_str).collect();
        assert_eq!(observada, esperada);
        eprintln!(
            "unidade={unidade:?}; prévia=6; confirmação={}; HTTP {segunda:?}",
            confirmado["requisicoes"]
        );
    }
}

#[test]
fn documento_email_reusa_arvore_assinada_e_rele_historico() {
    let (previa_fria, eventos_prev_frios) = medir(false, false);
    let (previa_quente, eventos_prev_quentes) = medir(false, true);
    let (confirmacao_fria, eventos_conf_frios) = medir(true, false);
    let (confirmacao_quente, eventos_conf_quentes) = medir(true, true);

    for (frio, quente) in [
        (&previa_fria, &previa_quente),
        (&confirmacao_fria, &confirmacao_quente),
    ] {
        for campo in [
            "numero",
            "processo",
            "id_documento",
            "id_procedimento",
            "estado",
            "correspondencia",
        ] {
            assert_eq!(frio[campo], quente[campo], "resultado {campo}");
        }
    }
    assert_eq!(previa_fria["estado"], "previa");
    assert!(previa_fria["correspondencia"].is_null());
    assert_eq!(confirmacao_fria["estado"], "confirmado");
    assert_eq!(confirmacao_fria["correspondencia"], "2");
    assert_eq!(previa_fria["requisicoes"], eventos_prev_frios.len());
    assert_eq!(previa_quente["requisicoes"], eventos_prev_quentes.len());
    assert_eq!(confirmacao_fria["requisicoes"], eventos_conf_frios.len());
    assert_eq!(
        confirmacao_quente["requisicoes"],
        eventos_conf_quentes.len()
    );
    assert_eq!(previa_fria["requisicoes"], 6);
    assert_eq!(previa_quente["requisicoes"], 3);
    assert_eq!(confirmacao_fria["requisicoes"], 9);
    assert_eq!(confirmacao_quente["requisicoes"], 6);
    for eventos in [&eventos_conf_frios, &eventos_conf_quentes] {
        let operacoes: Vec<_> = eventos
            .iter()
            .map(String::as_str)
            .filter(|evento| {
                matches!(
                    *evento,
                    "GET procedimento_consultar_historico" | "POST documento_enviar_email"
                )
            })
            .collect();
        assert_eq!(
            operacoes,
            [
                "GET procedimento_consultar_historico",
                "POST documento_enviar_email",
                "GET procedimento_consultar_historico",
            ]
        );
    }
    assert_eq!(
        eventos_prev_frios
            .iter()
            .filter(|evento| evento.as_str() == "POST protocolo_pesquisa_rapida")
            .count(),
        1
    );
    assert!(eventos_prev_frios.contains(&"GET procedimento_controlar".to_owned()));
    assert!(!eventos_prev_quentes.iter().any(|evento| {
        evento == "GET procedimento_controlar" || evento == "POST protocolo_pesquisa_rapida"
    }));
    assert!(eventos_prev_quentes.contains(&"GET procedimento_visualizar".to_owned()));
    assert!(eventos_prev_quentes.contains(&"GET documento_enviar_email".to_owned()));
}

#[test]
fn documento_email_resolve_processo_pela_arvore_sem_flag_processo() {
    let args = [
        "--json",
        "documento",
        "enviar-email",
        DOC_A,
        "--de",
        "unidade@example.test",
        "--para",
        "destino@example.test",
        "--assunto",
        "Ensaio sem processo explicito",
        "--mensagem",
        "Sem envio externo.",
        "--confirmar",
    ];
    let (saida, trilha) = apoio::executar_email_indice_frio(true, &args);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["processo"], NUP_A);
    assert_eq!(valor["numero"], DOC_A);
    assert_eq!(valor["estado"], "confirmado");
    assert_eq!(valor["correspondencia"], "2");
    assert!(
        trilha
            .iter()
            .any(|evento| evento == "POST documento_enviar_email")
    );
}
