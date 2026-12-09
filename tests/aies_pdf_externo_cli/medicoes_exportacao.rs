use super::{Leitura, executar, json};

#[test]
fn exportacao_integral_sem_indice_mede_zip_e_pdf_completos() {
    for (leitura, acao, formato) in [
        (Leitura::Zip, "procedimento_gerar_zip", "zip"),
        (Leitura::PdfProcesso, "procedimento_gerar_pdf", "pdf"),
    ] {
        let (saidas, eventos, documentos, arquivos) = executar(None, false, leitura, &[]);
        assert_eq!(documentos, 1, "{formato}: {eventos:?}");
        for saida in &saidas {
            assert!(
                saida.status.success(),
                "{formato}: stderr={} HTTP={eventos:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
        assert_eq!(json(saidas.last().unwrap())["requisicoes"], 7, "{formato}");
        assert_eq!(json(saidas.last().unwrap())["formato"], formato);
        let get = format!("GET {acao} 200");
        let post = format!("POST {acao} 200");
        let acao_esperada = [
            "GET procedimento_controlar 200",
            "POST protocolo_pesquisa_rapida 302",
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
            get.as_str(),
            post.as_str(),
            "GET exibir_arquivo 200",
        ];
        assert_eq!(
            &eventos[eventos.len() - acao_esperada.len()..],
            acao_esperada,
            "{formato}: {eventos:?}"
        );
        let bytes = arquivos
            .into_iter()
            .next()
            .flatten()
            .expect("arquivo exportado");
        if formato == "pdf" {
            assert_eq!(bytes, b"%PDF-1.4\n1 0 obj\n%%EOF\n");
        } else {
            let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
            assert_eq!(zip.len(), 1);
            let mut membro = zip.by_index(0).unwrap();
            let mut conteudo = Vec::new();
            std::io::Read::read_to_end(&mut membro, &mut conteudo).unwrap();
            assert_eq!(conteudo, b"%PDF-1.4\n1 0 obj\n%%EOF\n");
        }
    }
}

#[test]
fn exportacao_zip_com_unidade_e_trabalho_aquecido_mantem_releitura_atual() {
    let (saidas, eventos, documentos, arquivos) =
        executar(None, false, Leitura::ZipComIndiceUnidade, &[]);
    assert_eq!(documentos, 1);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "stderr={} HTTP={eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    assert_eq!(json(saidas.last().unwrap())["requisicoes"], 5);
    assert_eq!(
        &eventos[eventos.len() - 5..],
        [
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
            "GET procedimento_gerar_zip 200",
            "POST procedimento_gerar_zip 200",
            "GET exibir_arquivo 200",
        ]
    );
    let bytes = arquivos
        .into_iter()
        .next()
        .flatten()
        .expect("ZIP exportado");
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.len(), 1);
    let mut membro = zip.by_index(0).unwrap();
    let mut conteudo = Vec::new();
    std::io::Read::read_to_end(&mut membro, &mut conteudo).unwrap();
    assert_eq!(conteudo, b"%PDF-1.4\n1 0 obj\n%%EOF\n");
}
