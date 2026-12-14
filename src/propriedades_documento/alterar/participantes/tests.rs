use super::*;
use crate::propriedades_documento::ler_formulario;
use crate::tela_html::HtmlServido;

#[test]
fn dado_cadastro_com_remetente_e_listas_quando_lido_entao_preenche_propriedades() {
    let html = HtmlServido::de_teste(
        r#"<form id="frmDocumentoCadastro">
        <input id="hdnIdDocumento" value="21"><input id="hdnIdProcedimento" value="10">
        <label id="lblSerieTitulo">Anexo</label>
        <input id="txtDescricao" value="Comprovante">
        <input id="txtNomeArvore" value="Anexo 1">
        <input id="txtRemetente" value="Orgao&nbsp;Externo">
        <input id="hdnIdRemetente" value="100000279">
        <select id="selInteressados" multiple="multiple"><option value="10">Pessoa  Um</option></select>
        <select id="selDestinatarios" multiple="multiple"><option value="20">Unidade A</option></select>
        <select id="selAssuntos" multiple="multiple"><option value="038">015.2 - Gestao documental</option></select>
        <textarea id="txaObservacoes"></textarea>
        <input name="rdoNivelAcesso" value="0" checked>
    </form>"#,
    );
    let lida = ler_formulario(&html, "21", "10").unwrap();
    assert_eq!(
        lida.remetente,
        Some(ItemCadastroDocumento {
            id: "100000279".to_owned(),
            rotulo: "Orgao Externo".to_owned(),
        })
    );
    assert_eq!(
        lida.interessados,
        vec![ItemCadastroDocumento {
            id: "10".to_owned(),
            rotulo: "Pessoa Um".to_owned(),
        }]
    );
    assert_eq!(
        lida.destinatarios,
        vec![ItemCadastroDocumento {
            id: "20".to_owned(),
            rotulo: "Unidade A".to_owned(),
        }]
    );
    assert_eq!(
        lida.assuntos,
        vec![ItemCadastroDocumento {
            id: "038".to_owned(),
            rotulo: "015.2 - Gestao documental".to_owned(),
        }]
    );
}

#[test]
fn dado_div_remetente_oculta_quando_verifica_edicao_entao_recusa_remetente() {
    let html = HtmlServido::de_teste(
        r#"<html><head><style>#divRemetente { display: none; }</style></head><body>
        <form id="frmDocumentoCadastro">
            <input id="hdnIdDocumento" value="21"><input id="hdnIdProcedimento" value="10">
            <input name="txtRemetente" value=""><input name="hdnIdRemetente" value="">
        </form></body></html>"#,
    );
    let dom = arvore(&html);
    let form =
        crate::propriedades_documento::alterar::cadastro_do_documento(&dom, "21", "10").unwrap();
    let err =
        verificar_remetente_editavel(crate::acao_do_sei::AcaoDoSei::DocumentoAlterar, &html, form)
            .unwrap_err();
    assert!(err.to_string().contains("RemetenteSemEdicao"), "{err}");
}

#[test]
fn aplica_remetente_e_lupa_em_cadastro_recebido() {
    let html = HtmlServido::de_teste(
        r#"<html><body>
        <form id="frmDocumentoCadastro" method="post" action="controlador.php?acao=documento_alterar_recebido&id_procedimento=10">
            <input type="hidden" name="hdnFlagDocumentoCadastro" value="1">
            <input type="hidden" id="hdnIdDocumento" name="hdnIdDocumento" value="21">
            <input type="hidden" id="hdnIdProcedimento" name="hdnIdProcedimento" value="10">
            <div id="divRemetente">
                <input type="text" name="txtRemetente" value="">
                <input type="hidden" name="hdnIdRemetente" value="">
            </div>
            <div id="divInteressados">
                <select id="selInteressados" name="selInteressados" multiple="multiple">
                    <option value="10">Pessoa&nbsp;A</option>
                </select>
                <input type="hidden" name="hdnInteressados" value="">
            </div>
        </form>
        <script>
        objAutoCompletarRemetente = new infraAjaxAutoCompletar('hdnIdRemetente','txtRemetente','controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&infra_hash=abc');
        </script></body></html>"#,
    );
    assert_eq!(
        url_autocomplete_declarada(&html, "hdnIdRemetente", "txtRemetente").as_deref(),
        Some(
            "controlador_ajax.php?acao_ajax=contato_auto_completar_contexto_RI1225&infra_hash=abc"
        )
    );
    let dom = arvore(&html);
    let form =
        crate::propriedades_documento::alterar::cadastro_do_documento(&dom, "21", "10").unwrap();
    verificar_remetente_editavel(
        crate::acao_do_sei::AcaoDoSei::DocumentoAlterarRecebido,
        &html,
        form,
    )
    .unwrap();

    let mut campos = vec![
        ("txtRemetente".to_owned(), String::new()),
        ("hdnIdRemetente".to_owned(), String::new()),
    ];
    let plano = PlanoParticipantes {
        remetente: Some(Some(ItemCadastroDocumento {
            id: "100000279".to_owned(),
            rotulo: "Orgao Externo".to_owned(),
        })),
        ..PlanoParticipantes::default()
    };
    aplicar_no_formulario(form, &mut campos, &plano);
    assert!(campos.contains(&("txtRemetente".to_owned(), "Orgao Externo".to_owned())));
    assert!(campos.contains(&("hdnIdRemetente".to_owned(), "100000279".to_owned())));
    assert!(campos.contains(&("hdnInteressados".to_owned(), "10±Pessoa\u{a0}A".to_owned())));
}
