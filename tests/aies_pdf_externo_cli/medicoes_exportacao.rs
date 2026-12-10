use super::{Leitura, executar, json};
use std::process::Output;

type ResultadoExportacao = (Vec<Output>, Vec<String>, usize, Vec<Option<Vec<u8>>>);

#[derive(Debug)]
struct EtapasExportacao {
    modo: &'static str,
    formato: &'static str,
    inclusao: usize,
    trilha_inclusao: Vec<String>,
    abertura: usize,
    trilha_abertura: Vec<String>,
    exportacao: usize,
    trilha_exportacao: Vec<String>,
    jornada: usize,
    jornada_com_inclusao: usize,
    sucesso: bool,
    formato_recebido: String,
}

fn etapas_exportacao(
    modo: &'static str,
    formato: &'static str,
    (saidas, eventos, _, _): &ResultadoExportacao,
) -> EtapasExportacao {
    let totais: Vec<_> = saidas
        .iter()
        .map(|saida| {
            json(saida)["requisicoes"]
                .as_u64()
                .expect("total por comando") as usize
        })
        .collect();
    assert_eq!(saidas.len(), 3, "saída dos comandos: {totais:?}");
    let inicio_abertura = totais[0];
    let inicio_exportacao = inicio_abertura + totais[1];
    let abertura = totais[1];
    let exportacao = totais[2];
    let jornada_com_inclusao = inicio_exportacao + exportacao;
    assert_eq!(
        jornada_com_inclusao,
        eventos.len(),
        "{totais:?}; HTTP {eventos:?}"
    );
    EtapasExportacao {
        modo,
        formato,
        inclusao: inicio_abertura,
        trilha_inclusao: eventos[..inicio_abertura].to_vec(),
        abertura,
        trilha_abertura: eventos[inicio_abertura..inicio_exportacao].to_vec(),
        exportacao,
        trilha_exportacao: eventos[inicio_exportacao..inicio_exportacao + exportacao].to_vec(),
        jornada: abertura + exportacao,
        jornada_com_inclusao,
        sucesso: saidas.iter().all(|saida| saida.status.success()),
        formato_recebido: json(saidas.last().expect("comando de exportação"))["formato"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    }
}

#[test]
fn jornada_abertura_e_exportacao_pdf_zip_compara_indice_desligado_e_reutilizado() {
    // A inclusão prepara o índice nos casos com reúso e entra no total completo.
    let cenarios = [
        ("sem índice; sem unidade", "zip", Leitura::Zip),
        ("índice; sem unidade", "zip", Leitura::ZipComIndice),
        ("sem índice; --unidade TESTE", "zip", Leitura::ZipUnidade),
        (
            "índice; --unidade TESTE",
            "zip",
            Leitura::ZipComIndiceUnidade,
        ),
        ("sem índice; sem unidade", "pdf", Leitura::PdfProcesso),
        ("índice; sem unidade", "pdf", Leitura::PdfComIndice),
        ("sem índice; --unidade TESTE", "pdf", Leitura::PdfUnidade),
        (
            "índice; --unidade TESTE",
            "pdf",
            Leitura::PdfComIndiceUnidade,
        ),
    ];
    let resultados: Vec<_> = cenarios
        .into_iter()
        .map(|(_, _, leitura)| executar(None, false, leitura, &[]))
        .collect();
    let medicoes: Vec<_> = cenarios
        .into_iter()
        .zip(resultados.iter())
        .map(|((modo, formato, _), resultado)| etapas_exportacao(modo, formato, resultado))
        .collect();
    for etapa in &medicoes {
        println!(
            "{}; {}: inclusão={}, abertura={}, exportação={}, total completo={}",
            etapa.modo,
            etapa.formato,
            etapa.inclusao,
            etapa.abertura,
            etapa.exportacao,
            etapa.jornada_com_inclusao
        );
    }
    assert!(medicoes.iter().all(|etapa| etapa.sucesso), "{medicoes:#?}");
    assert_eq!(
        medicoes
            .iter()
            .map(|etapa| (
                etapa.modo,
                etapa.formato,
                etapa.inclusao,
                etapa.abertura,
                etapa.exportacao,
                etapa.jornada,
                etapa.jornada_com_inclusao,
            ))
            .collect::<Vec<_>>(),
        [
            ("sem índice; sem unidade", "zip", 10, 4, 7, 11, 21),
            ("índice; sem unidade", "zip", 10, 1, 3, 4, 14),
            ("sem índice; --unidade TESTE", "zip", 10, 4, 7, 11, 21),
            ("índice; --unidade TESTE", "zip", 10, 1, 3, 4, 14),
            ("sem índice; sem unidade", "pdf", 10, 4, 7, 11, 21),
            ("índice; sem unidade", "pdf", 10, 1, 3, 4, 14),
            ("sem índice; --unidade TESTE", "pdf", 10, 4, 7, 11, 21),
            ("índice; --unidade TESTE", "pdf", 10, 1, 3, 4, 14),
        ],
        "inclusão, abertura, exportação e totais coletados antes da comparação: {medicoes:#?}"
    );
    assert_eq!(
        medicoes
            .iter()
            .map(|etapa| (etapa.formato, etapa.formato_recebido.as_str()))
            .collect::<Vec<_>>(),
        [
            ("zip", "zip"),
            ("zip", "zip"),
            ("zip", "zip"),
            ("zip", "zip"),
            ("pdf", "pdf"),
            ("pdf", "pdf"),
            ("pdf", "pdf"),
            ("pdf", "pdf")
        ],
        "formato do recibo: {medicoes:#?}"
    );
    for etapa in &medicoes {
        assert_eq!(
            etapa.trilha_inclusao,
            [
                "GET procedimento_controlar 200",
                "POST protocolo_pesquisa_rapida 302",
                "GET procedimento_trabalhar 200",
                "GET procedimento_visualizar 200",
                "GET documento_escolher_tipo 200",
                "GET documento_receber 200",
                "POST documento_receber 200",
                "POST documento_upload_anexo 200",
                "POST documento_receber 200",
                "GET procedimento_visualizar 200",
            ],
            "inclusão: {medicoes:#?}"
        );
        assert_eq!(etapa.abertura, etapa.trilha_abertura.len(), "{medicoes:#?}");
        assert_eq!(
            etapa.exportacao,
            etapa.trilha_exportacao.len(),
            "{medicoes:#?}"
        );
        let fria = etapa.modo.starts_with("sem índice");
        let esperado_abertura = if fria {
            vec![
                "GET procedimento_controlar 200".to_owned(),
                "POST protocolo_pesquisa_rapida 302".to_owned(),
                "GET procedimento_trabalhar 200".to_owned(),
                "GET procedimento_visualizar 200".to_owned(),
            ]
        } else {
            vec!["GET procedimento_visualizar 200".to_owned()]
        };
        let acao = if etapa.formato == "pdf" {
            "procedimento_gerar_pdf"
        } else {
            "procedimento_gerar_zip"
        };
        let get_formulario = format!("GET {acao} 200");
        let post_formulario = format!("POST {acao} 200");
        let esperado_exportacao = if fria {
            vec![
                "GET procedimento_controlar 200".to_owned(),
                "POST protocolo_pesquisa_rapida 302".to_owned(),
                "GET procedimento_trabalhar 200".to_owned(),
                "GET procedimento_visualizar 200".to_owned(),
                get_formulario,
                post_formulario,
                "GET exibir_arquivo 200".to_owned(),
            ]
        } else {
            vec![
                get_formulario,
                post_formulario,
                "GET exibir_arquivo 200".to_owned(),
            ]
        };
        assert_eq!(
            etapa.trilha_abertura, esperado_abertura,
            "abertura: {medicoes:#?}"
        );
        assert_eq!(
            etapa.trilha_exportacao, esperado_exportacao,
            "exportação: {medicoes:#?}"
        );
    }
}

#[test]
fn exportacao_integral_sem_indice_mede_zip_e_pdf_completos() {
    let resultados = [
        (Leitura::Zip, "procedimento_gerar_zip", "zip"),
        (Leitura::PdfProcesso, "procedimento_gerar_pdf", "pdf"),
    ]
    .into_iter()
    .map(|(leitura, acao, formato)| (formato, acao, executar(None, false, leitura, &[])))
    .collect::<Vec<_>>();
    let medicoes: Vec<_> = resultados
        .iter()
        .map(|(formato, _, (saidas, eventos, _, _))| {
            let requisicoes = json(saidas.last().unwrap())["requisicoes"]
                .as_u64()
                .unwrap_or_default() as usize;
            let inicio = eventos.len().saturating_sub(requisicoes);
            (*formato, requisicoes, eventos[inicio..].to_vec())
        })
        .collect();
    assert_eq!(
        medicoes
            .iter()
            .map(|(_, total, _)| *total)
            .collect::<Vec<_>>(),
        [7, 7],
        "totais e trilhas de ZIP/PDF: {medicoes:?}"
    );
    for (formato, acao, (saidas, eventos, documentos, arquivos)) in resultados {
        assert_eq!(documentos, 1, "{formato}: {eventos:?}");
        for saida in &saidas {
            assert!(
                saida.status.success(),
                "{formato}: stderr={} HTTP={eventos:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
        }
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
fn exportacao_zip_com_unidade_reusa_oferta_integral_guardada() {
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
    assert_eq!(json(saidas.last().unwrap())["requisicoes"], 3);
    assert_eq!(
        &eventos[eventos.len() - 3..],
        [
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
