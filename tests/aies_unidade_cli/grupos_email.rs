use super::{controle_com_link, executar_listagem_web, json};

#[test]
fn cli_real_le_grupos_de_email_da_unidade_em_dois_gets() {
    let saida = executar_listagem_web("listar-grupos-email", |hash| {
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
            "total_declarado": 1,
            "itens": [{"id": "007", "nome": "Grupo A", "descricao": "Envios internos"}]
        })
    );
}
