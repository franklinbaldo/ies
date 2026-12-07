use super::*;

#[test]
fn cli_lista_pesquisas_salvas_em_tres_gets() {
    let contexto = "&infra_sistema=100&infra_unidade_atual=007";
    let saida = executar_catalogo_web(&["usuario", "listar-pesquisas-salvas"], contexto, |hash| {
        let controle = controle_com_link("protocolo_pesquisar", hash).replace(
            &format!("acao=protocolo_pesquisar&infra_hash={hash}"),
            &format!("acao=protocolo_pesquisar{contexto}&infra_hash={hash}"),
        );
        let modal = format!("controlador.php?acao=pesquisa_selecionar{contexto}&infra_hash={hash}");
        let botao = format!(
            r#"<button type="button" onclick="infraAbrirJanelaModal('{modal}&tipo_selecao=1',700,550)">Pesquisar</button>"#
        );
        let tabela = format!(
            r#"<h1 id="divInfraBarraLocalizacao">Selecionar Pesquisa</h1>
               <form id="frmPesquisaLista" method="post" action="{modal}">
               <input type="hidden" id="hdnInfraNroItens" value="1">
               <div id="divInfraAreaTabela"><table summary="Tabela de Pesquisas.">
               <caption>Lista de Pesquisas (1 registro):</caption>
               <tr><th></th><th>Nome</th><th>Ações</th></tr>
               <tr><td><input type="radio" name="chkInfraItem" value="0042"></td><td>Minha pesquisa</td><td></td></tr>
               </table></div></form>"#
        );
        [
            ("procedimento_controlar", controle),
            ("protocolo_pesquisar", botao),
            ("pesquisa_selecionar", tabela),
        ]
    });
    assert_eq!(
        json(&saida),
        serde_json::json!({
            "unidade": "TESTE",
            "requisicoes": 3,
            "total_declarado": 1,
            "pesquisas": [{"id":"0042","nome":"Minha pesquisa"}]
        })
    );
}
