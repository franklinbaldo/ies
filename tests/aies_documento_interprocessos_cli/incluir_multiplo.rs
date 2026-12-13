//! Inclusão em dois processos pela CLI real e estado SQLite de loopback.
use super::*;

#[test]
fn cli_inclui_documento_interno_em_dois_processos_e_rele_o_lote() {
    for (confirmar, indice_frio, unidade_explicita, arvore_expirada) in [
        (false, false, false, false),
        (true, false, false, false),
        (true, true, false, false),
        (true, false, true, false),
        (true, true, true, false),
        (true, false, false, true),
        (true, false, true, true),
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
        let total = match (confirmar, arvore_expirada) {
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

#[test]
fn cli_publica_documentos_verificados_e_destino_sem_prova_apos_falha_parcial() {
    // B vem primeiro: a bancada deixa a geração gravar ambos, falha no GET
    // de B e exige que o GET posterior de A ainda comprove seu documento.
    let (saida, trilha) = apoio::executar_incluir_multiplo_com_falha_na_releitura(&[
        "--json",
        "documento",
        "incluir",
        "--processo",
        NUP_B,
        "--processo",
        NUP_A,
        "--tipo",
        "Despacho",
        "--modelo",
        DOC_A,
        "--confirmar",
    ]);

    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&saida.stderr);
    let linha = stderr.lines().next().expect("erro com resultado parcial");
    let json = linha
        .strip_prefix("Error: InclusaoMultiplaIncerta: ")
        .expect("prefixo de incerteza");
    let parcial: serde_json::Value = serde_json::from_str(json).expect("JSON parcial");
    assert_eq!(parcial["documentos_observados"][0]["processo"], NUP_A);
    assert_eq!(
        parcial["documentos_observados"].as_array().unwrap().len(),
        1
    );
    assert!(parcial["documentos_observados"][0]["documento"].is_string());
    assert_eq!(parcial["processos_sem_prova"], serde_json::json!([NUP_B]));

    let geracao = trilha
        .iter()
        .position(|passo| passo == "POST documento_gerar_multiplo geração")
        .expect("POST de geração aceito");
    assert_eq!(
        trilha
            .iter()
            .filter(|passo| *passo == "POST documento_gerar_multiplo geração")
            .count(),
        1,
        "uma única geração"
    );
    let leituras_posteriores = &trilha[geracao + 1..];
    assert_eq!(leituras_posteriores.len(), 2);
    assert!(
        leituras_posteriores
            .iter()
            .all(|passo| passo == "GET procedimento_visualizar")
    );
}

#[test]
fn cli_inclui_documento_com_texto_padrao_e_nivel_restrito() {
    let (saida, trilha) = apoio::executar_incluir_multiplo(
        true,
        &[
            "--json",
            "documento",
            "incluir",
            "--processo",
            NUP_A,
            "--processo",
            NUP_B,
            "--tipo",
            "Despacho",
            "--texto-padrao",
            "Modelo Padrao",
            "--nivel",
            "restrito",
            "--hipotese-legal",
            "31#Base B",
            "--confirmar",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["estado"], "confirmado");
    assert_eq!(valor["texto_padrao"], "Modelo Padrao");
    assert_eq!(valor["nivel"], "restrito");
    assert_eq!(valor["hipotese_legal"], "31");
    assert_eq!(valor["documentos"].as_array().unwrap().len(), 2);
    assert_eq!(
        trilha.iter().filter(|p| *p == "POST sem_acao").count(),
        2,
        "esperadas 2 chamadas AJAX (texto padrão e hipótese): {trilha:?}"
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|p| *p == "POST documento_gerar_multiplo geração")
            .count(),
        1
    );
}

#[test]
fn cli_inclui_documento_em_bloco_e_recusa_bloco_ausente() {
    let (recusado, trilha_recusa) = apoio::executar_incluir_multiplo(
        false,
        &[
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
            "--bloco",
            "9999",
        ],
    );
    assert_ne!(recusado.status.code(), Some(0));
    assert!(
        !trilha_recusa
            .iter()
            .any(|p| p == "POST documento_gerar_multiplo geração"),
        "não deve enviar geração para bloco ausente: {trilha_recusa:?}"
    );

    let (saida, trilha) = apoio::executar_incluir_multiplo(
        true,
        &[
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
            "--bloco",
            "2195",
            "--confirmar",
        ],
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["estado"], "confirmado");
    assert_eq!(valor["bloco"], "2195");
    assert_eq!(valor["documentos"].as_array().unwrap().len(), 2);
}
