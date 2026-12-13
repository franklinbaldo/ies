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

#[test]
fn destinos_na_primeira_pagina_reusam_o_resultado_ja_publicado() {
    let ((fria, quente), pedidos, estado) = executar_lupa_go(|cli, _| {
        let args = ["--json", "unidade", "listar-destinos"];
        (cli.executar_lupa(&args), cli.executar_lupa(&args))
    });
    let mut fria = json(&fria);
    let mut quente = json(&quente);
    assert_eq!(fria["requisicoes"], 4);
    assert_eq!(quente["requisicoes"], 1);
    assert_eq!(quente["total"], 51);
    fria.as_object_mut().unwrap().remove("requisicoes");
    quente.as_object_mut().unwrap().remove("requisicoes");
    assert_eq!(fria, quente);
    assert_eq!(estado.catalogo, (vec![], vec![], 1));
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_cadastrar",
            "GET unidade_selecionar_envio_processo",
            "GET unidade_selecionar_envio_processo",
        ]
    );
}

#[test]
fn destinos_filtrados_e_paginados_na_cli_preservam_a_bancada() {
    let ((segunda, filtrada, vazia), pedidos, estado) = executar_lupa_go(|cli, _| {
        let segunda = cli.executar_lupa(&["--json", "unidade", "listar-destinos", "--pagina", "2"]);
        let filtrada = cli.executar_lupa(&[
            "--json",
            "unidade",
            "listar-destinos",
            "--orgao",
            "Orgao teste",
            "--sigla",
            "são/cde",
            "--descricao",
            "unidade 51",
        ]);
        let vazia = cli.executar_lupa(&[
            "--json",
            "unidade",
            "listar-destinos",
            "--sigla",
            "INEXISTENTE",
        ]);
        (segunda, filtrada, vazia)
    });
    let segunda = json(&segunda);
    assert_eq!(
        (segunda["pagina"].as_u64(), segunda["paginas"].as_u64()),
        (Some(2), Some(2))
    );
    assert_eq!(segunda["total"], 51);
    assert_eq!(segunda["itens"][0]["id"], "051");
    let filtrada = json(&filtrada);
    assert_eq!(filtrada["total"], 1);
    assert_eq!(filtrada["itens"][0]["id"], "051");
    assert_eq!(filtrada["orgaos"][0], "Órgão teste");
    let vazia = json(&vazia);
    assert_eq!(vazia["total"], 0);
    assert!(vazia["itens"].as_array().unwrap().is_empty());
    let fluxo = [
        "GET procedimento_controlar",
        "GET grupo_unidade_listar",
        "GET grupo_unidade_cadastrar",
        "GET unidade_selecionar_envio_processo",
        "POST unidade_selecionar_envio_processo",
    ];
    assert_eq!(segunda["requisicoes"], 5);
    assert_eq!(filtrada["requisicoes"], 2);
    assert_eq!(vazia["requisicoes"], 2);
    assert_eq!(pedidos.len(), 9);
    assert_eq!(pedidos[..5], fluxo);
    assert_eq!(
        pedidos[5..],
        [
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
        ]
    );
    assert_eq!(estado.catalogo, (vec![], vec![], 1));
}

#[test]
fn destinos_todas_percorre_paginas_e_omite_pagina_atual() {
    let ((todas_fria, todas_quente, filtrada), pedidos, _estado) = executar_lupa_go(|cli, _| {
        let todas_fria = cli.executar_lupa(&["--json", "unidade", "listar-destinos", "--todas"]);
        let todas_quente = cli.executar_lupa(&["--json", "unidade", "listar-destinos", "--todas"]);
        let filtrada = cli.executar_lupa(&[
            "--json",
            "unidade",
            "listar-destinos",
            "--todas",
            "--sigla",
            "são/cde",
        ]);
        (todas_fria, todas_quente, filtrada)
    });
    let fria = json(&todas_fria);
    let quente = json(&todas_quente);
    let filtrada = json(&filtrada);
    assert_eq!(fria["total"], 51);
    assert_eq!(fria["paginas"], 2);
    assert!(fria.get("pagina").is_none());
    assert_eq!(fria["requisicoes"], 5);
    assert_eq!(fria["itens"].as_array().unwrap().len(), 51);
    assert_eq!(quente["requisicoes"], 2);
    assert_eq!(quente["itens"], fria["itens"]);
    assert_eq!(filtrada["total"], 1);
    assert_eq!(filtrada["paginas"], 1);
    assert_eq!(filtrada["itens"].as_array().unwrap().len(), 1);
    assert_eq!(filtrada["itens"][0]["id"], "051");
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_cadastrar",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
        ]
    );
}
