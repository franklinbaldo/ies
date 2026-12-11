use super::*;

#[test]
fn continuacao_de_busca_reloga_com_nova_geracao_sem_enviar_oferta_antiga() {
    let pasta = Pasta::nova_com_indice();
    let primeira = executar_requisicoes(
        &pasta,
        &["--json", "documento", "buscar", TERMO_PAGINADO],
        EstadoDeBusca::Paginas,
        3,
        Abertura::DoControle,
    );
    assert!(
        primeira.status.success(),
        "{}",
        String::from_utf8_lossy(&primeira.stderr)
    );
    let primeira: Value = serde_json::from_slice(&primeira.stdout).unwrap();
    let token = primeira["continuacao"].as_str().expect("ID da busca");
    assert_eq!(primeira["proxima_pagina"], 2);

    // A sessão expira. O login emite COOKIE_B, mudando a geração da sessão
    // que guardou a oferta de paginação da primeira resposta.
    let (saida, trilha) = comando_com_relogin(
        &pasta,
        &["--json", "documento", "buscar", "--continuar", token],
        EstadoDeBusca::Paginas,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; trilha={trilha:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let retomada: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(retomada["termo"], TERMO_PAGINADO);
    assert_eq!(retomada["faixa_observada"]["inicio"], 11);
    assert_eq!(retomada["documentos"][0]["numero_sei"], "0005011");
    assert_eq!(retomada["continuacao"], token);
    assert_eq!(retomada["proxima_pagina"], 3);
    assert_eq!(retomada["relogin"], true, "trilha={trilha:?}");

    // A oferta antiga teria sido um único POST após o Controle do relogin.
    // Três pedidos comprovam a navegação integral sob a nova sessão: tela,
    // pesquisa com os critérios guardados e paginação para a página 2.
    assert_eq!(trilha.pedidos_por_etapa, [2, 4, 3], "trilha={trilha:?}");
    assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
    assert_eq!(trilha.cookies_apos_login.first(), Some(&'A'));
    assert_eq!(
        trilha.cookies_apos_login.get(6..),
        Some(&['B', 'B', 'B'][..])
    );
    assert_eq!(retomada["requisicoes"], trilha.acoes.len());
}
