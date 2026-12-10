//! Inclusão em dois processos pela CLI real e estado SQLite de loopback.
use super::*;

#[test]
fn cli_inclui_documento_interno_em_dois_processos_e_rele_o_lote() {
    for (confirmar, indice_frio, unidade_explicita, arvore_expirada) in [
        (false, false, false, false),
        (true, false, false, false),
        (true, true, false, false),
        (true, false, true, false),
        (true, false, false, true),
    ] {
        let mut args = vec![
            "--json",
            "documento",
            "incluir",
            "--processo",
            NUP_A,
            "--processo",
            NUP_B,
            "--tipo",
            "Despacho",
            "--modelo",
            DOC_A,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        if unidade_explicita {
            args.extend(["--unidade", "TESTE"]);
        }
        if indice_frio {
            args.push("__indice_frio");
        }
        if arvore_expirada {
            args.push("__arvore_origem_expirada");
        }
        let (saida, trilha) = apoio::executar_incluir_multiplo(confirmar, &args);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let resultado = json(&saida);
        let total = match (confirmar, unidade_explicita || arvore_expirada) {
            (true, true) => 11,
            (true, false) => 9,
            (false, _) => 2,
        };
        assert_eq!(resultado["requisicoes"], total);
        assert_eq!(trilha.len(), total, "{trilha:?}");
        assert_eq!(
            trilha
                .iter()
                .filter(|linha| *linha == "GET procedimento_controlar")
                .count(),
            1,
            "{trilha:?}"
        );

        let etapas: Vec<_> = trilha
            .iter()
            .filter(|p| p.starts_with("POST documento_gerar_multiplo"))
            .map(String::as_str)
            .collect();
        if confirmar {
            assert_eq!(resultado["estado"], "confirmado");
            let documentos = resultado["documentos"].as_array().unwrap();
            assert_eq!(documentos.len(), 2);
            assert_eq!(documentos[0]["processo"], NUP_A);
            assert_eq!(documentos[1]["processo"], NUP_B);
            assert_ne!(documentos[0]["id_documento"], documentos[1]["id_documento"]);
            assert_eq!(
                etapas,
                [
                    "POST documento_gerar_multiplo seleção",
                    "POST documento_gerar_multiplo geração"
                ]
            );
            let geracao = trilha
                .iter()
                .position(|p| p == "POST documento_gerar_multiplo geração")
                .unwrap();
            let releitura: &[&str] = if arvore_expirada {
                &[
                    "GET procedimento_visualizar",
                    "GET procedimento_trabalhar",
                    "GET procedimento_visualizar",
                    "GET procedimento_visualizar",
                ]
            } else if unidade_explicita {
                &[
                    "GET procedimento_trabalhar",
                    "GET procedimento_visualizar",
                    "GET procedimento_trabalhar",
                    "GET procedimento_visualizar",
                ]
            } else {
                &["GET procedimento_visualizar", "GET procedimento_visualizar"]
            };
            assert_eq!(&trilha[geracao + 1..], releitura, "{trilha:?}");
        } else {
            assert_eq!(resultado["estado"], "previa");
            assert!(resultado["documentos"].as_array().unwrap().is_empty());
            assert_eq!(etapas, ["POST documento_gerar_multiplo seleção"]);
        }
    }
}

#[test]
fn cli_inclui_multiplo_recusa_processo_fora_da_caixa() {
    let (saida, trilha) = apoio::executar_incluir_multiplo(
        false,
        &[
            "--json",
            "documento",
            "incluir",
            "--processo",
            NUP_A,
            "--processo",
            "00001.000003/2026-03",
            "--tipo",
            "Despacho",
            "--modelo",
            DOC_A,
            "--confirmar",
        ],
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("Processo fora da caixa"));
    assert!(
        !trilha
            .iter()
            .any(|p| p.starts_with("POST documento_gerar_multiplo"))
    );
}
