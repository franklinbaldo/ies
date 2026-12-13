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

#[test]
fn aceita_legenda_com_faixa_paginada_e_recusa_divergencia() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let hash = "a".repeat(64);
    let html_com_legenda = |nro_itens: usize, caption: &str| {
        HtmlServido::de_teste(&format!(
            "<a id='lnkInfraUnidade'>TESTE</a>
             <form id='frmLixeiraLista' action='controlador.php?acao=lixeira_listar&amp;infra_sistema=5&amp;infra_unidade_atual=7&amp;infra_hash={hash}'>
             <input type='hidden' id='hdnInfraNroItens' value='{nro_itens}'>
             <table>
               <caption>{caption}</caption>
               <tr><th></th><th>Data</th><th>Operação</th><th>Processo</th><th>Documento</th><th>Identificação</th><th>Unidade</th><th>Ações</th></tr>
               <tr><td></td><td>13/12/2026</td><td>Exclusão</td><td>00001/2026-00</td><td>0001</td><td>Despacho</td><td>TESTE</td><td></td></tr>
               <tr><td></td><td>13/12/2026</td><td>Exclusão</td><td>00002/2026-00</td><td>0002</td><td>Ofício</td><td>TESTE</td><td></td></tr>
             </table>
             </form>"
        ))
    };
    let (legenda, itens) = ler_pagina_lixeira(
        &instalacao,
        &html_com_legenda(2, "Lista de Lixeira (3 registros - 1 a 2):"),
        "7",
        "TESTE",
    )
    .unwrap();
    assert_eq!(legenda.total, 3);
    assert_eq!(
        legenda.faixa,
        Some(crate::legenda::Faixa { inicio: 1, fim: 2 })
    );
    assert_eq!(itens.len(), 2);

    assert!(
        ler_pagina_lixeira(
            &instalacao,
            &html_com_legenda(3, "Lista de Lixeira (3 registros - 1 a 2):"),
            "7",
            "TESTE",
        )
        .is_err()
    );
    assert!(
        ler_pagina_lixeira(
            &instalacao,
            &html_com_legenda(2, "Lista de Lixeira (3 registros - 1 a 3):"),
            "7",
            "TESTE",
        )
        .is_err()
    );
}
