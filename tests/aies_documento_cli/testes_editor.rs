use super::*;

#[test]
fn cli_vincula_documento_e_processo_e_preserva_referencia_sem_alvo() {
    use super::testes_ciencia_processo::executar_com_falha_de_inclusao;

    let pasta = Pasta::nova();
    let banco = pasta.0.join("anti-ies.sqlite3");
    let (mut db, instalacao) = estado(&banco, true, 0, false);
    let nup_referenciado = "00001.000002/2026-02";
    iesei::processos::guardar(
        &mut db,
        &instalacao,
        CENARIO,
        &iesei::processos::ProcessoSimulado {
            id: "8".into(),
            numero: nup_referenciado.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    documento_versoes::guardar(
        &mut db,
        CENARIO,
        &DocumentoSimulado {
            instalacao,
            id_documento: "52".into(),
            id_procedimento: "8".into(),
            numero_processo: nup_referenciado.into(),
            numero: "12345678".into(),
            tipo: "Despacho".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Ana".into(),
                unidade: "TESTE".into(),
                modificacao: "01/11/2026".into(),
                html_corpo: "<p>Conteúdo citado</p>".into(),
            }],
        },
    )
    .unwrap();
    drop(db);

    let tirar_foto = |destino: &str, versao| {
        executar_com_falha_de_inclusao(
            &pasta,
            &[
                "--json",
                "documento",
                DOC,
                "--versao",
                versao,
                "--sem-cache",
                "--saida",
                destino,
            ],
            None,
        )
        .0
    };
    let dir = pasta.0.to_str().unwrap();
    assert_eq!(tirar_foto(dir, "3").status.code(), Some(0));
    let original = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    let editado = original.replace(
        "Terceira redação",
        &format!("Cite 12345678 do processo {nup_referenciado} e 99999999"),
    );
    pasta.privado("0011519.v4.html", &editado);

    let argumentos = [
        "--json",
        "documento",
        "salvar",
        DOC,
        "--versao",
        "3",
        "--vincular-referencias",
    ];
    let (previa, pedidos) = executar_com_falha_de_inclusao(&pasta, &argumentos, None);
    assert!(!pedidos.iter().any(|p| p == "POST editor_salvar"));
    let previa = json(&previa);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["requisicoes"], pedidos.len(), "{pedidos:?}");
    assert_eq!(previa["previa"]["base_verificada"], true);
    assert_eq!(previa["referencias"][0]["estado"], "pronta_para_vincular");
    assert_eq!(previa["referencias"][0]["id"], "52");
    assert_eq!(previa["referencias"][1]["id"], "8");
    assert_eq!(previa["referencias"][2]["estado"], "nao_confirmada");

    let mut argumentos = argumentos.to_vec();
    argumentos.push("--confirmar");
    let (salvo, pedidos) = executar_com_falha_de_inclusao(&pasta, &argumentos, None);
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| *p == "POST editor_salvar")
            .count(),
        1
    );
    let salvo = json(&salvo);
    assert_eq!(salvo["confirmado"], true);
    assert_eq!(salvo["releitura_confirmada"], true);
    assert_eq!(salvo["requisicoes"], pedidos.len(), "{pedidos:?}");
    assert_eq!(salvo["referencias"][0]["estado"], "vinculada");
    assert_eq!(salvo["referencias"][1]["estado"], "vinculada");
    assert_eq!(salvo["referencias"][2]["estado"], "nao_confirmada");
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v4.html")).unwrap(),
        editado
    );

    let releitura = pasta.0.join("releitura");
    fs::create_dir(&releitura).unwrap();
    assert_eq!(
        tirar_foto(releitura.to_str().unwrap(), "4").status.code(),
        Some(0)
    );
    let servido = fs::read_to_string(releitura.join("0011519.v4.html")).unwrap();
    assert!(servido.contains(r#"id="lnkSei52""#));
    assert!(servido.contains(r#"id="lnkSei8""#));
    assert!(servido.contains(" e 99999999</p>"));
}

#[test]
fn bdd_89_02_cli_publica_uma_versao_e_confere_por_releitura() {
    let pasta = Pasta::nova();
    let leitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
    );
    assert_eq!(leitura.status.code(), Some(0), "{:?}", json(&leitura));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    assert!(base.contains("Terceira redação"));
    let editada = base.replace("<p>Terceira redação</p>", "");
    assert_ne!(base, editada);
    pasta.privado("0011519.v4.html", &editada);
    let resposta = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
        ],
        10, // seis leituras + editor + POST + versão e assinaturas relidas.
    );
    assert_eq!(
        resposta.status.code(),
        Some(0),
        "falha: {:?}; stderr={}",
        json(&resposta),
        String::from_utf8_lossy(&resposta.stderr),
    );
    let salvo = json(&resposta);
    assert_eq!(salvo["confirmado"], true);
    assert_eq!(salvo["versao_criada"], 4);
    assert_eq!(salvo["releitura_confirmada"], true);
    assert_eq!(salvo["quebras_lf_canonicas_no_envio"], true);
    assert_eq!(salvo["requisicoes"], 10);
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap(),
        base
    );
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v4.html")).unwrap(),
        editada
    );
}

#[test]
fn bdd_89_03_cli_recusa_foto_local_divergente_sem_escrever() {
    let pasta = Pasta::nova();
    let leitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
    );
    assert_eq!(leitura.status.code(), Some(0), "{:?}", json(&leitura));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    let divergente = base.replace("Terceira redação", "Base local modificada");
    pasta.privado("0011519.v3.html", &divergente);
    pasta.privado(
        "0011519.v4.html",
        &divergente.replace("modificada", "editada"),
    );
    let resposta = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
        ],
        6, // conferência da leitura, sem chegar ao editor ou ao POST.
    );
    assert_eq!(resposta.status.code(), Some(1));
    falha_cli::falha(&resposta, "BaseAlterada");
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap(),
        divergente,
    );
}

#[test]
fn bdd_89_04_cli_documento_assinado_confirma_estado_apos_edicao() {
    let pasta = Pasta::nova();
    let leitura = executar_com_assinaturas(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
        true,
        2,
    );
    assert_eq!(leitura.status.code(), Some(0), "{:?}", json(&leitura));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    pasta.privado(
        "0011519.v4.html",
        &base.replace("Terceira redação", "Assinatura removida após edição"),
    );
    // A oferta do editor informa duas assinaturas. Após o POST único,
    // a releitura do editor confirma contagem zero, além da versão nova.
    let resposta = executar_com_assinaturas(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
        ],
        10,
        true,
        2,
    );
    assert_eq!(
        resposta.status.code(),
        Some(0),
        "falha: {:?}; stderr={}",
        json(&resposta),
        String::from_utf8_lossy(&resposta.stderr),
    );
    let publicado = json(&resposta);
    assert_eq!(publicado["versao_criada"], 4);
    assert_eq!(publicado["assinaturas_apos"], 0);
    assert_eq!(publicado["releitura_confirmada"], true);
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap(),
        base
    );
}

#[test]
fn bdd_89_03_cli_nao_ignora_edicao_na_moldura_do_documento() {
    let pasta = Pasta::nova();
    let leitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
    );
    assert_eq!(leitura.status.code(), Some(0));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    let edicao = base
        .replace("Terceira redação", "Quarta redação")
        .replace("<title>", "<title>Alterado ");
    pasta.privado("0011519.v4.html", &edicao);
    let resposta = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
        ],
        6, // Leitura remota; nem consulta ao editor nem POST.
    );
    falha_cli::falha(&resposta, "RegiaoNaoEditavelAlterada");
    assert_eq!(
        fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap(),
        base
    );
}

#[test]
fn bdd_89_02_cli_consulta_posterior_observa_versao_publicada() {
    let sem_indice = preparar_editar_e_reler("__sem_indice");
    let com_indice = preparar_editar_e_reler("__indice");
    assert_eq!(sem_indice, [6, 10, 6]);
    assert_eq!(com_indice, [6, 7, 3]);
}

fn preparar_editar_e_reler(modo_do_indice: &str) -> [u64; 3] {
    let pasta = Pasta::nova();
    let leitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
            modo_do_indice,
            "__medir",
        ],
        0,
    );
    assert_eq!(leitura.status.code(), Some(0), "{:?}", json(&leitura));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    let editada = base.replace("Terceira redação", "Texto publicado na quarta versão");
    pasta.privado("0011519.v4.html", &editada);
    let salvo = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
            modo_do_indice,
            "__medir",
            "__eventos",
        ],
        0,
    );
    assert_eq!(salvo.status.code(), Some(0), "{:?}", json(&salvo));
    let salvo = json(&salvo);
    assert_eq!(salvo["versao_criada"], 4);
    assert_eq!(salvo["releitura_confirmada"], true);
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        eventos
            .lines()
            .filter(|evento| *evento == "POST editor_salvar")
            .count(),
        1,
        "{eventos}"
    );
    assert_eq!(salvo["requisicoes"], eventos.lines().count());
    assert!(
        eventos
            .split_once("POST editor_salvar\n")
            .is_some_and(|(_, depois)| depois
                .lines()
                .any(|evento| evento == "GET documento_visualizar")),
        "{eventos}"
    );

    // Novo processo CLI, nova conexão ao mesmo SQLite efêmero do ensaio.
    // A leitura posterior deve encontrar o efeito persistido, sem recriar a fixture.
    let destino = pasta.0.join("depois");
    fs::create_dir(&destino).unwrap();
    let releitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "4",
            "--saida",
            destino.to_str().unwrap(),
            "--sem-cache",
            modo_do_indice,
            "__medir",
        ],
        0,
    );
    assert_eq!(
        releitura.status.code(),
        Some(0),
        "consulta posterior falhou: stderr={}; stdout={}",
        String::from_utf8_lossy(&releitura.stderr),
        String::from_utf8_lossy(&releitura.stdout)
    );
    assert_eq!(json(&releitura)["documentos"][0]["versao"], 4);
    let publicada = fs::read_to_string(destino.join("0011519.v4.html")).unwrap();
    assert!(publicada.contains("Texto publicado na quarta versão"));
    assert!(!publicada.contains("Terceira redação"));
    [
        json(&leitura)["requisicoes"].as_u64().unwrap(),
        salvo["requisicoes"].as_u64().unwrap(),
        json(&releitura)["requisicoes"].as_u64().unwrap(),
    ]
}

/// #718: o POST único é aplicado, mas a releitura da versão nova recebe 503.
/// A CLI sai 1 com a causa da releitura, sem repetir o POST; uma segunda
/// CLI observa no mesmo SQLite a versão gravada.
#[test]
fn releitura_503_apos_publicacao_preserva_a_causa_sem_reenvio() {
    let pasta = Pasta::nova();
    let leitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "3",
            "--saida",
            pasta.0.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
    );
    assert_eq!(leitura.status.code(), Some(0), "{:?}", json(&leitura));
    let base = fs::read_to_string(pasta.0.join("0011519.v3.html")).unwrap();
    pasta.privado(
        "0011519.v4.html",
        &base.replace("Terceira redação", "Gravado antes do 503"),
    );
    let resposta = executar_com_indisponivel(
        &pasta,
        &[
            "--json",
            "documento",
            "salvar",
            DOC,
            "--versao",
            "3",
            "--confirmar",
        ],
        9, // seis leituras + editor + POST + releitura da versão (503).
        8,
    );
    falha_cli::falha(&resposta, "ReleituraFalhou");

    let destino = pasta.0.join("depois");
    fs::create_dir(&destino).unwrap();
    let releitura = executar(
        &pasta,
        &[
            "--json",
            "documento",
            DOC,
            "--versao",
            "4",
            "--saida",
            destino.to_str().unwrap(),
            "--sem-cache",
        ],
        6,
    );
    assert_eq!(releitura.status.code(), Some(0), "{:?}", json(&releitura));
    let publicada = fs::read_to_string(destino.join("0011519.v4.html")).unwrap();
    assert!(publicada.contains("Gravado antes do 503"));
}
