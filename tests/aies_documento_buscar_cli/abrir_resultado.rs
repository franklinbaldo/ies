use super::*;

#[test]
fn busca_exata_reutiliza_redirecionamento_ao_abrir_ou_listar_versoes() {
    let estado = EstadoDeBusca::DocumentoExato;
    for acao in [
        vec!["--json", "documento", TERMO_EXATO, "--sem-cache"],
        vec!["--json", "documento", "listar-versoes", TERMO_EXATO],
    ] {
        let [sem_indice, com_indice] = [(false, 5), (true, 3)].map(|(indice, custo)| {
            let pasta = Pasta::nova_com_indice();
            let modo = Abertura::OfertaDocumental { indice };
            let busca = executar_requisicoes(
                &pasta,
                &["--json", "documento", "buscar", TERMO_EXATO],
                estado,
                3,
                modo,
            );
            let unica = json_da_busca(&busca, 3);
            assert_eq!(unica["resultado"], "documento_unico");
            assert_eq!(unica["documento"]["id"], "42");
            assert_eq!(unica["processo"]["id"], "7");
            assert!(unica["documento"].get("numero_sei").is_none());

            let leitura = executar_requisicoes(&pasta, &acao, estado, custo, modo);
            json_da_busca(&leitura, custo.into())
        });
        if acao.contains(&"listar-versoes") {
            assert_eq!(com_indice["numero"], TERMO_EXATO);
            assert_eq!(com_indice["processo"], "00001.000001/2026-01");
            assert_eq!(com_indice["versao_atual"], 1);
            assert_eq!(sem_indice["versoes"], com_indice["versoes"]);
        } else {
            assert_eq!(com_indice["documentos"][0]["numero"], TERMO_EXATO);
            assert_eq!(com_indice["documentos"][0]["id_documento"], "42");
            assert_eq!(
                com_indice["documentos"][0]["processo"]["nup"],
                "00001.000001/2026-01"
            );
            for campo in ["numero", "id_documento", "processo", "texto"] {
                assert_eq!(
                    sem_indice["documentos"][0][campo],
                    com_indice["documentos"][0][campo],
                );
            }
            assert!(
                com_indice["documentos"][0]["texto"]
                    .as_str()
                    .unwrap()
                    .contains("Conteúdo de teste")
            );
        }
    }
}

#[test]
fn abre_documento_da_segunda_pagina_com_a_oferta_da_busca() {
    for (indice, requisicoes) in [(false, 5), (true, 3)] {
        conferir_abertura(indice, requisicoes);
    }
}

#[test]
fn lista_primeira_pagina_continua_e_abre_documento_na_mesma_sessao() {
    for (indice, custo_da_pagina, custo_da_abertura) in [(false, 4, 5), (true, 1, 3)] {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let estado = EstadoDeBusca::Paginas;
        let termo = ["--json", "documento", "buscar", TERMO_PAGINADO];
        let primeira = executar_requisicoes(&pasta, &termo, estado, 3, modo);
        let primeira = json_da_busca(&primeira, 3);
        let args = if indice {
            assert_eq!(primeira["proxima_pagina"], 2);
            let id = primeira["continuacao"].as_str().expect("ID da busca");
            vec!["--json", "documento", "buscar", "--continuar", id]
        } else {
            [&termo[..], &["--pagina", "2"]].concat()
        };
        let segunda = executar_requisicoes(&pasta, &args, estado, custo_da_pagina, modo);
        let segunda = json_da_busca(&segunda, custo_da_pagina.into());
        abrir_resultado_da_segunda_pagina(&pasta, modo, &segunda, custo_da_abertura);
        assert_eq!(
            3 + u64::from(custo_da_pagina) + custo_da_abertura,
            if indice { 7 } else { 12 }
        );
    }
}

fn conferir_abertura(indice: bool, requisicoes: u64) {
    let pasta = Pasta::nova_com_indice();
    let modo = Abertura::OfertaDocumental { indice };
    let busca = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "documento",
            "buscar",
            TERMO_PAGINADO,
            "--pagina",
            "2",
        ],
        EstadoDeBusca::Paginas,
        4,
        modo,
    );
    let pagina = json_da_busca(&busca, 4);
    abrir_resultado_da_segunda_pagina(&pasta, modo, &pagina, requisicoes);
}

fn json_da_busca(saida: &Output, requisicoes: u64) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let pagina: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(pagina["requisicoes"], requisicoes);
    assert!(!String::from_utf8_lossy(&saida.stdout).contains("infra_hash"));
    pagina
}

fn abrir_resultado_da_segunda_pagina(
    pasta: &Pasta,
    modo: Abertura,
    pagina: &Value,
    requisicoes: u64,
) {
    let numero = pagina["documentos"][0]["numero_sei"].as_str().unwrap();
    assert_eq!(numero, "0005011");

    let abertura = executar_requisicoes(
        pasta,
        &["--json", "documento", numero, "--sem-cache"],
        EstadoDeBusca::Paginas,
        requisicoes.try_into().unwrap(),
        modo,
    );
    assert!(
        abertura.status.success(),
        "{}",
        String::from_utf8_lossy(&abertura.stderr)
    );
    let lido: Value = serde_json::from_slice(&abertura.stdout).unwrap();
    assert_eq!(lido["requisicoes"], requisicoes);
    assert_eq!(lido["documentos"][0]["numero"], numero);
    assert_eq!(lido["documentos"][0]["id_documento"], "3011");
    assert_eq!(
        lido["documentos"][0]["processo"]["nup"],
        "00002.000011/2026-00"
    );
    assert!(
        lido["documentos"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("Registro sintético")
    );
}

#[test]
fn busca_documental_reutiliza_a_oferta_para_listar_versoes() {
    let [sem_indice, com_indice] = [(false, 5), (true, 3)].map(|(indice, custo)| {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let estado = EstadoDeBusca::Paginas;
        let busca = executar_requisicoes(
            &pasta,
            &[
                "--json",
                "documento",
                "buscar",
                TERMO_PAGINADO,
                "--pagina",
                "2",
            ],
            estado,
            4,
            modo,
        );
        let pagina = json_da_busca(&busca, 4);
        let numero = pagina["documentos"][0]["numero_sei"].as_str().unwrap();
        assert_eq!(numero, "0005011");
        let lista = executar_requisicoes(
            &pasta,
            &["--json", "documento", "listar-versoes", numero],
            estado,
            custo,
            modo,
        );
        assert!(lista.status.success(), "{:?}", lista.stderr);
        let lista: Value = serde_json::from_slice(&lista.stdout).unwrap();
        assert_eq!(lista["requisicoes"], custo);
        assert_eq!(lista["numero"], numero);
        assert_eq!(lista["processo"], "00002.000011/2026-00");
        assert_eq!(lista["total"], 1);
        assert_eq!(lista["versao_atual"], 1);
        lista
    });
    assert_eq!(sem_indice["versoes"], com_indice["versoes"]);
}
