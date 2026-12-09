use super::*;

#[test]
fn aceita_zero_com_area_vazia_e_formulario_da_unidade() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let hash = "a".repeat(64);
    let pagina = |total: usize, area: &str| {
        HtmlServido::de_teste(&format!(
            "<a id='lnkInfraUnidade'>TESTE</a>
             <form id='frmLixeiraLista' action='controlador.php?acao=lixeira_listar&amp;infra_sistema=5&amp;infra_unidade_atual=7&amp;infra_hash={hash}'>
             <input type='hidden' id='hdnInfraNroItens' value='{total}'>
             {area}</form>"
        ))
    };
    let area = "<div id='divInfraAreaTabela'></div>";
    let vazia = pagina(0, area);
    assert!(ler(&instalacao, &vazia, "7", "TESTE").unwrap().is_empty());
    assert!(ler(&instalacao, &vazia, "8", "TESTE").is_err());
    assert!(ler(&instalacao, &vazia, "7", "OUTRA").is_err());

    for incompleta in [
        pagina(1, area),
        pagina(0, ""),
        pagina(0, "<div id='divInfraAreaTabela'><p>Incompleta</p></div>"),
        pagina(0, &format!("{area}{area}")),
    ] {
        assert!(ler(&instalacao, &incompleta, "7", "TESTE").is_err());
    }
}
