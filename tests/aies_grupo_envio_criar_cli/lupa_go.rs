use super::{bancada::executar_lupa_go, json};

#[test]
fn lupa_go_pagina_antes_de_gravar_indice_e_pesquisa_sem_http() {
    let ((refresh, pesquisa), pedidos, estado) = executar_lupa_go(|cli, _| {
        let refresh = cli.executar_lupa(&["--json", "unidade", "listar", "--atualizar"]);
        let pesquisa = cli.executar_lupa(&["--json", "unidade", "pesquisar", "sao/cde"]);
        (refresh, pesquisa)
    });
    let refresh = json(&refresh);
    let pesquisa = json(&pesquisa);
    assert_eq!(refresh["origem"], "sei");
    assert_eq!(refresh["persistida_no_indice"], true);
    assert_eq!(refresh["total"], 51);
    let unidades = refresh["unidades"].as_array().unwrap();
    assert_eq!(unidades.len(), 51);
    for (posicao, unidade) in unidades.iter().enumerate() {
        assert_eq!(unidade["id"], format!("{:03}", posicao + 1));
    }
    assert_eq!(pesquisa["origem"], "indice");
    assert_eq!(pesquisa["requisicoes"], 0);
    assert_eq!(pesquisa["unidades"].as_array().unwrap(), &unidades[50..]);
    assert_eq!(pesquisa["unidades"][0]["sigla"], "SÃO/CDE");
    assert_eq!(estado.catalogo, (vec![], vec![], 1));
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_cadastrar",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
        ]
    );
}
