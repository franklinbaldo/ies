use super::{controle_com_link, executar_listagem_web, json};

#[test]
fn cli_real_le_grupos_de_email_da_unidade_em_dois_gets() {
    let saida = executar_listagem_web(&["unidade", "listar-grupos-email"], "", |hash| {
        [
            (
                "procedimento_controlar",
                controle_com_link("grupo_email_listar", hash),
            ),
            (
                "grupo_email_listar",
                r#"
                <form id="frmGrupoEmailLista">
                  <table summary="Tabela de Grupos de E-mail.">
                    <caption>Lista de Grupos de E-mail. (1 registro):</caption>
                    <tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>
                    <tr><td><input type="checkbox" value="007"></td><td>Grupo A</td>
                      <td>Envios internos</td><td></td></tr>
                  </table>
                </form>"#
                    .into(),
            ),
        ]
    });
    assert_eq!(
        json(&saida),
        serde_json::json!({
            "unidade": "TESTE",
            "requisicoes": 2,
            "total_declarado": 1,
            "itens": [{"id": "007", "nome": "Grupo A", "descricao": "Envios internos"}]
        })
    );
}

#[test]
fn cli_real_consulta_detalhes_do_grupo_por_nome_em_tres_gets() {
    let saida = executar_listagem_web(&["grupo-email", "obter", "  JURÍDICO  "], "", |hash| {
        let lista = format!(
            r#"
            <form id="frmGrupoEmailLista">
              <table summary="Tabela de Grupos de E-mail.">
                <caption>Lista de Grupos de E-mail. (1 registro):</caption>
                <tr><th></th><th>Nome</th><th>Descrição</th><th>Ações</th></tr>
                <tr><td><input type="checkbox" value="007"></td><td>Jurídico</td>
                  <td>Equipe</td><td><a href="controlador.php?acao=grupo_email_consultar&amp;id_grupo_email=007&amp;infra_hash={hash}">Consultar</a></td></tr>
              </table>
            </form>"#
        );
        let detalhes = r#"
            <div id="divInfraBarraLocalizacao">Consultar Grupo de E-mail</div>
            <form id="frmGrupoCadastro">
              <input type="hidden" name="hdnIdGrupoEmail" value="007">
              <input type="text" name="txtNome" value="Jurídico">
              <textarea name="txaDescricao">Equipe</textarea>
              <input type="hidden" name="hdnEnderecosEletronicos"
                value="101±equipe@example.test±Plantão¥102±apoio@example.test±">
            </form>"#;
        [
            (
                "procedimento_controlar",
                controle_com_link("grupo_email_listar", hash),
            ),
            ("grupo_email_listar", lista),
            ("grupo_email_consultar", detalhes.into()),
        ]
    });
    assert_eq!(
        json(&saida),
        serde_json::json!({
            "id": "007",
            "nome": "Jurídico",
            "descricao": "Equipe",
            "emails": [
                {"id": "101", "email": "equipe@example.test", "descricao": "Plantão"},
                {"id": "102", "email": "apoio@example.test", "descricao": ""}
            ]
        })
    );
}
