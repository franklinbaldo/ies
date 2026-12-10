use super::apoio::{DOC_A, DOC_B, NUP_A, executar_mesmo_processo, json};

#[test]
fn lote_sem_nup_reaproveita_arvore_do_mesmo_processo() {
    for (indice, total, arvores) in [("__indice_frio", 6, 1), ("__indice_desligado", 10, 2)] {
        let (saida, trilha) =
            executar_mesmo_processo(&["--json", "documento", DOC_A, DOC_B, "--sem-cache", indice]);
        assert!(
            saida.status.success(),
            "{}; {trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor = json(&saida);
        let documentos = valor["documentos"].as_array().unwrap();
        assert_eq!(documentos.len(), 2);
        for (doc, numero, id, texto) in [
            (&documentos[0], DOC_A, "42", "primeiro processo"),
            (
                &documentos[1],
                DOC_B,
                "43",
                "segundo documento na mesma arvore",
            ),
        ] {
            assert_eq!(doc["numero"], numero);
            assert_eq!(doc["id_documento"], id);
            assert_eq!(doc["processo"]["nup"], NUP_A);
            assert!(doc["texto"].as_str().unwrap().contains(texto));
        }
        assert_eq!(valor["requisicoes"], total, "{trilha:?}");
        assert_eq!(trilha.len(), total);
        assert_eq!(
            trilha
                .iter()
                .filter(|acao| *acao == "GET procedimento_visualizar")
                .count(),
            arvores,
            "{trilha:?}"
        );
    }
}
