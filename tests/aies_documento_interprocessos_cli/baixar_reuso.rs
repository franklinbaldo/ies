use super::apoio::{self, BYTES_PDF, DOC_PDF, ID_PDF, NUP_A, json};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn acoes(trilha: &[String]) -> Vec<&str> {
    trilha.iter().map(String::as_str).collect()
}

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
    let diagnostico = format!(
        "contagens frias/quentes/aquecimento frio/quente={}/{}/{}/{}; total quente={}; trilhas={trilhas:?}",
        trilha_fria.len(),
        trilha_quente.len(),
        aquecimento_frio.len(),
        aquecimento_quente.len(),
        aquecimento_quente.len() + trilha_quente.len(),
    );
    macro_rules! assert_eq_com_trilhas {
        ($esquerda:expr, $direita:expr) => {
            assert_eq!($esquerda, $direita, "{diagnostico}")
        };
    }
    macro_rules! assert_com_trilhas {
        ($condicao:expr) => {
            assert!($condicao, "{diagnostico}")
        };
    }
    assert!(saida_fria.status.success(), "{diagnostico}");
    assert!(saida_quente.status.success(), "{diagnostico}");
    let valor_frio = json(&saida_fria);
    let valor_quente = json(&saida_quente);
    let doc_frio = &valor_frio["documentos"][0];
    let doc_quente = &valor_quente["documentos"][0];
    for doc in [doc_frio, doc_quente] {
        assert_eq_com_trilhas!(doc["numero"], DOC_PDF);
        assert_eq_com_trilhas!(doc["id_documento"], ID_PDF);
        assert_eq_com_trilhas!(doc["processo"]["nup"], NUP_A);
        assert_com_trilhas!(doc["unidade"].is_null() || doc["unidade"] == "TESTE");
        assert_eq_com_trilhas!(doc["fonte"], "documento_download_anexo");
        assert_eq_com_trilhas!(doc["anexo"]["mime"], "application/pdf");
        assert_eq_com_trilhas!(doc["arquivo"]["nome"], format!("{DOC_PDF}.pdf"));
        assert_eq_com_trilhas!(doc["arquivo"]["gravado"], true);
        assert_com_trilhas!(doc["texto"].is_null());
    }
    // O campo de unidade da saída pode ser omitido ou preenchido conforme o caminho.
    assert_eq_com_trilhas!(doc_frio["anexo"]["sha256"], doc_quente["anexo"]["sha256"]);
    assert_eq_com_trilhas!(doc_frio["anexo"]["tamanho"], BYTES_PDF.len());
    assert_eq_com_trilhas!(doc_quente["anexo"]["tamanho"], BYTES_PDF.len());

    let hash = hex::encode(Sha256::digest(BYTES_PDF));
    for (pasta, doc) in [(&frio_dir, doc_frio), (&quente_dir, doc_quente)] {
        let arquivo =
            std::fs::read(pasta.0.join(format!("{DOC_PDF}.pdf"))).expect("PDF gravado na saída");
        assert_eq_com_trilhas!(arquivo, BYTES_PDF);
        assert_eq_com_trilhas!(hex::encode(Sha256::digest(&arquivo)), hash);
        assert_eq_com_trilhas!(doc["anexo"]["sha256"], hash);
        assert_eq_com_trilhas!(doc["arquivo"]["sha256"], hash);
    }

    let eventos_frios: Vec<_> = trilha_fria.iter().map(String::as_str).collect();
    let eventos_quentes: Vec<_> = trilha_quente.iter().map(String::as_str).collect();
    let eventos_aquecimento: Vec<_> = aquecimento_quente.iter().map(String::as_str).collect();
    assert_eq_com_trilhas!(
        eventos_frios,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_download_anexo",
        ]
    );
    assert_eq_com_trilhas!(
        eventos_quentes,
        [
            "GET procedimento_visualizar",
            "GET documento_download_anexo"
        ]
    );
    assert_eq_com_trilhas!(
        eventos_aquecimento,
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ]
    );
    assert_com_trilhas!(aquecimento_frio.is_empty());

    assert_eq_com_trilhas!(
        valor_frio["requisicoes"].as_u64(),
        Some(trilha_fria.len() as u64)
    );
    assert_eq_com_trilhas!(
        valor_quente["requisicoes"].as_u64(),
        Some(trilha_quente.len() as u64)
    );
    assert_eq_com_trilhas!(valor_frio["requisicoes"], 5);
    assert_eq_com_trilhas!(valor_quente["requisicoes"], 2);
    assert_eq_com_trilhas!(aquecimento_quente.len(), 4);
    assert_eq_com_trilhas!(aquecimento_quente.len() + trilha_quente.len(), 6);
}

#[test]
fn mover_e_baixar_reutiliza_destino_sem_confundir_arvore_da_origem() {
    conferir_mover_e_baixar(true);
}

#[test]
fn mover_e_baixar_reutiliza_destino_sem_informar_nup() {
    conferir_mover_e_baixar(false);
}

#[path = "destino_aquecido.rs"]
mod destino_aquecido;

fn conferir_mover_e_baixar(processo_explicito: bool) {
    let executar = |sufixo: &str, indice_vazio: bool| {
        let destino = PastaDeSaida::nova(sufixo);
        let mover = [
            "--json",
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_PDF,
            "--para",
            super::apoio::NUP_B,
            "--motivo",
            "Conferência do vínculo",
            "--confirmar",
        ];
        let mut baixar = vec!["--json", "documento", DOC_PDF];
        if processo_explicito {
            baixar.extend(["--processo", super::apoio::NUP_B]);
        }
        baixar.extend([
            "--saida",
            destino.0.to_str().expect("caminho UTF-8"),
            "--sem-cache",
        ]);
        let (movido, baixado, trilha_mover, trilha_baixar) =
            apoio::mover_e_baixar(indice_vazio, &mover, &baixar);
        assert!(movido.status.success(), "{trilha_mover:?}");
        assert!(
            baixado.status.success(),
            "índice={indice_vazio}; NUP explícito={processo_explicito}; {trilha_baixar:?}; {}",
            String::from_utf8_lossy(&baixado.stderr),
        );
        let movimento = json(&movido);
        let download = json(&baixado);
        assert_eq!(movimento["confirmado"], true);
        let documento = &download["documentos"][0];
        assert_eq!(documento["numero"], DOC_PDF);
        assert_eq!(documento["id_documento"], ID_PDF);
        assert_eq!(documento["processo"]["nup"], super::apoio::NUP_B);
        assert!(
            documento["unidade"].is_null() || documento["unidade"] == "TESTE",
            "unidade retornada: {}; mover={trilha_mover:?}; baixar={trilha_baixar:?}",
            documento["unidade"]
        );
        assert_eq!(documento["arquivo"]["gravado"], true);
        assert_eq!(documento["anexo"]["tamanho"], BYTES_PDF.len());
        assert_eq!(
            documento["anexo"]["sha256"],
            hex::encode(Sha256::digest(BYTES_PDF))
        );
        let gravado = std::fs::read(destino.0.join(format!("{DOC_PDF}.pdf"))).unwrap();
        assert_eq!(gravado, BYTES_PDF);
        assert_eq!(
            trilha_mover
                .iter()
                .filter(|acao| acao.as_str() == "POST documento_mover")
                .count(),
            1,
            "um único POST mutador: {trilha_mover:?}"
        );
        assert!(
            !trilha_baixar
                .iter()
                .any(|acao| acao == "POST documento_mover"),
            "a etapa de baixa não repete a escrita: {trilha_baixar:?}"
        );
        (trilha_mover, trilha_baixar, movimento, download)
    };

    let (mover_frio, baixar_frio, _, _) = executar("mover-baixar-frio", false);
    let (mover_indice, baixar_indice, _, _) = executar("mover-baixar-indice-vazio", true);
    let trilhas_observadas = (
        acoes(&mover_frio),
        acoes(&baixar_frio),
        acoes(&mover_indice),
        acoes(&baixar_indice),
    );
    let trilhas_esperadas = (
        vec![
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_mover",
            "POST sem_acao",
            "POST documento_mover",
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ],
        vec![
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_download_anexo",
        ],
        vec![
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_mover",
            "POST sem_acao",
            "POST documento_mover",
            "GET procedimento_visualizar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ],
        vec![
            "GET procedimento_visualizar",
            "GET documento_download_anexo",
        ],
    );
    assert_eq!(
        trilhas_observadas, trilhas_esperadas,
        "frio mover/baixar={:?}/{:?}; índice vazio mover/baixar={:?}/{:?}",
        mover_frio, baixar_frio, mover_indice, baixar_indice
    );
    let total_frio = mover_frio.len() + baixar_frio.len();
    let total_indice = mover_indice.len() + baixar_indice.len();
    assert_eq!(
        [mover_frio.len(), baixar_frio.len(), total_frio],
        [10, 5, 15],
        "frio: mover={mover_frio:?}; baixar={baixar_frio:?}"
    );
    assert_eq!(
        [mover_indice.len(), baixar_indice.len(), total_indice],
        [10, 2, 12],
        "índice inicialmente vazio: mover={mover_indice:?}; baixar={baixar_indice:?}"
    );
}

#[test]
fn cache_documental_nao_muda_de_identidade_para_nup_explicito() {
    let destino = PastaDeSaida::nova("mover-baixar-nup-origem");
    let mover = [
        "--json",
        "documento",
        "--processo",
        NUP_A,
        "mover",
        DOC_PDF,
        "--para",
        super::apoio::NUP_B,
        "--motivo",
        "Conferência do vínculo",
        "--confirmar",
    ];
    let baixar = [
        "--json",
        "documento",
        DOC_PDF,
        "--processo",
        NUP_A,
        "--saida",
        destino.0.to_str().expect("caminho UTF-8"),
        "--sem-cache",
    ];
    let (movido, baixado, trilha_mover, trilha_baixar) =
        apoio::mover_e_baixar(true, &mover, &baixar);
    assert!(movido.status.success(), "{trilha_mover:?}");
    assert!(!baixado.status.success(), "{trilha_baixar:?}");
    assert!(
        !trilha_baixar
            .iter()
            .any(|acao| acao == "GET documento_download_anexo"),
        "o documento movido não pode ser baixado pela origem antiga: {trilha_baixar:?}"
    );
}

#[test]
fn previa_mover_mede_caminho_frio_e_apos_abrir_origem_no_mesmo_sqlite() {
    for unidade in [None, Some("TESTE")] {
        let mut previa_args = vec!["--json"];
        if let Some(unidade) = unidade {
            previa_args.extend(["--unidade", unidade]);
        }
        previa_args.extend([
            "documento",
            "--processo",
            NUP_A,
            "mover",
            DOC_PDF,
            "--para",
            super::apoio::NUP_B,
            "--motivo",
            "Conferência do vínculo",
        ]);
        let (fria, trilha_fria) = apoio::executar_movimento(false, &previa_args);

        let mut abertura_args = vec!["--json"];
        if let Some(unidade) = unidade {
            abertura_args.extend(["--unidade", unidade]);
        }
        abertura_args.extend([
            "processo",
            NUP_A,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ]);
        let (
            abertura_sem_indice,
            previa_sem_indice,
            trilha_abertura_sem_indice,
            trilha_previa_sem_indice,
        ) = apoio::previa_apos_abrir_processo(false, &abertura_args, &previa_args);
        let (abertura_indice, previa_indice, trilha_abertura_indice, trilha_previa_indice) =
            apoio::previa_apos_abrir_processo(true, &abertura_args, &previa_args);

        for (saida, trilha) in [
            (&fria, &trilha_fria),
            (&previa_sem_indice, &trilha_previa_sem_indice),
            (&previa_indice, &trilha_previa_indice),
        ] {
            assert!(
                saida.status.success(),
                "{trilha:?}; {}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let valor = json(saida);
            assert_eq!(valor["confirmado"], false, "{trilha:?}");
            assert_eq!(valor["alterado"], false, "{trilha:?}");
            assert_eq!(valor["numero"], DOC_PDF, "{trilha:?}");
            assert_eq!(valor["id_documento"], ID_PDF, "{trilha:?}");
            assert_eq!(valor["processo_origem"], NUP_A, "{trilha:?}");
            assert_eq!(valor["processo_destino"], super::apoio::NUP_B, "{trilha:?}");
            assert_eq!(valor["requisicoes"], trilha.len(), "{trilha:?}");
            assert!(
                trilha.iter().all(|acao| acao != "POST documento_mover"),
                "a prévia não envia POST mutador: {trilha:?}"
            );
        }
        for (saida, trilha) in [
            (&abertura_sem_indice, &trilha_abertura_sem_indice),
            (&abertura_indice, &trilha_abertura_indice),
        ] {
            assert!(saida.status.success(), "{trilha:?}");
            assert_eq!(json(saida)["numero"], NUP_A);
            assert!(!trilha.iter().any(|acao| acao == "POST documento_mover"));
        }
        let abertura = [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
        ];
        let previa_fria = [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_mover",
            "POST sem_acao",
        ];
        let previa_quente = [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_mover",
            "POST sem_acao",
        ];
        assert_eq!(acoes(&trilha_fria), previa_fria, "unidade={unidade:?}");
        assert_eq!(acoes(&trilha_abertura_sem_indice), abertura);
        assert_eq!(acoes(&trilha_abertura_indice), abertura);
        assert_eq!(acoes(&trilha_previa_sem_indice), previa_fria);
        assert_eq!(acoes(&trilha_previa_indice), previa_quente);
        assert_eq!(trilha_fria.len(), 6);
        assert_eq!(trilha_abertura_sem_indice.len(), 4);
        assert_eq!(trilha_abertura_indice.len(), 4);
        assert_eq!(trilha_previa_sem_indice.len(), 6);
        assert_eq!(trilha_previa_indice.len(), 4);
        eprintln!(
            "unidade explícita={}; prévia direta fria=6; abertura sem índice={} e prévia adicional={}; abertura com índice inicialmente vazio={} e prévia adicional={}",
            unidade.is_some(),
            trilha_abertura_sem_indice.len(),
            trilha_previa_sem_indice.len(),
            trilha_abertura_indice.len(),
            trilha_previa_indice.len()
        );
    }
}

#[test]
fn unidade_explicita_mantem_a_validacao_da_tela_de_trabalho() {
    let destino = PastaDeSaida::nova("mover-baixar-unidade-explicita");
    let mover = [
        "--json",
        "documento",
        "--processo",
        NUP_A,
        "mover",
        DOC_PDF,
        "--para",
        super::apoio::NUP_B,
        "--motivo",
        "Conferência do vínculo",
        "--confirmar",
    ];
    let baixar = [
        "--json",
        "documento",
        DOC_PDF,
        "--processo",
        super::apoio::NUP_B,
        "--unidade",
        "TESTE",
        "--saida",
        destino.0.to_str().expect("caminho UTF-8"),
        "--sem-cache",
    ];
    let (movido, baixado, trilha_mover, trilha_baixar) =
        apoio::mover_e_baixar(true, &mover, &baixar);
    assert!(movido.status.success(), "{trilha_mover:?}");
    assert!(baixado.status.success(), "{trilha_baixar:?}");
    assert!(
        trilha_baixar
            .iter()
            .any(|acao| acao == "GET procedimento_trabalhar")
    );
    assert!(
        trilha_baixar
            .iter()
            .any(|acao| acao == "GET procedimento_visualizar")
    );
    assert!(
        trilha_baixar
            .iter()
            .any(|acao| acao == "GET documento_download_anexo")
    );
    let bytes = std::fs::read(destino.0.join(format!("{DOC_PDF}.pdf"))).unwrap();
    assert_eq!(bytes, BYTES_PDF);
}
