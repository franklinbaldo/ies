use super::*;
use crate::formulario_web::{ErroSubmissaoFormulario, Redirecionamento302, RespostaDoEnvio};
use crate::historico_processo::{AndamentosLidos, TipoDoHistorico};
use crate::processo::Andamento;
use crate::transporte::FalhaTransporte;

fn historico(itens: Vec<Andamento>) -> AndamentosLidos {
    AndamentosLidos {
        tipo: TipoDoHistorico::Completo,
        total_declarado: u64::try_from(itens.len()).unwrap(),
        itens,
    }
}

fn andamento(descricao: &str) -> Andamento {
    Andamento {
        ocorrido_em: "10/12/2026 12:00:00".to_owned(),
        unidade: Some("TESTE".to_owned()),
        usuario: Some("usuario".to_owned()),
        descricao: descricao.to_owned(),
    }
}

fn historico_com_envio() -> AndamentosLidos {
    historico(vec![andamento(
        "Envio de correspondência eletrônica 42 ao destinatário",
    )])
}

#[test]
fn recusa_explicita_preserva_mensagem_sem_indicar_efeito_incerto() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
            "Destinatário recusado.".to_owned(),
        )),
        historico(Vec::new()),
        historico(Vec::new()),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailRecusadoPeloSei"), "{texto}");
    assert!(texto.contains("Destinatário recusado."), "{texto}");
    assert!(!texto.contains("EnvioDeEmailIncerto"), "{texto}");
}

#[test]
fn recusa_explicita_com_historico_alterado_nao_vira_recibo() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
            "Destinatário recusado.".to_owned(),
        )),
        historico(Vec::new()),
        historico_com_envio(),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailIncerto"), "{texto}");
    assert!(texto.contains("EnvioDeEmailRecusadoPeloSei"), "{texto}");
    assert!(texto.contains("Destinatário recusado."), "{texto}");
}

#[test]
fn falha_de_rede_permanece_incerta_mesmo_com_novo_andamento() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::Transporte(FalhaTransporte::Rede)),
        historico(Vec::new()),
        historico_com_envio(),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailIncerto"), "{texto}");
    assert!(!texto.contains("Envio de correspondência eletrônica 42"));
}

#[test]
fn resposta_ambigua_nao_vira_recibo_apenas_pelo_historico() {
    let resposta = RespostaDoEnvio::Redirecionamento(Redirecionamento302::sintetico(
        Some("controlador.php?acao=procedimento_trabalhar"),
        "https://sei.exemplo.test/sei/controlador.php?acao=documento_enviar_email",
    ));
    let erro =
        conferir_envio_e_historico(Ok(resposta), historico(Vec::new()), historico_com_envio())
            .unwrap_err();

    assert!(format!("{erro:#}").contains("EnvioDeEmailIncerto"));
}

#[test]
fn resposta_aceita_e_novo_andamento_preservam_o_recibo() {
    let resposta = RespostaDoEnvio::Html(crate::tela_html::HtmlServido::de_teste(
        r"<html><script>alert('E-mail enviado.\n\nVerifique posteriormente a caixa postal da unidade');</script></html>",
    ));
    let id = conferir_envio_e_historico(Ok(resposta), historico(Vec::new()), historico_com_envio())
        .unwrap();

    assert_eq!(id, "42");
}

#[test]
fn link_do_formulario_aceita_variavel_inline_do_sei5() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let html = HtmlServido::de_teste(&format!(
        "<html><script type=\"text/javascript\">\nvar linkDocumentoEnviarEmail = 'controlador.php?acao=documento_enviar_email&id_procedimento=10&id_documento=20&infra_hash={hash}';\nfunction enviarEmailDocumento(){{\ninfraAbrirJanelaModal(linkDocumentoEnviarEmail,750,550);\n}}\n</script></html>"
    ));
    let url = link_do_formulario(&instalacao, &html, ("10", "20")).unwrap();
    assert_eq!(
        url,
        format!(
            "https://sei.test/sei/controlador.php?acao=documento_enviar_email&id_procedimento=10&id_documento=20&infra_hash={hash}"
        )
    );
}

#[test]
fn derivar_aceita_sel_de_com_nome_entre_angulos() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let html = HtmlServido::de_teste(&format!(
        r#"<html><form id="frmEmail" method="post" action="controlador.php?acao=documento_enviar_email&id_procedimento=10&id_documento=20&infra_hash={hash}"><input type="hidden" name="hdnFlagEmail" value=""><input type="hidden" name="hdnDestinatario" value=""><input type="hidden" name="hdnDocumentos" value=""><select name="selDe"><option value="ORGAO1/Teste &lt;remetente@exemplo.gov.br&gt;">Obfuscado</option><option value="ORGAO1/Outro &lt;outro@exemplo.gov.br&gt;">Outro</option></select><select name="selDocumentos"><option value="20">Ofício 1</option></select><input name="txtAssunto" maxlength="100"><textarea name="txaMensagem"></textarea><button type="button" name="btnEnviar" onclick="submeterFormulario();">Enviar</button></form></html>"#
    ));
    let url = format!(
        "https://sei.test/sei/controlador.php?acao=documento_enviar_email&id_procedimento=10&id_documento=20&infra_hash={hash}"
    );
    let tela = TelaServida {
        url: &url,
        html: &html,
        codificacao: crate::formulario_web::CodificacaoDaTela::Utf8,
    };
    let email = Email {
        de: "remetente@exemplo.gov.br",
        para: "destino@exemplo.gov.br",
        assunto: "Assunto teste",
        mensagem: "Mensagem teste",
    };
    let submissao = derivar(&instalacao, &tela, ("10", "20"), None, &email).unwrap();
    let corpo = std::str::from_utf8(submissao.corpo()).unwrap();
    assert!(
        corpo.contains("selDe=ORGAO1%2FTeste+%3Cremetente%40exemplo.gov.br%3E"),
        "{corpo}"
    );
}
