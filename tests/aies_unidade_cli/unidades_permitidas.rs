use super::*;

#[test]
fn cli_lista_permissoes_da_sessao_sem_trocar_unidade() {
    let contexto = "&infra_sistema=100000100&infra_unidade_atual=007";
    let saida = executar_listagem_web(&["usuario", "listar-unidades"], contexto, |hash| {
        let controle = format!(
            r#"<a id="lnkInfraUnidade" onclick="window.location.href='controlador.php?acao=infra_trocar_unidade{contexto}&infra_hash={hash}';">TESTE</a>
            <input id="hdnTipoVisualizacao" value="R">
            <table id="tblProcessosRecebidos"><caption>0 registros:</caption></table>
            <table id="tblProcessosGerados"><caption>0 registros:</caption></table>"#
        );
        let tela = r#"
            <script>function selecionarUnidade(idUnidade){
                var frm = document.getElementById('frmInfraSelecaoUnidade');
                input.name = 'selInfraUnidades';
                input.value = idUnidade;
                frm.appendChild(input);
                frm.submit();
            }</script>
            <form id="frmInfraSelecaoUnidade">
              <input id="txtInfraSiglaUnidade" value="">
              <input id="txtInfraDescricaoUnidade" value="">
              <select id="selInfraOrgaoUnidade"><option value="">Todos</option></select>
              <table class="infraTable" summary="Tabela de Unidades com Permissão.">
                <caption>Lista de Unidades com Permissão (2 registros):</caption>
                <tr><th></th><th>Sigla</th><th>Descrição</th><th>Órgão</th></tr>
                <tr><td><input checked type="radio" name="chkInfraItem" title="TESTE" value="007" onclick="infraSelecionarItens(this,'Infra'); selecionarUnidade(007)"></td><td>TESTE</td><td>Unidade de teste</td><td>ORG</td></tr>
                <tr><td><input type="radio" name="chkInfraItem" title="SEG" value="008" onclick="infraSelecionarItens(this,'Infra'); selecionarUnidade(008)"></td><td>SEG</td><td>Segunda unidade</td><td>ORG</td></tr>
              </table>
            </form>
        "#;
        [
            ("procedimento_controlar", controle),
            ("infra_trocar_unidade", tela.to_owned()),
        ]
    });
    let resultado = json(&saida);
    assert_eq!(resultado["requisicoes"], 2);
    assert_eq!(resultado["ativa"]["id_unidade"], "007");
    assert_eq!(resultado["unidades"][1]["id_unidade"], "008");
    assert_eq!(resultado["unidades"][1]["descricao"], "Segunda unidade");
}
