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

#[test]
fn catalogos_relogam_com_cache_frio_e_com_login_http_200_no_cache_quente() {
    let assunto = ["--json", "--unidade", "TESTE", "assunto", "buscar", "930.a"];
    let contato = [
        "--json",
        "--unidade",
        "TESTE",
        "contato",
        "buscar",
        "Contato documental",
    ];

    for (args, estado, esperado) in [
        (
            assunto.as_slice(),
            EstadoDeBusca::CatalogoAssunto(avancada::PEN3_ASSUNTO),
            "054",
        ),
        (
            contato.as_slice(),
            EstadoDeBusca::PaginasComContatoDocumental,
            "007",
        ),
    ] {
        // Cache frio: a primeira requisição encontra a tela de login no GET
        // do Controle; o relogin fornece esse Controle e a leitura recomeça.
        for sem_indice in [false, true] {
            let pasta = Pasta::nova_com_indice();
            let (saida, trilha) = comando_com_relogin(&pasta, args, estado, sem_indice);
            assert!(
                saida.status.success(),
                "{}; trilha={trilha:?}",
                String::from_utf8_lossy(&saida.stderr)
            );
            let resultado: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(resultado["unidade"], "TESTE");
            assert_eq!(resultado["relogin"], true);
            assert_eq!(resultado["requisicoes"], 7);
            assert_eq!(resultado["sugestoes"][0]["id"], esperado);
            assert_eq!(trilha.pedidos_por_etapa, [1, 4, 2]);
            assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
            assert!(!trilha.a_pos_login);
        }

        // Aquece a oferta na sessão A. O comando seguinte a consulta com a
        // sessão vencida; o HTTP 200 com formulário de login é a resposta
        // sintética já coberta pelo teste unitário do leitor do autocomplete.
        let pasta = Pasta::nova_com_indice();
        let aquecimento = executar_requisicoes(
            &pasta,
            args,
            estado,
            3,
            Abertura::Catalogo {
                indice: true,
                quente: false,
            },
        );
        assert!(
            aquecimento.status.success(),
            "{}",
            String::from_utf8_lossy(&aquecimento.stderr)
        );
        let (saida, trilha) = comando_com_relogin(&pasta, args, estado, false);
        assert!(
            saida.status.success(),
            "{}; trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let resultado: Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(resultado["unidade"], "TESTE");
        assert_eq!(resultado["relogin"], true);
        assert_eq!(resultado["requisicoes"], 7);
        assert_eq!(resultado["sugestoes"][0]["id"], esperado);
        assert_eq!(trilha.pedidos_por_etapa, [1, 4, 2]);
        assert!(trilha.relogin_completado && trilha.unidade_b_conferida);
        assert!(!trilha.a_pos_login);
        assert_eq!(
            trilha.acoes.first().map(String::as_str),
            Some(if args[3] == "assunto" {
                "assunto_auto_completar_RI1223"
            } else {
                "contato_auto_completar_pesquisa"
            })
        );
    }
}
