use super::{controle_com_link, executar_listagem_web, json};

#[test]
fn cli_real_consulta_grupo_de_contatos_em_tres_gets() {
    let contexto = "&infra_sistema=10&infra_unidade_atual=20";
    let saida = executar_listagem_web(
        &["grupo-contato", "obter", "GESTÃO & CADASTRO"],
        contexto,
        |hash| {
            let contexto = contexto.replace('&', "&amp;");
            let menu = format!("grupo_contato_listar{contexto}");
            let consulta = format!(
                "controlador.php?acao=grupo_contato_consultar&amp;id_grupo_contato=007{contexto}&amp;infra_hash={hash}"
            );
            let lista = format!(
                r#"
                <a id="lnkInfraUnidade">TESTE</a>
                <div id="divInfraBarraLocalizacao">Grupos de Contatos</div>
                <form id="frmGrupoContatoLista" action="controlador.php?acao={menu}&amp;infra_hash={hash}">
                  <input type="hidden" id="hdnInfraNroItens" value="1">
                  <div id="divInfraAreaTabela">
                    <table summary="Tabela de Grupos de Contatos.">
                      <caption>Lista de Grupos de Contatos (1 registro):</caption>
                      <tr><th></th><th>Nome</th><th>Ações</th></tr>
                      <tr><td><input type="checkbox" value="007"></td><td>Gestão &amp; Cadastro</td>
                        <td><a href="{consulta}">Consultar</a></td></tr>
                    </table>
                  </div>
                </form>"#
            );
            let detalhe = r#"
                <div id="divInfraBarraLocalizacao">Consultar Grupo de Contatos</div>
                <form id="frmGrupoContatoCadastro">
                  <input type="hidden" name="hdnIdGrupoContato" value="007">
                  <input type="text" name="txtNome" value="Gestão &amp; Cadastro">
                  <textarea name="txaDescricao">Responsáveis</textarea>
                  <select multiple name="selContatos">
                    <option value="010">Equipe A</option>
                    <option value="020">Equipe B &amp; C</option>
                  </select>
                </form>"#;
            [
                ("procedimento_controlar", controle_com_link(&menu, hash)),
                ("grupo_contato_listar", lista),
                ("grupo_contato_consultar", detalhe.into()),
            ]
        },
    );
    assert_eq!(
        json(&saida),
        serde_json::json!({
            "id": "007",
            "nome": "Gestão & Cadastro",
            "descricao": "Responsáveis",
            "contatos": [
                {"id": "010", "nome": "Equipe A"},
                {"id": "020", "nome": "Equipe B & C"}
            ]
        })
    );
}
