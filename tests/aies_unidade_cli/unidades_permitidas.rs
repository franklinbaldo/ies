use super::{Pasta, executar_listagem_web_na_pasta, json};

const CONTEXTO: &str = "&infra_sistema=100000100&infra_unidade_atual=007";
const ARGUMENTOS: &[&str] = &["usuario", "listar-unidades"];

fn telas(hash: &str) -> [(&'static str, String); 2] {
    let controle = format!(
        r#"<a id="lnkInfraUnidade" onclick="window.location.href='controlador.php?acao=infra_trocar_unidade{CONTEXTO}&infra_hash={hash}';">TESTE</a>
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
}

#[test]
fn cli_lista_permissoes_reusando_a_oferta_e_conferindo_a_unidade_ativa() {
    let pasta = Pasta::com_modo(0o700);
    let fria = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, telas);
    let quente = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, |hash| {
        let [_, selecao] = telas(hash);
        [selecao]
    });
    let recuperada = executar_listagem_web_na_pasta(&pasta, ARGUMENTOS, CONTEXTO, |hash| {
        let [controle, selecao] = telas(hash);
        let id_diferente = (selecao.0, selecao.1.replace("007", "7"));
        [id_diferente, controle, selecao]
    });
    for (saida, requisicoes) in [(&quente, 1), (&recuperada, 3)] {
        let mut esperado = json(&fria);
        esperado["requisicoes"] = requisicoes.into();
        assert_eq!(json(saida), esperado);
    }
    let resultado = json(&fria);
    assert_eq!(resultado["requisicoes"], 2);
    assert_eq!(resultado["ativa"]["id_unidade"], "007");
    assert_eq!(resultado["unidades"][1]["id_unidade"], "008");
    assert_eq!(resultado["unidades"][1]["descricao"], "Segunda unidade");
}
