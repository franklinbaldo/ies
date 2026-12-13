use super::*;
use crate::arvore_processo::tests_tela::instalacao;
use crate::pagina_do_controle::codificacao_da_tela;
use crate::tela_html::HtmlServido;

#[test]
fn documento_alterar_recebido_deriva_numero_e_confere_retorno() {
    let inst = instalacao();
    let url = "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_alterar_recebido&acao_origem=arvore_visualizar&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let html = HtmlServido::de_teste(
        r#"<html><body>
        <button id="btnSalvar" type="button" onclick="confirmarDados()"></button>
        <form id="frmDocumentoCadastro" method="post" action="controlador.php?acao=documento_alterar_recebido&amp;acao_origem=documento_alterar_recebido&amp;id_procedimento=10&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef">
            <input type="hidden" id="hdnFlagDocumentoCadastro" name="hdnFlagDocumentoCadastro" value="1">
            <input type="hidden" id="hdnIdDocumento" name="hdnIdDocumento" value="21">
            <input type="hidden" id="hdnIdProcedimento" name="hdnIdProcedimento" value="10">
            <input type="text" id="txtDescricao" name="txtDescricao" maxlength="250" value="Antiga">
            <input type="text" id="txtNumero" name="txtNumero" maxlength="50" value="">
            <input type="text" id="txtNomeArvore" name="txtNomeArvore" maxlength="50" value="">
            <textarea id="txaObservacoes" name="txaObservacoes"></textarea>
            <input type="radio" name="rdoNivelAcesso" value="0" checked>
        </form></body></html>"#,
    );
    let tela = TelaServida {
        url,
        html: &html,
        codificacao: codificacao_da_tela("text/html; charset=utf-8").unwrap(),
    };
    let alvos = edicao::Alvos {
        pedido: edicao::validar_pedido(None, Some("EXT-42/2026"), None, None, None, None).unwrap(),
        id_hipotese_resolvida: None,
        nivel_pedido_texto: None,
    };
    let post = derivar_alvos(
        AcaoDoSei::DocumentoAlterarRecebido,
        &inst,
        &tela,
        ("10", "21"),
        None,
        &alvos,
    )
    .unwrap();
    assert!(post.url().contains("acao=documento_alterar_recebido&"));
    let pares: Vec<_> = form_urlencoded::parse(post.corpo()).collect();
    assert!(
        pares
            .iter()
            .any(|(k, v)| k == "txtNumero" && v == "EXT-42/2026")
    );
    assert!(pares.iter().any(|(k, v)| k == FLAG && v == "2"));
    let loc_ok = "controlador.php?acao=arvore_visualizar&acao_origem=documento_alterar_recebido&id_procedimento=10&id_documento=21&atualizar_arvore=1&infra_hash=fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
    assert!(
        retorno_confere_acao(
            AcaoDoSei::DocumentoAlterarRecebido,
            &inst,
            ("10", "21"),
            post.url(),
            Some(loc_ok)
        )
        .is_ok()
    );
    let loc_outro = "controlador.php?acao=arvore_visualizar&acao_origem=documento_alterar&id_procedimento=10&id_documento=21&atualizar_arvore=1&infra_hash=fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";
    assert!(
        retorno_confere_acao(
            AcaoDoSei::DocumentoAlterarRecebido,
            &inst,
            ("10", "21"),
            post.url(),
            Some(loc_outro)
        )
        .is_err()
    );
}

#[test]
fn txt_numero_readonly_recusa_antes_do_post() {
    let inst = instalacao();
    let url = "https://sei.exemplo.gov.br/sei/controlador.php?acao=documento_alterar&id_procedimento=10&id_documento=21&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let html = HtmlServido::de_teste(
        r#"<html><body>
        <button id="btnSalvar" type="button" onclick="confirmarDados()"></button>
        <form id="frmDocumentoCadastro" method="post" action="controlador.php?acao=documento_alterar&amp;acao_origem=documento_alterar&amp;id_procedimento=10&amp;infra_sistema=100000100&amp;infra_unidade_atual=110000001&amp;infra_hash=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef">
            <input type="hidden" id="hdnFlagDocumentoCadastro" name="hdnFlagDocumentoCadastro" value="1">
            <input type="hidden" id="hdnIdDocumento" name="hdnIdDocumento" value="21">
            <input type="hidden" id="hdnIdProcedimento" name="hdnIdProcedimento" value="10">
            <input type="text" id="txtDescricao" name="txtDescricao" maxlength="250" value="Antiga">
            <input type="text" id="txtNumero" name="txtNumero" maxlength="50" value="97" readonly>
        </form></body></html>"#,
    );
    let tela = TelaServida {
        url,
        html: &html,
        codificacao: codificacao_da_tela("text/html; charset=utf-8").unwrap(),
    };
    let alvos = edicao::Alvos {
        pedido: edicao::validar_pedido(None, Some("98"), None, None, None, None).unwrap(),
        id_hipotese_resolvida: None,
        nivel_pedido_texto: None,
    };
    let erro = derivar_alvos(
        AcaoDoSei::DocumentoAlterar,
        &inst,
        &tela,
        ("10", "21"),
        None,
        &alvos,
    )
    .unwrap_err();
    assert!(erro.to_string().contains("NumeroSemEdicao"), "{erro}");
}
