//! Regressões da confirmação externa; transporte exclusivamente sintético.
use super::*;
use crate::arvore_processo::{Cancelamento, NaturezaDoDocumento};
use crate::documento_externo_incluir::cadastro::observar_cadastro;
use crate::formulario_web::{CodificacaoDaTela, Redirecionamento302};
use crate::tela_html::HtmlServido;

const URL: &str = "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_receber&id_procedimento=10&infra_hash=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn html() -> String {
    format!(
        r#"<form id="frmDocumentoCadastro" method="post" action="controlador.php?acao=documento_receber&amp;id_procedimento=10&amp;infra_hash={hash}">
<select id="selSerie" name="selSerie"><option value="293" selected>Anexo</option></select>
<input type="hidden" id="hdnIdSerie" name="hdnIdSerie" value="293">
<input type="hidden" id="hdnFlagDocumentoCadastro" name="hdnFlagDocumentoCadastro" value="1">
<input type="hidden" id="hdnAnexos" name="hdnAnexos" value="">
<input type="text" name="txtDataElaboracao" value="">
<input type="radio" name="rdoFormato" value="N" checked>
<input type="radio" name="rdoNivelAcesso" value="0" checked>
</form><form id="frmAnexos"><input type="file" name="filArquivo"></form>
<script>var arrExt = [];
arrExt[0] = {{nome : "pdf", tamanho : 200}};
objTabelaAnexos.adicionar([arr['nome_upload'],arr['nome'],arr['data_hora'],arr['tamanho'],infraFormatarTamanhoBytes(arr['tamanho'])]);
objUpload = new infraUpload('frmAnexos','controlador.php?acao=documento_upload_anexo&infra_hash=SINTETICO');</script>"#,
        hash = "a".repeat(64)
    )
}

fn foto(novo: bool) -> FotoProcesso {
    let documentos = if novo {
        vec![DocumentoNaArvore {
            id: "42".into(),
            rotulo: "Anexo (123)".into(),
            numero_sei: Some("123".into()),
            pasta: None,
            natureza: NaturezaDoDocumento {
                icone: "documento_pdf".into(),
                cancelamento: Cancelamento::Ativo,
                dica: None,
            },
        }]
    } else {
        vec![]
    };
    FotoProcesso {
        id: "10".into(),
        documentos,
        pastas_nao_carregadas: false,
    }
}

fn recibo() -> ReciboUpload {
    ReciboUpload {
        nome_upload: "temp-42".into(),
        nome: "prova.pdf".into(),
        tipo: "application/pdf".into(),
        tamanho_bytes: 68,
        data_hora: "11/10/2026 11:07:50".into(),
    }
}

fn contexto() -> (String, Instalacao) {
    (
        html(),
        Instalacao::interpretar("https://sei.exemplo.gov.br/sei").unwrap(),
    )
}

#[test]
fn confirmado_so_apos_cadastro_e_releitura_unica() {
    let (html, instalacao) = contexto();
    let cadastro = observar_cadastro(&HtmlServido::de_teste(&html), "Anexo", 68).unwrap();
    let tela = TelaServida {
        url: URL,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let mut passos = Vec::new();
    let resultado = confirmar_sequencia(
        &mut passos,
        &instalacao,
        &tela,
        "ABC",
        &cadastro,
        &foto(false),
        "Anexo",
        None,
        |p| {
            p.push("upload");
            Ok(recibo())
        },
        |p, s| {
            p.push("cadastro");
            assert!(
                std::str::from_utf8(s.corpo())
                    .unwrap()
                    .contains("hdnAnexos=temp-42")
            );
            Ok(RespostaDoEnvio::Redirecionamento(
                Redirecionamento302::sintetico(
                    Some("controlador.php?acao=arvore_visualizar&id_documento=42"),
                    URL,
                ),
            ))
        },
        |p| {
            p.push("reler");
            Ok(foto(true))
        },
    );
    assert_eq!(resultado.unwrap(), "123");
    assert_eq!(passos, ["upload", "cadastro", "reler"]);
}

#[test]
fn upload_recusado_nao_cadastra_nem_rele() {
    let (html, instalacao) = contexto();
    let cadastro = observar_cadastro(&HtmlServido::de_teste(&html), "Anexo", 68).unwrap();
    let tela = TelaServida {
        url: URL,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let mut passos = Vec::new();
    let erro = confirmar_sequencia(
        &mut passos,
        &instalacao,
        &tela,
        "ABC",
        &cadastro,
        &foto(false),
        "Anexo",
        None,
        |p| {
            p.push("upload");
            Err(FalhaUpload::Recusado {
                motivo: "recusado".into(),
            })
        },
        |_, _| panic!("sem cadastro"),
        |_| panic!("sem releitura"),
    )
    .unwrap_err();
    assert!(matches!(erro, FalhaConfirmacao::UploadRecusado(_)));
    assert_eq!(passos, ["upload"]);
}

#[test]
fn html_generico_e_arvore_nova_nao_provam_autoria() {
    let (html, instalacao) = contexto();
    let cadastro = observar_cadastro(&HtmlServido::de_teste(&html), "Anexo", 68).unwrap();
    let tela = TelaServida {
        url: URL,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let mut passos = Vec::new();
    let erro = confirmar_sequencia(
        &mut passos,
        &instalacao,
        &tela,
        "ABC",
        &cadastro,
        &foto(false),
        "Anexo",
        None,
        |p| {
            p.push("upload");
            Ok(recibo())
        },
        |p, _| {
            p.push("cadastro");
            Ok(RespostaDoEnvio::Html(HtmlServido::de_teste(
                "<html>ok</html>",
            )))
        },
        |p| {
            p.push("reler");
            Ok(foto(true))
        },
    )
    .unwrap_err();
    assert!(matches!(erro, FalhaConfirmacao::NaoConfirmado));
    assert!(erro.temporario_possivel());
    assert_eq!(passos, ["upload", "cadastro", "reler"]);
}

#[test]
fn documento_interno_com_mesmo_rotulo_nao_confirma_externo() {
    // A releitura precisa comprovar que o documento é EXTERNO.
    // Rótulo/Número novos, isoladamente, não comprovam sua natureza.
    // Ícone ausente ou fora da forma não chega aqui: a leitura da árvore recusa.
    let (html, instalacao) = contexto();
    let cadastro = observar_cadastro(&HtmlServido::de_teste(&html), "Anexo", 68).unwrap();
    let tela = TelaServida {
        url: URL,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let erro = confirmar_sequencia(
        &mut (),
        &instalacao,
        &tela,
        "ABC",
        &cadastro,
        &foto(false),
        "Anexo",
        None,
        |()| Ok(recibo()),
        |(), _| {
            Ok(RespostaDoEnvio::Redirecionamento(
                Redirecionamento302::sintetico(
                    Some("controlador.php?acao=arvore_visualizar&id_documento=42"),
                    URL,
                ),
            ))
        },
        |()| {
            let mut leitura = foto(true);
            leitura.documentos[0].natureza.icone = "documento_interno".to_owned();
            Ok(leitura)
        },
    )
    .unwrap_err();
    assert!(matches!(erro, FalhaConfirmacao::NaoConfirmado));
}

#[test]
fn causas_da_confirmacao_externa_permanecem_na_cadeia_de_erros() {
    use std::error::Error as _;

    let casos = [
        FalhaConfirmacao::UploadRecusado(FalhaUpload::Recusado {
            motivo: "recusado".to_owned(),
        }),
        FalhaConfirmacao::UploadIncerto(FalhaUpload::NaoConfirmado {
            status_http: Some(503),
        }),
    ];
    for erro in &casos {
        assert!(
            erro.source()
                .and_then(|causa| causa.downcast_ref::<FalhaUpload>())
                .is_some(),
            "fonte do upload perdida: {erro:?}"
        );
    }

    let cadastro = FalhaConfirmacao::TemporarioSemCadastro(FalhaCadastroEnvio::ReciboSemData);
    assert!(
        cadastro
            .source()
            .and_then(|causa| causa.downcast_ref::<FalhaCadastroEnvio>())
            .is_some(),
        "fonte da preparacao do cadastro perdida"
    );
}

#[test]
fn temporario_possivel_distingue_recusa_explicita_de_efeito_incerto() {
    let recusado = FalhaConfirmacao::UploadRecusado(FalhaUpload::Recusado {
        motivo: "arquivo inválido".to_owned(),
    });
    assert!(!recusado.temporario_possivel());
    assert!(!recusado.to_string().contains("incerto"));

    let incerto = FalhaConfirmacao::UploadIncerto(FalhaUpload::NaoConfirmado {
        status_http: Some(503),
    });
    assert!(incerto.temporario_possivel());
}

#[test]
fn confirmar_sequencia_com_opcoes_confere_numero_e_nome_arvore_e_icone_html() {
    use super::super::cadastro_envio::{FormatoExterno, OpcoesCadastro};
    use super::super::confirmacao::confirmar_sequencia_com_opcoes;

    let (mut html, instalacao) = contexto();
    html = html.replace(
        r#"<input type="radio" name="rdoFormato" value="N" checked>"#,
        r#"<select id="selTipoConferencia" name="selTipoConferencia"><option value="null"> </option><option value="4">Cópia simples</option></select><input type="radio" name="rdoFormato" value="N" checked><input type="radio" name="rdoFormato" value="D"><input type="text" name="txtNumero" value=""><input type="text" name="txtNomeArvore" value=""><textarea name="txaObservacoes"></textarea>"#,
    );
    html = html.replace(
        r#"arrExt[0] = {nome : "pdf", tamanho : 200};"#,
        "arrExt[0] = {nome : \"pdf\", tamanho : 200};\narrExt[1] = {nome : \"html\", tamanho : 10};",
    );
    let servido = HtmlServido::de_teste(&html);
    let cadastro = crate::documento_externo_incluir::cadastro::observar_cadastro_arquivo(
        &servido, "Anexo", "html", 42,
    )
    .unwrap();
    let tela = TelaServida {
        url: URL,
        html: &servido,
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let opcoes = OpcoesCadastro {
        formato: FormatoExterno::Digitalizado,
        tipo_conferencia: Some("Cópia simples"),
        data: Some(crate::processo_prazo::data_do_prazo("10/12/2026").unwrap()),
        numero: Some("001"),
        nome_arvore: Some("Edital"),
        observacao: Some("Obs HTML"),
    };
    let mut corpo_post = String::new();
    let numero = confirmar_sequencia_com_opcoes(
        &mut corpo_post,
        &instalacao,
        &tela,
        "ABC",
        &cadastro,
        &foto(false),
        "Anexo",
        "html",
        opcoes,
        None,
        |_| Ok(recibo()),
        |post, submissao| {
            *post = String::from_utf8_lossy(submissao.corpo()).into_owned();
            Ok(RespostaDoEnvio::Redirecionamento(
                Redirecionamento302::sintetico(
                    Some("controlador.php?acao=arvore_visualizar&id_documento=42"),
                    URL,
                ),
            ))
        },
        |_| {
            let mut leitura = foto(true);
            leitura.documentos[0].numero_sei = Some("0012272".to_owned());
            leitura.documentos[0].rotulo = "Anexo 001 - Edital (0012272)".to_owned();
            leitura.documentos[0].natureza.icone = "documento_html".to_owned();
            Ok(leitura)
        },
    )
    .unwrap();
    assert_eq!(numero, "0012272");
    assert!(corpo_post.contains("rdoFormato=D"), "{corpo_post}");
    assert!(corpo_post.contains("selTipoConferencia=4"), "{corpo_post}");
    assert!(
        corpo_post.contains("txtDataElaboracao=10%2F12%2F2026"),
        "{corpo_post}"
    );
    assert!(corpo_post.contains("txtNumero=001"), "{corpo_post}");
    assert!(corpo_post.contains("txtNomeArvore=Edital"), "{corpo_post}");
    assert!(
        corpo_post.contains("txaObservacoes=Obs+HTML"),
        "{corpo_post}"
    );
}
