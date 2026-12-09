use super::*;

#[test]
fn cli_lista_pesquisas_salvas_reusa_link_da_unidade_em_dois_gets() {
    let pasta = Pasta::com_modo(0o700);
    let argumentos = &["usuario", "listar-pesquisas-salvas"];
    let fria = executar_listagem_web(argumentos, CONTEXTO, |hash| {
        let [pesquisa, seletor] = telas(hash);
        [
            ("procedimento_controlar", controle(hash)),
            pesquisa,
            seletor,
        ]
    });
    let atual = executar_listagem_web_na_pasta(&pasta, &["unidade", "atual"], CONTEXTO, |hash| {
        [("procedimento_controlar", controle(hash))]
    });
    let quente = executar_listagem_web_na_pasta(&pasta, argumentos, CONTEXTO, telas);
    assert_eq!(json(&atual)["unidade_exibida"], "TESTE");
    assert_eq!(json(&fria)["requisicoes"], 3);
    assert_eq!(json(&quente)["requisicoes"], 2);
    let mut esperada = json(&fria);
    esperada["requisicoes"] = serde_json::json!(2);
    assert_eq!(json(&quente), esperada);
    assert_eq!(
        esperada["pesquisas"],
        serde_json::json!([{"id":"0042","nome":"Minha pesquisa"}])
    );
}

const CONTEXTO: &str = "&infra_sistema=100&infra_unidade_atual=007";

fn controle(hash: &str) -> String {
    controle_com_link("protocolo_pesquisar", hash).replace(
        &format!("acao=protocolo_pesquisar&infra_hash={hash}"),
        &format!("acao=protocolo_pesquisar{CONTEXTO}&infra_hash={hash}"),
    )
}

fn telas(hash: &str) -> [(&'static str, String); 2] {
    let modal = format!("controlador.php?acao=pesquisa_selecionar{CONTEXTO}&infra_hash={hash}");
    let pesquisa = format!(
        r#"<a id="lnkInfraUnidade">TESTE</a><form id="frmPesquisaProtocolo">
           <button type="button" onclick="infraAbrirJanelaModal('{modal}&tipo_selecao=1',700,550)">Pesquisar</button>
           </form>"#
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
        ("protocolo_pesquisar", pesquisa),
        ("pesquisa_selecionar", tabela),
    ]
}
