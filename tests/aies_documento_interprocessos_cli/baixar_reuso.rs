use super::apoio::{self, BYTES_PDF, DOC_PDF, ID_PDF, NUP_A, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

struct PastaDeSaida(PathBuf);

impl PastaDeSaida {
    fn nova(etapa: &str) -> Self {
        let agora = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("relógio")
            .as_nanos();
        let caminho = std::env::temp_dir().join(format!(
            "ies-baixar-pdf-{etapa}-{}-{agora}",
            std::process::id()
        ));
        std::fs::create_dir(&caminho).expect("diretório de saída da bancada");
        Self(caminho)
    }
}

impl Drop for PastaDeSaida {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("limpeza da saída da bancada");
    }
}

#[test]
fn cli_baixa_pdf_com_arvore_guardada_sem_cache_e_separa_aquecimento() {
    let frio_dir = PastaDeSaida::nova("frio");
    let quente_dir = PastaDeSaida::nova("quente");
    let argumentos_frios = [
        "--json",
        "documento",
        DOC_PDF,
        "--processo",
        NUP_A,
        "--saida",
        frio_dir.0.to_str().expect("caminho UTF-8"),
        "--sem-cache",
    ];
    let argumentos_quentes = [
        "--json",
        "documento",
        DOC_PDF,
        "--processo",
        NUP_A,
        "--saida",
        quente_dir.0.to_str().expect("caminho UTF-8"),
        "--sem-cache",
    ];

    let (saida_fria, trilha_fria, aquecimento_frio) =
        apoio::executar_baixar_indice_frio(&argumentos_frios);
    let (saida_quente, trilha_quente, aquecimento_quente) =
        apoio::executar_baixar_indice_quente(&argumentos_quentes);

    // Recolher os roteiros das duas leituras e seus aquecimentos antes das contagens.
    let trilhas = [
        &trilha_fria,
        &trilha_quente,
        &aquecimento_frio,
        &aquecimento_quente,
    ];
    assert!(saida_fria.status.success(), "trilhas={trilhas:?}");
    assert!(saida_quente.status.success(), "trilhas={trilhas:?}");
    let valor_frio = json(&saida_fria);
    let valor_quente = json(&saida_quente);
    let doc_frio = &valor_frio["documentos"][0];
    let doc_quente = &valor_quente["documentos"][0];
    for doc in [doc_frio, doc_quente] {
        assert_eq!(doc["numero"], DOC_PDF);
        assert_eq!(doc["id_documento"], ID_PDF);
        assert_eq!(doc["processo"]["nup"], NUP_A);
        assert_eq!(doc["fonte"], "documento_download_anexo");
        assert_eq!(doc["anexo"]["mime"], "application/pdf");
        assert_eq!(doc["arquivo"]["nome"], format!("{DOC_PDF}.pdf"));
        assert_eq!(doc["arquivo"]["gravado"], true);
        assert!(doc["texto"].is_null(), "o PDF bruto não vira texto: {doc}");
    }
    assert_eq!(
        doc_frio["unidade"], doc_quente["unidade"],
        "a unidade deve ser equivalente na leitura fria e quente: frio={doc_frio}, quente={doc_quente}"
    );
    assert_eq!(doc_frio["anexo"]["sha256"], doc_quente["anexo"]["sha256"]);
    assert_eq!(doc_frio["anexo"]["tamanho"], BYTES_PDF.len());
    assert_eq!(doc_quente["anexo"]["tamanho"], BYTES_PDF.len());

    let hash = hex::encode(Sha256::digest(BYTES_PDF));
    for (pasta, doc) in [(&frio_dir, doc_frio), (&quente_dir, doc_quente)] {
        let arquivo =
            std::fs::read(pasta.0.join(format!("{DOC_PDF}.pdf"))).expect("PDF gravado na saída");
        assert_eq!(arquivo, BYTES_PDF);
        assert_eq!(hex::encode(Sha256::digest(&arquivo)), hash);
        assert_eq!(doc["anexo"]["sha256"], hash);
        assert_eq!(doc["arquivo"]["sha256"], hash);
    }

    let eventos_frios: Vec<_> = trilha_fria.iter().map(String::as_str).collect();
    let eventos_quentes: Vec<_> = trilha_quente.iter().map(String::as_str).collect();
    let eventos_aquecimento: Vec<_> = aquecimento_quente.iter().map(String::as_str).collect();
    assert_eq!(
        eventos_frios,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_download_anexo",
        ]
    );
    assert_eq!(
        eventos_quentes,
        [
            "GET procedimento_visualizar",
            "GET documento_download_anexo"
        ]
    );
    assert_eq!(
        eventos_aquecimento,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert!(aquecimento_frio.is_empty());

    assert_eq!(
        valor_frio["requisicoes"].as_u64(),
        Some(trilha_fria.len() as u64)
    );
    assert_eq!(
        valor_quente["requisicoes"].as_u64(),
        Some(trilha_quente.len() as u64)
    );
    assert_eq!(valor_frio["requisicoes"], 5);
    assert_eq!(valor_quente["requisicoes"], 2);
    assert_eq!(aquecimento_quente.len(), 4);
    assert_eq!(aquecimento_quente.len() + trilha_quente.len(), 6);
}
