use super::*;

#[path = "relogin_entre_comandos.rs"]
mod relogin_entre_comandos;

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
fn busca_exata_reutiliza_oferta_para_ler_versao_historica_com_foto() {
    use sha2::Digest as _;
    use std::os::unix::fs::PermissionsExt as _;

    for (indice, custo_leitura, total) in [(false, 6, 9), (true, 4, 7)] {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let estado = EstadoDeBusca::DocumentoExato;
        let busca = executar_requisicoes(
            &pasta,
            &["--json", "documento", "buscar", TERMO_EXATO],
            estado,
            3,
            modo,
        );
        let busca = json_da_busca(&busca, 3);
        assert_eq!(busca["resultado"], "documento_unico");
        assert_eq!(busca["documento"]["id"], "42");
        assert_eq!(busca["processo"]["id"], "7");

        let destino = pasta.0.join("saida");
        fs::create_dir(&destino).unwrap();
        fs::set_permissions(&destino, fs::Permissions::from_mode(0o700)).unwrap();
        let argumentos = [
            "--json",
            "documento",
            TERMO_EXATO,
            "--versao",
            "1",
            "--saida",
            destino.to_str().unwrap(),
            "--sem-cache",
        ];
        let leitura = executar_requisicoes(&pasta, &argumentos, estado, custo_leitura, modo);
        assert!(
            leitura.status.success(),
            "{}",
            String::from_utf8_lossy(&leitura.stderr)
        );
        let leitura: Value = serde_json::from_slice(&leitura.stdout).unwrap();
        let documento = &leitura["documentos"][0];
        assert_eq!(documento["numero"], TERMO_EXATO);
        assert_eq!(documento["id_documento"], "42");
        assert_eq!(documento["processo"]["nup"], "00001.000001/2026-01");
        assert_eq!(
            documento["resolvido_por"],
            if indice {
                "indice_trabalhar"
            } else {
                "pesquisa_rapida"
            }
        );
        assert_eq!(documento["versao"], 1);
        assert_eq!(documento["versao_atual"], 1);
        assert_eq!(leitura["requisicoes"], custo_leitura);
        assert_eq!(3 + leitura["requisicoes"].as_u64().unwrap(), total);
        assert_eq!(documento["arquivo"]["nome"], "0011519.v1.html");
        assert_eq!(documento["arquivo"]["gravado"], true);

        let foto = destino.join("0011519.v1.html");
        let bytes = fs::read(&foto).unwrap();
        assert!(
            String::from_utf8_lossy(&bytes).contains("Conteúdo de teste"),
            "a foto não contém a versão histórica pedida"
        );
        assert_eq!(
            fs::metadata(&foto).unwrap().permissions().mode() & 0o777,
            0o600,
            "a foto histórica deve ser privada"
        );
        assert_eq!(documento["arquivo"]["bytes"], bytes.len() as u64);
        let sha = hex::encode(sha2::Sha256::digest(&bytes));
        assert_eq!(documento["arquivo"]["sha256"], sha);
    }
}

#[test]
fn busca_exata_reutiliza_oferta_com_unidade_explicita_para_versao_historica() {
    use sha2::Digest as _;
    use std::os::unix::fs::PermissionsExt as _;

    for (indice, custo_leitura, total) in [(false, 6, 9), (true, 4, 7)] {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let estado = EstadoDeBusca::DocumentoExato;
        let busca = executar_requisicoes(
            &pasta,
            &["--json", "documento", "buscar", TERMO_EXATO],
            estado,
            3,
            modo,
        );
        let busca = json_da_busca(&busca, 3);
        assert_eq!(busca["resultado"], "documento_unico");
        assert_eq!(busca["documento"]["id"], "42");
        assert_eq!(busca["processo"]["id"], "7");

        let destino = pasta.0.join("saida");
        fs::create_dir(&destino).unwrap();
        fs::set_permissions(&destino, fs::Permissions::from_mode(0o700)).unwrap();
        let argumentos = [
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            TERMO_EXATO,
            "--versao",
            "1",
            "--saida",
            destino.to_str().unwrap(),
            "--sem-cache",
        ];
        let leitura = executar_requisicoes(&pasta, &argumentos, estado, custo_leitura, modo);
        assert!(
            leitura.status.success(),
            "{}",
            String::from_utf8_lossy(&leitura.stderr)
        );
        let leitura: Value = serde_json::from_slice(&leitura.stdout).unwrap();
        let documento = &leitura["documentos"][0];
        assert_eq!(documento["numero"], TERMO_EXATO);
        assert_eq!(documento["id_documento"], "42");
        assert_eq!(documento["processo"]["nup"], "00001.000001/2026-01");
        assert_eq!(
            documento["resolvido_por"],
            if indice {
                "indice_trabalhar"
            } else {
                "pesquisa_rapida"
            }
        );
        assert_eq!(documento["versao"], 1);
        assert_eq!(documento["versao_atual"], 1);
        assert_eq!(leitura["requisicoes"], custo_leitura);
        assert_eq!(3 + leitura["requisicoes"].as_u64().unwrap(), total);
        assert_eq!(documento["arquivo"]["nome"], "0011519.v1.html");
        assert_eq!(documento["arquivo"]["gravado"], true);

        let foto = destino.join("0011519.v1.html");
        let bytes = fs::read(&foto).unwrap();
        assert!(String::from_utf8_lossy(&bytes).contains("Conteúdo de teste"));
        assert_eq!(
            fs::metadata(&foto).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(documento["arquivo"]["bytes"], bytes.len() as u64);
        assert_eq!(
            documento["arquivo"]["sha256"],
            hex::encode(sha2::Sha256::digest(&bytes))
        );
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

#[test]
fn busca_documental_ler_documento_e_abrir_o_processo_pelo_nup() {
    let [frio, quente] = [false, true].map(|indice| {
        let pasta = Pasta::nova_com_indice();
        let modo = Abertura::OfertaDocumental { indice };
        let estado = EstadoDeBusca::PaginasComProcessoDocumental;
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

        let custo_documento = if indice { 3 } else { 5 };
        let abertura = executar_requisicoes(
            &pasta,
            &["--json", "documento", numero, "--sem-cache"],
            estado,
            custo_documento,
            modo,
        );
        assert!(
            abertura.status.success(),
            "{}",
            String::from_utf8_lossy(&abertura.stderr)
        );
        let documento: Value = serde_json::from_slice(&abertura.stdout).unwrap();
        assert_eq!(documento["requisicoes"], custo_documento);
        assert_eq!(documento["documentos"][0]["numero"], numero);
        assert_eq!(documento["documentos"][0]["id_documento"], "3011");
        let nup = documento["documentos"][0]["processo"]["nup"]
            .as_str()
            .unwrap();
        assert_eq!(nup, "00002.000011/2026-00");
        assert!(
            documento["documentos"][0]["texto"]
                .as_str()
                .unwrap()
                .contains("Registro sintético")
        );

        let custo_processo = if indice { 1 } else { 4 };
        let processo = executar_requisicoes(
            &pasta,
            &[
                "--json",
                "processo",
                nup,
                "--sem-andamentos",
                "--sem-propriedades",
                "--sem-marcadores",
            ],
            estado,
            custo_processo,
            modo,
        );
        assert!(
            processo.status.success(),
            "{}",
            String::from_utf8_lossy(&processo.stderr)
        );
        let processo: Value = serde_json::from_slice(&processo.stdout).unwrap();
        assert_eq!(processo["requisicoes"], custo_processo);
        assert_eq!(processo["numero"], nup);
        assert_eq!(processo["id_procedimento"], "2011");
        if indice {
            assert_eq!(processo["resolvido_por"], "indice_trabalhar");
        }
        4 + custo_documento + custo_processo
    });
    assert_eq!(frio, 13);
    assert_eq!(quente, 8);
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
