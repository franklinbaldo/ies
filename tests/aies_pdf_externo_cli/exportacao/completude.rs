use super::{FalhaPrevia, Leitura, conferir_membros_zip, executar_com_falha_previa, falha, json};

// Mesmo pedido e estado, com e sem mutação do download: o ZIP errado
// tem cardinalidade correta, formato legível e o mesmo tamanho do bom.
// A árvore tem três anexos; o terceiro não foi selecionado.
#[test]
fn exportacao_seletiva_recusa_membro_alheio_sem_publicar() {
    for mutante in [false, true] {
        let (saidas, eventos, documentos, arquivos) = executar_com_falha_previa(
            None,
            mutante.then_some(FalhaPrevia::ZipMembroAlheio),
            false,
            Leitura::ZipSelecao(&["050000001", "050000002"]),
            &[
                b"%PDF-1.4\n2 0 obj\n%%EOF\n",
                b"%PDF-1.4\n3 0 obj\n%%EOF\n",
            ],
        );
        assert_eq!(documentos, 3);
        assert_eq!(saidas.len(), 5);
        for saida in &saidas[..4] {
            assert!(saida.status.success(), "HTTP={eventos:?}");
        }
        let arvore = json(&saidas[3]);
        let docs = arvore["documentos"].as_array().unwrap();
        assert_eq!(docs.len(), 3);
        for numero in ["050000001", "050000002", "050000003"] {
            assert_eq!(
                docs.iter().filter(|doc| doc["numero_sei"] == numero).count(),
                1
            );
        }
        for prefixo in [
            "GET procedimento_gerar_zip ",
            "POST procedimento_gerar_zip ",
            "GET exibir_arquivo ",
        ] {
            let chamadas: Vec<_> = eventos
                .iter()
                .filter(|e| e.starts_with(prefixo))
                .map(String::as_str)
                .collect();
            let esperado = format!("{prefixo}200");
            assert_eq!(chamadas, [esperado.as_str()]);
        }
        assert_eq!(
            eventos.iter().any(|e| e == "zip membro alheio projetado"),
            mutante
        );
        if mutante {
            assert_eq!(
                (saidas[4].status.code(), arquivos[0].is_some()),
                (Some(1), false),
                "recibo: status e arquivo final legível"
            );
            falha(&saidas[4], "SelecaoZipDivergente");
            assert_eq!(arquivos, vec![None]);
        } else {
            assert!(saidas[4].status.success(), "HTTP={eventos:?}");
            conferir_membros_zip(
                arquivos.into_iter().next().flatten().unwrap(),
                &[
                    ("050000001.pdf", b"%PDF-1.4\n1 0 obj\n%%EOF\n"),
                    ("050000002.pdf", b"%PDF-1.4\n2 0 obj\n%%EOF\n"),
                ],
            );
        }
    }
}
