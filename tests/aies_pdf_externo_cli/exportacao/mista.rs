use super::{
    FalhaPrevia, Leitura, baixar_zip_http, conferir_zip_http, executar_com_falha_previa, json,
    pedir_exportacao_http, semear_interno,
};

// RED da cobertura anti-IES: estado SQLite real da bancada, sem modificar
// a resposta HTTP. O documento interno existe, mas não foi selecionado.
#[test]
fn exportacao_seletiva_do_externo_em_arvore_mista() {
    use std::io::{Cursor, Read};

    for mista in [false, true] {
        let (saidas, eventos, externos, arquivos) = executar_com_falha_previa(
            None,
            mista.then_some(FalhaPrevia::ArvoreComInterno),
            false,
            Leitura::ZipSelecao(&["050000001"]),
            &[],
        );
        assert_eq!(externos, 1);
        assert_eq!(saidas.len(), 3);
        for saida in &saidas[..2] {
            assert!(saida.status.success(), "HTTP={eventos:?}");
        }
        let arvore = json(&saidas[1]);
        let docs = arvore["documentos"].as_array().unwrap();
        assert_eq!(docs.len(), 1 + usize::from(mista));
        assert!(docs.iter().any(|doc| doc["numero_sei"] == "050000001"));
        assert!(
            saidas[2].status.success(),
            "mista={mista} stderr={} HTTP={eventos:?}",
            String::from_utf8_lossy(&saidas[2].stderr)
        );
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
        let bytes = arquivos.into_iter().next().flatten().unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(!zip.has_duplicate_names());
        assert_eq!(zip.len(), 1);
        let mut conteudo = Vec::new();
        zip.by_name("050000001.pdf")
            .unwrap()
            .read_to_end(&mut conteudo)
            .unwrap();
        assert_eq!(conteudo, b"%PDF-1.4\n1 0 obj\n%%EOF\n");
    }
}

fn conferir_recusas_integral_mista(pedir: &impl Fn(&str, &str, &str, &str) -> (String, Vec<u8>)) {
    for (metodo, acao, sufixo, corpo) in [
        (
            "POST",
            "procedimento_gerar_zip",
            "",
            "rdoTipo=T&hdnFlagGerar=1",
        ),
        (
            "POST",
            "procedimento_gerar_zip",
            "",
            "rdoTipo=T&hdnFlagGerar=1&hdnDocumentosApenas=",
        ),
        ("GET", "exibir_arquivo", "&formato=zip", ""),
        ("GET", "procedimento_gerar_pdf", "", ""),
        (
            "POST",
            "procedimento_gerar_pdf",
            "",
            "rdoTipo=T&hdnFlagGerar=1",
        ),
        ("GET", "exibir_arquivo", "&formato=pdf", ""),
    ] {
        let (cabecalho, corpo) = pedir(metodo, acao, sufixo, corpo);
        assert!(
            cabecalho.starts_with("HTTP/1.1 501 Not Implemented\r\n"),
            "{metodo} {acao}{sufixo}: {cabecalho}"
        );
        assert!(!cabecalho.contains("Content-Disposition:"));
        assert!(!corpo.starts_with(b"PK") && !corpo.starts_with(b"%PDF-"));
    }
}

#[test]
fn exportacao_mista_nao_oferece_nem_entrega_integral_incompleto() {
    use iesei::pdf_externo::{cadastrar, receber_conteudo};

    let (banco, origem) = super::super::preparar_banco();
    let pdf = b"%PDF-1.4\n1 0 obj\n%%EOF\n";
    let upload = receber_conteudo(
        &banco,
        &origem,
        super::super::CENARIO,
        "10",
        "anexo.pdf",
        pdf,
    )
    .unwrap();
    let externo = cadastrar(
        &banco,
        &origem,
        super::super::CENARIO,
        "10",
        "293",
        upload.id,
    )
    .unwrap();
    let id = externo.id_publico();
    semear_interno(&banco, &origem);
    let internos =
        iesei::documentos_simulados::documentos(&banco, &origem, super::super::CENARIO, "10")
            .unwrap();
    let [interno] = internos.as_slice() else {
        panic!("esperado exatamente um documento interno");
    };
    let id_interno = interno.id.to_string();
    assert_ne!(id, id_interno);
    let pedir = |metodo: &str, acao: &str, sufixo: &str, corpo: &str| {
        pedir_exportacao_http(
            &banco,
            &origem,
            metodo,
            &format!("acao={acao}&id_procedimento=10{sufixo}"),
            corpo,
        )
    };

    let (cabecalho, corpo) = pedir("GET", "procedimento_gerar_zip", "", "");
    assert!(cabecalho.starts_with("HTTP/1.1 200 OK\r\n"));
    let html = String::from_utf8(corpo).unwrap();
    assert_eq!(html.matches(r#"name="rdoTipo" value="A""#).count(), 1);
    assert!(!html.contains(r#"name="rdoTipo" value="T""#));

    conferir_recusas_integral_mista(&pedir);

    // Um membro suportado não autoriza descartar um membro interno.
    // O controle POST usa a identidade e o título do próprio cadastro.
    let externo_lupa = format!("{id}±{} - {} ", externo.numero_sei, externo.tipo);
    let interno_lupa = format!("{id_interno}±{} - {} ", interno.numero_sei, interno.tipo);
    let formulario = |selecao: &str| {
        form_urlencoded::Serializer::new(String::new())
            .append_pair("rdoTipo", "A")
            .append_pair("hdnFlagGerar", "1")
            .append_pair("hdnDocumentosApenas", selecao)
            .finish()
    };
    let (cabecalho, corpo) = pedir(
        "POST",
        "procedimento_gerar_zip",
        "",
        &formulario(&externo_lupa),
    );
    assert!(cabecalho.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(String::from_utf8(corpo).unwrap().contains("ifrDownload"));

    for (selecao, ids) in [
        (interno_lupa.clone(), id_interno.clone()),
        (
            format!("{externo_lupa}¥{interno_lupa}"),
            format!("{id},{id_interno}"),
        ),
        (
            format!("{interno_lupa}¥{externo_lupa}"),
            format!("{id_interno},{id}"),
        ),
    ] {
        for (cabecalho, corpo) in [
            pedir("POST", "procedimento_gerar_zip", "", &formulario(&selecao)),
            baixar_zip_http(&banco, &origem, &format!("&documentos={ids}")),
        ] {
            assert!(
                cabecalho.starts_with("HTTP/1.1 400 Bad Request\r\n"),
                "{cabecalho}"
            );
            assert!(!cabecalho.contains("Content-Disposition:"));
            assert_eq!(corpo, br#"{"erro":"requisicao_invalida"}"#);
        }
    }

    conferir_zip_http(
        baixar_zip_http(&banco, &origem, &format!("&documentos={id}")),
        &[("050000001.pdf", pdf)],
    );
}

#[test]
fn exportacao_integral_mista_recusa_antes_do_post_na_cli() {
    for (leitura, erro, get_zip) in [
        (Leitura::Zip, "OpcaoDeExportacaoNaoPublicadaUmaVez", 1),
        (Leitura::PdfProcesso, "ExportacaoNaoOferecida", 0),
    ] {
        let (saidas, eventos, externos, arquivos) = executar_com_falha_previa(
            None,
            Some(FalhaPrevia::ArvoreComInterno),
            false,
            leitura,
            &[],
        );
        assert_eq!(externos, 1);
        assert_eq!(saidas.len(), 3);
        for saida in &saidas[..2] {
            assert!(saida.status.success(), "HTTP={eventos:?}");
        }
        let arvore = json(&saidas[1]);
        assert_eq!(arvore["documentos"].as_array().unwrap().len(), 2);
        super::falha(&saidas[2], erro);
        assert_eq!(arquivos, vec![None]);
        let consultas: Vec<_> = eventos
            .iter()
            .filter(|e| e.starts_with("GET procedimento_gerar_zip "))
            .map(String::as_str)
            .collect();
        assert_eq!(consultas, vec!["GET procedimento_gerar_zip 200"; get_zip]);
        assert!(!eventos.iter().any(|e| {
            e.starts_with("GET procedimento_gerar_pdf ")
                || e.starts_with("POST procedimento_gerar_pdf ")
                || e.starts_with("POST procedimento_gerar_zip ")
                || e.starts_with("GET exibir_arquivo ")
        }));
    }
}
