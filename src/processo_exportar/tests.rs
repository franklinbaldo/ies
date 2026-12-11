//! Hipóteses sintéticas dos leitores usados pelo comando.
use super::{Formato, endereco_download, submissao};
use crate::formulario_web::{CodificacaoDaTela, TelaServida};
use crate::instalacao::Instalacao;
use crate::tela_html::HtmlServido;

fn url(acao: &str, id: &str) -> String {
    format!(
        "controlador.php?acao={acao}&id_procedimento={id}&infra_hash={}",
        "a".repeat(64)
    )
}

#[test]
fn pdf_integral_reproduz_campos_observados_em_go_e_recusa_id_alheio() {
    let origem = Instalacao::interpretar("https://sei.example.org/sei").unwrap();
    let action = url("procedimento_gerar_pdf", "123");
    let absoluto = format!("{}/{action}", origem.url_base());
    let html = HtmlServido::de_teste(&format!(
        r#"<form id="frmProcedimentoPdf" method="post" action="{action}">
        <input type="hidden" name="hdnInfraTipoPagina" value="2">
        <input type="radio" name="rdoTipo" value="T" checked>
        <input type="radio" name="rdoTipo" value="E">
        <input type="radio" name="rdoTipo" value="A">
        <input type="hidden" name="hdnDocumentosExceto" value="">
        <input type="hidden" name="hdnDocumentosApenas" value="">
        <input type="hidden" name="hdnFlagGerar" value="0">
        <button type="submit" name="btnGerar">Gerar</button></form>"#
    ));
    let tela = TelaServida {
        url: &absoluto,
        html: &html,
        codificacao: CodificacaoDaTela::Utf8,
    };
    let post = submissao(&origem, &tela, "123", Formato::Pdf, None, None).unwrap();
    assert_eq!(
        post.corpo(),
        b"hdnInfraTipoPagina=2&rdoTipo=T&hdnDocumentosExceto=&hdnDocumentosApenas=&hdnFlagGerar=1"
    );
    assert!(submissao(&origem, &tela, "456", Formato::Pdf, None, None).is_err());
}

#[test]
fn download_exige_link_da_mesma_instalacao_e_processo() {
    let origem = Instalacao::interpretar("https://sei.example.org/sei").unwrap();
    let link = url("exibir_arquivo", "123");
    for (publicado, valido) in [
        (link.clone(), true),
        (url("exibir_arquivo", "456"), false),
        (format!("https://outro.example.org/sei/{link}"), false),
        (url("procedimento_gerar_pdf", "123"), false),
    ] {
        let html = HtmlServido::de_teste(&format!(
            "<iframe id=\"ifrDownload\"></iframe><script>\ndocument.getElementById('ifrDownload').src = '{publicado}';\n</script>"
        ));
        assert_eq!(endereco_download(&origem, &html, "123").is_ok(), valido);
    }
    assert!(
        endereco_download(
            &origem,
            &HtmlServido::de_teste("<iframe id=\"ifrDownload\"></iframe>"),
            "123"
        )
        .is_err()
    );
}

#[test]
fn download_sintetico_publica_bytes_e_recusa_respostas_divergentes() {
    use super::gravar;
    use crate::anexo_documento::LimiteDoAnexo;
    use crate::transporte::resposta_binaria::RespostaBinaria;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let instante = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let pasta = std::env::temp_dir().join(format!(
        "ies-exportar-{}-{}",
        std::process::id(),
        instante.as_nanos()
    ));
    fs::create_dir(&pasta).unwrap();
    let pdf = b"%PDF-1.7\nSINTETICO\n";
    let zip = b"PK\x05\x06\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
    let resposta = |status, mime: &str, tamanho: usize, corpo| RespostaBinaria {
        status,
        cabecalhos: vec![
            ("content-type".into(), mime.into()),
            ("content-length".into(), tamanho.to_string()),
        ],
        corpo,
    };
    let limite = LimiteDoAnexo::novo(100).unwrap();
    let destino = pasta.join("resultado");
    for (formato, mime, bytes, sha) in [
        (
            Formato::Pdf,
            "application/pdf",
            pdf.as_slice(),
            "e849e57051f3fa640beb4b379b78b76496d4ec0c948668e8fc1e98c78953bcfe",
        ),
        (
            Formato::Zip,
            "application/zip",
            zip.as_slice(),
            "8739c76e681f900923b900c9df0ef75cf421d39cabb54650c4b9ad19b6a76d85",
        ),
    ] {
        let resultado = gravar(
            resposta(200, mime, bytes.len(), bytes),
            formato,
            &destino,
            limite,
            &[],
        )
        .unwrap();
        assert_eq!(fs::read(&destino).unwrap(), bytes);
        assert_eq!(resultado.sha256, sha);
        assert_eq!(resultado.tamanho_bytes, u64::try_from(bytes.len()).unwrap());
        assert!(
            gravar(
                resposta(200, mime, bytes.len(), bytes),
                formato,
                &destino,
                limite,
                &[],
            )
            .is_err()
        );
        assert_eq!(fs::read(&destino).unwrap(), bytes);
        fs::remove_file(&destino).unwrap();
    }
    for (status, mime, tamanho, bytes, maximo) in [
        (503, "application/pdf", pdf.len(), pdf.as_slice(), 100),
        (200, "text/html", pdf.len(), pdf.as_slice(), 100),
        (200, "application/pdf", zip.len(), zip.as_slice(), 100),
        (200, "application/pdf", pdf.len() + 1, pdf.as_slice(), 100),
        (200, "application/pdf", pdf.len(), pdf.as_slice(), 8),
    ] {
        assert!(
            gravar(
                resposta(status, mime, tamanho, bytes),
                Formato::Pdf,
                &destino,
                LimiteDoAnexo::novo(maximo).unwrap(),
                &[],
            )
            .is_err()
        );
        assert_eq!(fs::read_dir(&pasta).unwrap().count(), 0);
    }
    let truncado = &zip[..4];
    let erro = gravar(
        resposta(200, "application/zip", truncado.len(), truncado),
        Formato::Zip,
        &destino,
        limite,
        &[],
    )
    .err()
    .expect("ZIP truncado deve ser recusado mesmo com o comprimento anunciado");
    assert!(matches!(
        erro.downcast_ref::<super::selecao_zip::ErroZip>(),
        Some(super::selecao_zip::ErroZip::ZipInvalido)
    ));
    assert_eq!(fs::read_dir(&pasta).unwrap().count(), 0);
    fs::remove_dir(&pasta).unwrap();
}

#[test]
fn selecao_por_identidade_lexical_e_nao_por_titulo() {
    use super::{ErroSelecao, selecao_da_arvore};
    use crate::arvore_processo::{Cancelamento, DocumentoNaArvore, NaturezaDoDocumento};

    let doc = |id: &str, numero: &str| DocumentoNaArvore {
        id: id.into(),
        rotulo: format!("Anexo ({numero})"),
        numero_sei: Some(numero.into()),
        pasta: None,
        natureza: NaturezaDoDocumento {
            icone: "documento_pdf".into(),
            cancelamento: Cancelamento::Ativo,
            dica: None,
        },
    };
    let docs = [doc("11", "0001"), doc("22", "0002")];
    let origem = Instalacao::interpretar("https://sei.example.org/sei").unwrap();
    assert_eq!(
        selecao_da_arvore(&docs, &["0002".into(), "0001".into()], "", &origem).unwrap(),
        "22±0002 - Anexo ¥11±0001 - Anexo "
    );
    assert!(matches!(
        selecao_da_arvore(&docs, &["22".into()], "", &origem),
        Err(ErroSelecao::DocumentoSelecionadoForaDaArvore)
    ));
    assert!(matches!(
        selecao_da_arvore(&docs, &["2".into()], "", &origem),
        Err(ErroSelecao::DocumentoSelecionadoForaDaArvore)
    ));
    assert!(matches!(
        selecao_da_arvore(&docs, &["0002".into(), "0002".into()], "", &origem),
        Err(ErroSelecao::DocumentoSelecionadoRepetido)
    ));
    assert!(matches!(
        selecao_da_arvore(
            &[doc("11", "0001"), doc("22", "0001")],
            &["0001".into()],
            "",
            &origem
        ),
        Err(ErroSelecao::IdentidadeDocumentalAmbigua)
    ));
}

#[test]
fn selecao_recusa_fechado_sem_excluir_anexo_recuperavel() {
    use super::{ErroSelecao, selecao_da_arvore};
    use crate::arvore_processo::ler_arvore;
    use crate::arvore_processo::tests::{NUP, arvore, no_documento, no_processo};
    use crate::arvore_processo::tests_conteudo::{com_src, src_anexo};

    let origem = Instalacao::interpretar("https://sei.example.org/sei").unwrap();
    let html = arvore(&[
        no_processo(0, "10", NUP),
        no_documento(1, "21", "10", "0000101"),
        no_documento(2, "22", "10", "0000102"),
    ]);
    let html = com_src(&html, 2, &src_anexo());
    let lida = ler_arvore(&html, NUP, "10").unwrap();
    let docs = &lida.documentos;
    assert!(selecao_da_arvore(docs, &["0000102".into()], &html, &origem).is_ok());
    for pedidos in [
        vec!["0000101".into()],
        vec!["0000102".into(), "0000101".into()],
    ] {
        assert!(matches!(
            selecao_da_arvore(docs, &pedidos, &html, &origem),
            Err(ErroSelecao::DocumentoSelecionadoInacessivel)
        ));
    }
    // Conteúdo vazio não basta: barra publicada ou a3 não fechado.
    for outro in [
        html.replace("Nos[1].acoes = '';", "Nos[1].acoes = '<span>Ação</span>';"),
        html.replacen(
            "\"about:blank\",\"ifrVisualizacao\"",
            "\"outra\",\"ifrVisualizacao\"",
            2,
        ),
        html.replace("Nos[1].src = '';\n", ""),
    ] {
        assert!(selecao_da_arvore(docs, &["0000101".into()], &outro, &origem).is_ok());
    }
}

#[test]
fn interrupcao_apos_prefixo_pdf_nao_publica_arquivo() {
    use super::gravar;
    use crate::anexo_documento::LimiteDoAnexo;
    use crate::transporte::resposta_binaria::RespostaBinaria;
    use std::io::{self, Read};
    use std::time::{SystemTime, UNIX_EPOCH};

    struct Interrompido(bool);
    impl Read for Interrompido {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0 {
                return Err(io::Error::from(io::ErrorKind::TimedOut));
            }
            self.0 = true;
            buf[..5].copy_from_slice(b"%PDF-");
            Ok(5)
        }
    }

    let instante = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let pasta = std::env::temp_dir().join(format!(
        "ies-exportar-interrompido-{}-{}",
        std::process::id(),
        instante.as_nanos()
    ));
    std::fs::create_dir(&pasta).unwrap();
    let destino = pasta.join("resultado.pdf");
    let resposta = RespostaBinaria {
        status: 200,
        cabecalhos: vec![("content-type".into(), "application/pdf".into())],
        corpo: Interrompido(false),
    };
    assert!(
        gravar(
            resposta,
            Formato::Pdf,
            &destino,
            LimiteDoAnexo::novo(100).unwrap(),
            &[],
        )
        .is_err()
    );
    assert_eq!(std::fs::read_dir(&pasta).unwrap().count(), 0);
    std::fs::remove_dir(&pasta).unwrap();
}

#[test]
fn recibo_humano_distingue_escopo_solicitado_e_verificacao() {
    use super::{Arquivo, Pedido, recibo_humano};
    use crate::anexo_documento::LimiteDoAnexo;
    use crate::processo::NumeroProcesso;
    use std::path::Path;

    let numero = NumeroProcesso::novo("00001.000001/2026-01").unwrap();
    let arquivo = Arquivo {
        tamanho_bytes: 42,
        sha256: "a".repeat(64),
    };
    let documentos = ["0007".into(), "7".into()];
    for (formato, rotulo) in [(Formato::Pdf, "PDF"), (Formato::Zip, "ZIP")] {
        for selecao in [documentos.as_slice(), &[]] {
            let pedido = Pedido {
                numero: &numero,
                unidade: None,
                formato,
                saida: Path::new("resultado com espaço"),
                limite: LimiteDoAnexo::novo(100).unwrap(),
                documentos: selecao,
            };
            let texto = recibo_humano(&pedido, &arquivo);
            assert!(texto.contains("42 bytes"));
            assert!(texto.contains("resultado com espaço"));
            assert!(texto.contains(&arquivo.sha256));
            assert!(texto.contains(&format!("Formato: {rotulo};")));
            if selecao.is_empty() {
                assert!(texto.contains("integral solicitado"));
                assert!(!texto.contains("seletivo solicitado"));
            } else {
                assert!(texto.contains("seletivo solicitado: 0007, 7"));
            }
            if matches!(formato, Formato::Zip) && !selecao.is_empty() {
                assert!(texto.contains("Membros nominais do ZIP seletivo conferidos"));
                assert!(texto.contains("não autenticado"));
            } else {
                assert!(texto.contains("Completude e conteúdo documental não verificados"));
            }
        }
    }
}
