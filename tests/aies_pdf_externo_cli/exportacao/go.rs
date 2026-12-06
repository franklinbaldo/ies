//! Goiás, 06/12/2026. O teste padrão usa bytes sintéticos. A prova privada
//! usa o PDF da observação sem anexá-lo à fixture ou à saída do teste.
use super::{Leitura, executar, json};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use sha2::{Digest as _, Sha256};

pub(crate) const NUMERO_GO: &str = "202611867000128";
const DOCUMENTOS_GO: [&str; 2] = ["8447782", "8447744"];
const SHA256_GO: &str = "e7ffd56370cb4eecb06e7941925553c17423fcf6e28e8d95e8a274bf5dd9480c";

pub(crate) fn semear(banco: &mut Connection, origem: &Instalacao, pdf: &[u8]) {
    for (id, numero, versao) in [("21", DOCUMENTOS_GO[0], 1), ("22", DOCUMENTOS_GO[1], 4)] {
        documento_versoes::guardar(
            banco,
            crate::CENARIO,
            &DocumentoSimulado {
                instalacao: origem.clone(),
                id_documento: id.into(),
                id_procedimento: "10".into(),
                numero_processo: NUMERO_GO.into(),
                numero: numero.into(),
                tipo: "Despacho".into(),
                revisoes: vec![Revisao {
                    versao: std::num::NonZeroU32::new(versao).unwrap(),
                    usuario: "operador simulado".into(),
                    unidade: "TESTE".into(),
                    modificacao: "06/12/2026".into(),
                    html_corpo: "<p>Documento sintético</p>".into(),
                }],
            },
        )
        .unwrap();
    }
    anti_ies::registrar_pdf_integral_observado(banco, origem, crate::CENARIO, "10", pdf).unwrap();
}

pub(crate) fn conferir_pedido(bytes: &[u8], metodo: &str, acao: &str) {
    if !matches!(acao, "procedimento_gerar_pdf" | "exibir_arquivo") {
        return;
    }
    let pedido = bytes.split(|&b| b == b'\n').next().unwrap();
    let alvo = std::str::from_utf8(pedido)
        .unwrap()
        .split_ascii_whitespace()
        .nth(1)
        .unwrap();
    let query = alvo.split_once('?').unwrap().1;
    let ids: Vec<_> = form_urlencoded::parse(query.as_bytes())
        .filter_map(|(chave, valor)| (chave == "id_procedimento").then_some(valor))
        .collect();
    assert_eq!(ids, ["10"]);
    if metodo == "POST" {
        let fim = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let mut pares: Vec<_> = form_urlencoded::parse(&bytes[fim + 4..])
            .into_owned()
            .collect();
        pares.sort_unstable();
        let esperado = [
            ("hdnDocumentosApenas", ""),
            ("hdnDocumentosExceto", ""),
            ("hdnFlagGerar", "1"),
            ("hdnInfraTipoPagina", "2"),
            ("rdoTipo", "T"),
        ];
        assert!(
            pares
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .eq(esperado),
            "o POST divergiu da forma observada em Goiás"
        );
    }
}

fn conferir_exportacao(pdf: &[u8]) {
    let (saidas, eventos, externos, arquivo) =
        executar(None, false, Leitura::PdfIntegralObservado(pdf), &[]);
    assert_eq!(externos, 0);
    let [arvore, resultado] = saidas.as_slice() else {
        panic!("esperava a leitura da árvore e a exportação");
    };
    assert!(
        arvore.status.success(),
        "a árvore não foi lida: {eventos:?}"
    );
    assert!(
        resultado.status.success(),
        "a exportação falhou: {} {eventos:?}",
        String::from_utf8_lossy(&resultado.stderr)
    );
    let arvore = json(arvore);
    let documentos = arvore["documentos"].as_array().unwrap();
    let numeros: Vec<_> = documentos
        .iter()
        .map(|documento| documento["numero_sei"].as_str().unwrap())
        .collect();
    assert_eq!(numeros, DOCUMENTOS_GO);
    let passos: Vec<_> = eventos
        .iter()
        .map(String::as_str)
        .filter(|e| e.contains("procedimento_gerar_pdf") || e.contains("exibir_arquivo"))
        .collect();
    assert_eq!(
        passos,
        [
            "GET procedimento_gerar_pdf 200",
            "POST procedimento_gerar_pdf 200",
            "GET exibir_arquivo 200"
        ]
    );
    let baixado = arquivo.into_iter().next().flatten().unwrap();
    assert!(
        baixado == pdf,
        "o binário baixado não corresponde ao artefato"
    );
    let resultado = json(resultado);
    assert_eq!(resultado["numero"], NUMERO_GO);
    assert_eq!(resultado["formato"], "pdf");
    assert_eq!(resultado["tamanho_bytes"], pdf.len());
    assert_eq!(resultado["sha256"], hex::encode(Sha256::digest(pdf)));
}

#[test]
fn pdf_integral_go_projeta_formulario_e_preserva_artefato() {
    conferir_exportacao(b"%PDF-1.4\n1 0 obj\n%%EOF\n");
}

#[test]
#[ignore = "requer IES_PDF_INTEGRAL_GO_PRIVADO com o PDF da captura, fora do Git"]
fn pdf_integral_go_com_bytes_originais_privados() {
    let caminho = std::env::var_os("IES_PDF_INTEGRAL_GO_PRIVADO").expect("caminho privado do PDF");
    let pdf = std::fs::read(caminho).expect("PDF privado legível");
    assert_eq!(pdf.len(), 60_552);
    assert_eq!(hex::encode(Sha256::digest(&pdf)), SHA256_GO);
    conferir_exportacao(&pdf);
}
