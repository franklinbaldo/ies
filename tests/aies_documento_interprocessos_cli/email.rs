//! CLI real com HTTPS local, sem SMTP.
use super::*;

#[path = "email_documento_reuso.rs"]
mod documento_reuso;

#[test]
fn cli_envia_documento_uma_vez_e_rele_correspondencia_no_historico() {
    for confirmar in [false, true] {
        let mut args = vec![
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
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, trilha) = apoio::executar_email(confirmar, &args);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let saida = json(&saida);
        assert_eq!(saida["numero"], DOC_A);
        assert_eq!(saida["processo"], NUP_A);
        assert_eq!(saida["id_documento"], "42");
        assert_eq!(saida["id_procedimento"], "7");
        if confirmar {
            assert_eq!(saida["estado"], "confirmado");
            assert_eq!(saida["correspondencia"], "2");
            let seq: Vec<_> = trilha
                .iter()
                .map(String::as_str)
                .filter(|p| {
                    matches!(
                        *p,
                        "GET procedimento_consultar_historico" | "POST documento_enviar_email"
                    )
                })
                .collect();
            assert_eq!(
                seq,
                [
                    "GET procedimento_consultar_historico",
                    "POST documento_enviar_email",
                    "GET procedimento_consultar_historico",
                ]
            );
        } else {
            assert_eq!(saida["estado"], "previa");
            assert!(saida["correspondencia"].is_null());
            assert!(!trilha.iter().any(|p| p == "POST documento_enviar_email"));
        }
    }
}

#[test]
fn cli_envia_processo_sem_anexo_e_rele_correspondencia_no_historico() {
    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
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
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, trilha) = apoio::executar_email(confirmar, &args);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let saida = json(&saida);
        assert_eq!(saida["processo"], NUP_A);
        assert_eq!(saida["id_procedimento"], "7");
        assert!(saida.get("id_documento").is_none());
        let seq: Vec<_> = trilha
            .iter()
            .map(String::as_str)
            .filter(|p| {
                matches!(
                    *p,
                    "GET procedimento_consultar_historico" | "POST procedimento_enviar_email"
                )
            })
            .collect();
        if confirmar {
            assert_eq!(saida["estado"], "confirmado");
            assert_eq!(saida["correspondencia"], "2");
            assert_eq!(
                seq,
                [
                    "GET procedimento_consultar_historico",
                    "POST procedimento_enviar_email",
                    "GET procedimento_consultar_historico",
                ]
            );
        } else {
            assert_eq!(saida["estado"], "previa");
            assert!(saida["correspondencia"].is_null());
            assert!(seq.is_empty());
        }
    }
}

#[test]
fn cli_envia_processo_com_anexo_multiplos_destinatarios_e_cco() {
    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
            "processo",
            "enviar-email",
            NUP_A,
            "--de",
            "unidade@example.test",
            "--para",
            "um@example.test",
            "--para",
            "dois@example.test",
            "--cco",
            "--documento",
            DOC_A,
            "--assunto",
            "Com anexo e CCO",
            "--mensagem",
            "Segue anexo.",
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, trilha) = apoio::executar_email(confirmar, &args);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let saida = json(&saida);
        assert_eq!(
            saida["para"],
            serde_json::json!(["um@example.test", "dois@example.test"])
        );
        assert_eq!(saida["cco"], true);
        assert_eq!(saida["documentos"], serde_json::json!([DOC_A]));
        assert!(trilha.iter().any(|p| p == "GET documento_selecionar"));
        if confirmar {
            assert_eq!(saida["estado"], "confirmado");
            assert_eq!(saida["correspondencia"], "2");
            assert_eq!(
                trilha
                    .iter()
                    .filter(|p| p.as_str() == "POST procedimento_enviar_email")
                    .count(),
                1
            );
        } else {
            assert_eq!(saida["estado"], "previa");
            assert!(
                !trilha
                    .iter()
                    .any(|p| p.as_str() == "POST procedimento_enviar_email")
            );
        }
    }
}

#[test]
fn cli_recusa_anexo_inexistente_ou_destinatario_duplicado_sem_post() {
    let (doc_ausente, trilha_doc) = apoio::executar_email(
        false,
        &[
            "--json",
            "processo",
            "enviar-email",
            NUP_A,
            "--de",
            "unidade@example.test",
            "--para",
            "um@example.test",
            "--documento",
            "9999999",
            "--assunto",
            "Doc ausente",
            "--mensagem",
            "Teste.",
            "--confirmar",
        ],
    );
    assert!(!doc_ausente.status.success());
    assert!(
        String::from_utf8_lossy(&doc_ausente.stderr)
            .contains("DocumentoNaoOferecidoParaEnvioDeEmail")
    );
    assert!(
        !trilha_doc
            .iter()
            .any(|p| p == "POST procedimento_enviar_email")
    );

    let (dup, trilha_dup) = apoio::executar_email(
        false,
        &[
            "--json",
            "processo",
            "enviar-email",
            NUP_A,
            "--de",
            "unidade@example.test",
            "--para",
            "um@example.test",
            "--para",
            "UM@example.test",
            "--assunto",
            "Duplicado",
            "--mensagem",
            "Teste.",
            "--confirmar",
        ],
    );
    assert!(!dup.status.success());
    assert!(String::from_utf8_lossy(&dup.stderr).contains("Destinatário duplicado"));
    assert!(trilha_dup.is_empty());
}
