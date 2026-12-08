//! Goiás, 06/12/2026. O teste padrão usa bytes sintéticos. A prova privada
//! usa o PDF da observação sem anexá-lo à fixture ou à saída do teste.
use super::{Leitura, executar, json};
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use iesei::editor_documento::{self, Edicao, Oferta, Secao};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use sha2::{Digest as _, Sha256};

pub(crate) const NUMERO_GO: &str = "202611867000128";
const DOCUMENTOS_GO: [&str; 2] = ["8447782", "8447744"];
const SHA256_GO: &str = "e7ffd56370cb4eecb06e7941925553c17423fcf6e28e8d95e8a274bf5dd9480c";

fn semear_documentos(banco: &mut Connection, origem: &Instalacao) {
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
}

pub(crate) fn semear(banco: &mut Connection, origem: &Instalacao, pdf: &[u8]) {
    semear_documentos(banco, origem);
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

// A prova abaixo usa o receptor HTTP real e o mesmo banco durante toda a
// sequência. Não depende de PDF privado nem afirma um replay do editor GO.
fn conferir_pdf_apos_alteracao(
    oferta_inicial: Option<Oferta>,
    alterar: fn(&mut Connection, &Instalacao),
) {
    use std::io::{Read as _, Write as _};
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;

    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = escuta.local_addr().unwrap();
    let pdf = b"%PDF-1.4\n% versao anterior sintetica\n%%EOF\n";
    let servidor = std::thread::spawn(move || {
        let (mut banco, origem) = crate::bancada_pdf::preparar_banco_com_numero(NUMERO_GO);
        semear_documentos(&mut banco, &origem);
        if let Some(oferta) = oferta_inicial {
            editor_documento::registrar_oferta(&banco, &origem, crate::CENARIO, "22", oferta)
                .unwrap();
        }
        anti_ies::registrar_pdf_integral_observado(&banco, &origem, crate::CENARIO, "10", pdf)
            .unwrap();
        for etapa in 0..3 {
            if etapa == 1 {
                // Uma reimportação idêntica não torna o artefato obsoleto.
                let doc = documento_versoes::ler(&banco, &origem, crate::CENARIO, "22")
                    .unwrap()
                    .unwrap();
                documento_versoes::guardar(&mut banco, crate::CENARIO, &doc).unwrap();
                if let Some(oferta) = oferta_inicial {
                    editor_documento::registrar_oferta(
                        &banco,
                        &origem,
                        crate::CENARIO,
                        "22",
                        oferta,
                    )
                    .unwrap();
                }
            }
            if etapa == 2 {
                alterar(&mut banco, &origem);
            }
            let (mut fluxo, peer) = escuta.accept().unwrap();
            assert!(peer.ip().is_loopback());
            fluxo
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            fluxo
                .set_write_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            anti_ies::atender_http(&mut fluxo, Some((&banco, &origem, crate::CENARIO))).unwrap();
        }
    });
    let pedir = || {
        let mut fluxo = TcpStream::connect_timeout(&endereco, Duration::from_secs(5)).unwrap();
        fluxo
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        fluxo
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            fluxo,
            "GET /controlador.php?acao=exibir_arquivo&id_procedimento=10&formato=pdf HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut resposta = Vec::new();
        fluxo.read_to_end(&mut resposta).unwrap();
        resposta
    };
    let antes = pedir();
    let identico = pedir();
    let depois = pedir();
    servidor.join().unwrap();
    assert!(antes.starts_with(b"HTTP/1.1 200 "));
    assert!(antes.ends_with(pdf));
    assert!(identico.starts_with(b"HTTP/1.1 200 "));
    assert!(identico.ends_with(pdf));
    assert!(depois.starts_with(b"HTTP/1.1 503 "));
    assert!(!depois.ends_with(pdf));
}

const OFERTA_SEM_ASSINATURAS: Option<Oferta> = Some(Oferta {
    editavel: true,
    assinaturas: 0,
});

#[test]
fn pdf_integral_go_nao_reutiliza_bytes_de_revisao_anterior() {
    conferir_pdf_apos_alteracao(OFERTA_SEM_ASSINATURAS, |banco, origem| {
        let publicacao = editor_documento::publicar(
            banco,
            origem,
            crate::CENARIO,
            "22",
            Edicao {
                versao_base: std::num::NonZeroU32::new(4).unwrap(),
                html_base: "<p>Documento sintético</p>",
                html_editado: "<p>Nova revisão sintética</p>",
                confirmar_assinaturas: false,
            },
        )
        .unwrap();
        assert_eq!(publicacao.versao_nova.get(), 5);
        let doc = documento_versoes::ler(banco, origem, crate::CENARIO, "22")
            .unwrap()
            .unwrap();
        assert_eq!(doc.revisoes.len(), 2);
        assert_eq!(
            doc.revisoes.last().unwrap().html_corpo,
            "<p>Nova revisão sintética</p>"
        );
    });
}

#[test]
fn pdf_integral_go_nao_reutiliza_bytes_apos_reimportacao_divergente() {
    conferir_pdf_apos_alteracao(OFERTA_SEM_ASSINATURAS, |banco, origem| {
        let mut doc = documento_versoes::ler(banco, origem, crate::CENARIO, "22")
            .unwrap()
            .unwrap();
        doc.revisoes.last_mut().unwrap().html_corpo = "<p>Outra observação</p>".into();
        documento_versoes::guardar(banco, crate::CENARIO, &doc).unwrap();
        assert_eq!(
            documento_versoes::ler(banco, origem, crate::CENARIO, "22").unwrap(),
            Some(doc)
        );
    });
}

#[test]
fn pdf_integral_go_nao_reutiliza_bytes_apos_observar_secoes() {
    conferir_pdf_apos_alteracao(OFERTA_SEM_ASSINATURAS, |banco, origem| {
        let versao = std::num::NonZeroU32::new(4).unwrap();
        let secoes = [
            Secao {
                nome: "txaEditor_1".into(),
                principal: true,
                html: "<p>Documento sintético</p>".into(),
            },
            Secao {
                nome: "txaEditor_2".into(),
                principal: false,
                html: "<p>Cabeçalho agora observado</p>".into(),
            },
        ];
        editor_documento::registrar_secoes(banco, origem, crate::CENARIO, "22", versao, &secoes)
            .unwrap();
        assert_eq!(
            editor_documento::ler_secoes(banco, origem, crate::CENARIO, "22", versao).unwrap(),
            secoes
        );
    });
}

#[test]
fn pdf_integral_go_nao_reutiliza_bytes_apos_acrescentar_assinatura() {
    conferir_pdf_apos_alteracao(
        Some(Oferta {
            editavel: true,
            assinaturas: 1,
        }),
        |banco, origem| {
            editor_documento::registrar_oferta(
                banco,
                origem,
                crate::CENARIO,
                "22",
                Oferta {
                    editavel: true,
                    assinaturas: 2,
                },
            )
            .unwrap();
        },
    );
}

#[test]
fn pdf_integral_go_nao_reutiliza_bytes_apos_retirar_assinatura() {
    conferir_pdf_apos_alteracao(
        Some(Oferta {
            editavel: true,
            assinaturas: 2,
        }),
        |banco, origem| {
            editor_documento::registrar_oferta(
                banco,
                origem,
                crate::CENARIO,
                "22",
                Oferta {
                    editavel: true,
                    assinaturas: 1,
                },
            )
            .unwrap();
        },
    );
}

#[test]
fn pdf_integral_go_distingue_assinaturas_desconhecidas_de_zero() {
    conferir_pdf_apos_alteracao(None, |banco, origem| {
        editor_documento::registrar_oferta(
            banco,
            origem,
            crate::CENARIO,
            "22",
            Oferta {
                editavel: false,
                assinaturas: 0,
            },
        )
        .unwrap();
    });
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
