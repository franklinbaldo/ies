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
