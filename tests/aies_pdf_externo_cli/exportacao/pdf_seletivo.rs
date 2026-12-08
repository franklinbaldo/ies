use super::{FalhaPrevia, Leitura, executar_com_falha_previa, falha, json};

// PDF mínimo com xref e offsets reais. O arquivo do primeiro anexo é distinto.
// O simulador preserva um anexo; não demonstra composição do SEI.
fn pdf_fixture() -> Vec<u8> {
    use std::fmt::Write as _;
    let objetos = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 72 72] /Resources << >> >>",
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, objeto) in objetos.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj\n{objeto}\nendobj", i + 1).unwrap();
    }
    let xref = pdf.len();
    pdf.push_str("xref\n0 4\n0000000000 65535 f \n");
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF"
    )
    .unwrap();
    pdf.into_bytes()
}

#[test]
fn pdf_seletivo_envia_modo_a_e_id_do_segundo_anexo() {
    use sha2::Digest as _;
    let pdf = pdf_fixture();
    let (saidas, eventos, documentos, arquivos) = executar_com_falha_previa(
        None,
        None,
        false,
        Leitura::PdfSelecao(&["050000002"]),
        &[&pdf],
    );
    assert_eq!(documentos, 2);
    assert_eq!(saidas.len(), 4);
    for saida in &saidas {
        assert!(
            saida.status.success(),
            "stderr={} HTTP={eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let arvore = json(&saidas[2]);
    let docs = arvore["documentos"].as_array().unwrap();
    assert_eq!(docs.len(), 2);
    assert_eq!(docs[0]["numero_sei"], "050000001");
    assert_eq!(docs[1]["numero_sei"], "050000002");
    let id = docs[1]["id_documento"].as_str().unwrap();
    assert_ne!(docs[0]["id_documento"], docs[1]["id_documento"]);
    let wire = format!("pdf modo A ids {id}");
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.starts_with("pdf modo A ids "))
            .collect::<Vec<_>>(),
        [&wire]
    );
    for prefixo in [
        "GET procedimento_gerar_pdf ",
        "POST procedimento_gerar_pdf ",
        "GET exibir_arquivo ",
    ] {
        let esperado = format!("{prefixo}200");
        assert_eq!(
            eventos
                .iter()
                .filter(|e| e.starts_with(prefixo))
                .collect::<Vec<_>>(),
            [&esperado]
        );
    }
    let resultado = json(&saidas[3]);
    assert_eq!(resultado["formato"], "pdf");
    assert_eq!(resultado["escopo_solicitado"], "seletivo");
    assert_eq!(
        resultado["documentos_solicitados"],
        serde_json::json!(["050000002"])
    );
    assert_eq!(resultado["verificacao"], "transporte");
    assert_eq!(resultado["tamanho_bytes"], pdf.len());
    assert_eq!(resultado["sha256"], hex::encode(sha2::Sha256::digest(&pdf)));
    assert_eq!(arquivos, vec![Some(pdf)]);
}

#[test]
fn pdf_seletivo_recusa_desconhecido_e_formulario_sem_a_antes_do_post() {
    let pdf = pdf_fixture();
    for (pedidos, sem_a, erro, gets) in [
        (
            &["999999999"][..],
            false,
            "DocumentoSelecionadoForaDaArvore",
            0,
        ),
        (
            &["050000002"][..],
            true,
            "OpcaoDeExportacaoNaoPublicadaUmaVez",
            1,
        ),
    ] {
        let (saidas, eventos, documentos, arquivos) = executar_com_falha_previa(
            None,
            sem_a.then_some(FalhaPrevia::PdfSemOpcaoA),
            false,
            Leitura::PdfSelecao(pedidos),
            &[&pdf],
        );
        assert_eq!(documentos, 2);
        assert_eq!(saidas.len(), 4);
        for saida in &saidas[..3] {
            assert!(saida.status.success(), "HTTP={eventos:?}");
        }
        falha(&saidas[3], erro);
        assert_eq!(arquivos, vec![None]);
        assert_eq!(
            eventos
                .iter()
                .filter(|e| e.as_str() == "GET procedimento_gerar_pdf 200")
                .count(),
            gets
        );
        assert_eq!(
            eventos.iter().any(|e| e == "pdf opção A ausente projetada"),
            sem_a
        );
        assert!(
            !eventos
                .iter()
                .any(|e| e.starts_with("POST procedimento_gerar_pdf ")
                    || e.starts_with("GET exibir_arquivo "))
        );
    }
}
