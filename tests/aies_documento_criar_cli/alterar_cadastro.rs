//! Alteração cadastral estendida de documento interno pela CLI contra o anti-IES.
use super::*;

#[test]
fn cli_altera_observacao_nome_arvore_e_nivel_restrito_e_volta_para_publico() {
    let pasta = Pasta::nova();
    let cadastrar = criar(true);
    let previa_restrito = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--descricao",
        "Doc restrito",
        "--observacao",
        "Linha 1\nLinha 2",
        "--nome-arvore",
        "Na arvore",
        "--nivel",
        "restrito",
        "--hipotese-legal",
        "31#Base B",
    ];
    let confirmar_restrito = [previa_restrito.as_slice(), &["--confirmar"]].concat();
    let noop_restrito = confirmar_restrito.clone();
    let voltar_publico = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--observacao",
        "",
        "--nome-arvore",
        "",
        "--nivel",
        "publico",
        "--confirmar",
    ];
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |_, _| {},
        |comando, _| {
            [
                comando(&cadastrar),
                comando(&previa_restrito),
                comando(&confirmar_restrito),
                comando(&noop_restrito),
                comando(&voltar_publico),
            ]
        },
    );
    for (saida, etapa) in saidas.iter().zip([
        "criar",
        "prévia",
        "confirmar restrito",
        "noop",
        "voltar publico",
    ]) {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "{etapa}: {} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let previa = json(&saidas[1]);
    assert_eq!(previa["estado"], "previa");
    assert_eq!(previa["observacao"], "Linha 1\nLinha 2");
    assert_eq!(previa["nome_arvore"], "Na arvore");
    assert_eq!(previa["nivel_anterior"], "publico");
    assert_eq!(previa["nivel"], "restrito#31#Base B");

    let confirmada = json(&saidas[2]);
    assert_eq!(confirmada["estado"], "confirmado");
    assert_eq!(confirmada["descricao"], "Doc restrito");
    assert_eq!(confirmada["observacao"], "Linha 1\nLinha 2");
    assert_eq!(confirmada["nome_arvore"], "Na arvore");
    assert_eq!(confirmada["nivel"], "restrito#31#Base B");

    let noop = json(&saidas[3]);
    assert_eq!(noop["estado"], "sem_alteracao");
    assert_eq!(noop["requisicoes"], 1, "{trilha:?}");

    let publico = json(&saidas[4]);
    assert_eq!(publico["estado"], "confirmado");
    assert_eq!(publico["observacao_anterior"], "Linha 1\nLinha 2");
    assert_eq!(publico["observacao"], "");
    assert_eq!(publico["nome_arvore_anterior"], "Na arvore");
    assert_eq!(publico["nome_arvore"], "");
    assert_eq!(publico["nivel_anterior"], "restrito#31#Base B");
    assert_eq!(publico["nivel"], "publico");

    assert_eq!(
        trilha
            .iter()
            .filter(|pedido| pedido.starts_with("POST documento_alterar:"))
            .count(),
        2,
        "{trilha:?}"
    );
    assert_eq!(estado.documentos[1].descricao, "Doc restrito");
}

#[test]
fn cli_recusa_combinacoes_invalidas_de_nivel_ou_campos_longos_antes_da_rede() {
    let pasta = Pasta::nova();
    let sem_hipotese = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--nivel",
        "restrito",
    ];
    let publico_com_hipotese = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--nivel",
        "publico",
        "--hipotese-legal",
        "31#Base B",
    ];
    let (saidas, trilha, _) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        false,
        |_, _| {},
        |comando, _| [comando(&sem_hipotese), comando(&publico_com_hipotese)],
    );
    assert_eq!(saidas[0].status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saidas[0].stderr).contains("NivelRestritoSemHipotese"),
        "{}",
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    assert_eq!(saidas[1].status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saidas[1].stderr).contains("HipoteseExigeNivelRestrito"),
        "{}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    assert!(
        trilha.is_empty(),
        "zero HTTP antes da validação: {trilha:?}"
    );
}

#[test]
fn altera_numero_e_data_do_documento_com_releitura_e_limpeza() {
    let pasta = Pasta::nova();
    let cadastrar = criar(true);
    let args_alterar = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--numero",
        "OF-123/2026",
        "--data",
        "10/12/2026",
        "--confirmar",
    ];
    let args_repetir = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--numero",
        "OF-123/2026",
        "--data",
        "10/12/2026",
    ];
    let args_limpar = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--numero",
        "",
        "--confirmar",
    ];
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        false,
        |_, _| {},
        |comando, _| {
            [
                comando(&cadastrar),
                comando(&args_alterar),
                comando(&args_repetir),
                comando(&args_limpar),
            ]
        },
    );
    for (idx, saida) in saidas.iter().enumerate() {
        assert!(saida.status.success(), "etapa {idx}: {saida:?}");
    }
    let j0 = json(&saidas[1]);
    assert_eq!(j0["estado"], "confirmado");
    assert_eq!(j0["numero_documento_anterior"], "");
    assert_eq!(j0["numero_documento"], "OF-123/2026");
    assert_eq!(j0["data_anterior"], "");
    assert_eq!(j0["data"], "10/12/2026");

    let j1 = json(&saidas[2]);
    assert_eq!(j1["estado"], "sem_alteracao");

    let j2 = json(&saidas[3]);
    assert_eq!(j2["estado"], "confirmado");
    assert_eq!(j2["numero_documento_anterior"], "OF-123/2026");
    assert_eq!(j2["numero_documento"], "");

    let id_doc = estado
        .documentos
        .iter()
        .find(|d| d.numero_sei == "1000002")
        .expect("doc 1000002")
        .id;
    let cadastro =
        documentos::ler_cadastro(&estado.banco, &estado.instalacao, CENARIO, "10", id_doc)
            .unwrap()
            .expect("cadastro no SQLite");
    assert_eq!(cadastro.numero_documento, "");
    assert_eq!(cadastro.data_elaboracao, "10/12/2026");
    assert_eq!(
        trilha
            .iter()
            .filter(|e| e.starts_with("POST documento_alterar:"))
            .count(),
        2,
        "{trilha:?}"
    );

    let data_invalida = Command::new(env!("CARGO_BIN_EXE_ies"))
        .args([
            "documento",
            "--processo",
            NUP,
            "alterar",
            "0000101",
            "--data",
            "31/02/2026",
        ])
        .output()
        .unwrap();
    assert_eq!(data_invalida.status.code(), Some(2));
}

#[test]
fn altera_interessados_destinatarios_e_assuntos_com_releitura_e_noop() {
    let pasta = Pasta::nova();
    let cadastrar = criar(true);
    let incluir = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--interessado",
        "Entidade distinta",
        "--destinatario",
        "Entidade sentinela",
        "--assunto",
        "000.01",
        "--confirmar",
    ];
    let repetir_noop = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--interessado",
        "Entidade distinta",
        "--assunto",
        "000.01",
        "--confirmar",
    ];
    let editar_desc_preservando = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--descricao",
        "Descricao com listas",
        "--confirmar",
    ];
    let ler_props = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "1000002",
        "--com-propriedades",
    ];
    let trocar_e_retirar = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--retirar-interessado",
        "020",
        "--retirar-destinatario",
        "Entidade sentinela",
        "--retirar-assunto",
        "000.01",
        "--assunto",
        "000.02",
        "--confirmar",
    ];
    let (saidas, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |_, _| {},
        |comando, _| {
            [
                comando(&cadastrar),
                comando(&incluir),
                comando(&repetir_noop),
                comando(&editar_desc_preservando),
                comando(&ler_props),
                comando(&trocar_e_retirar),
            ]
        },
    );
    for (idx, saida) in saidas.iter().enumerate() {
        assert!(
            saida.status.success(),
            "etapa {idx}: stderr={} trilha={trilha:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }

    let inc = json(&saidas[1]);
    assert_eq!(inc["estado"], "confirmado");
    assert_eq!(inc["interessados"][0]["id"], "020");
    assert_eq!(inc["destinatarios"][0]["id"], "022");
    assert_eq!(inc["assuntos"][0]["id"], "21");

    let noop = json(&saidas[2]);
    assert_eq!(noop["estado"], "sem_alteracao");
    assert_eq!(noop["requisicoes"], 1, "{trilha:?}");

    let props = json(&saidas[4])["documentos"][0]["propriedades"].clone();
    assert_eq!(props["descricao"], "Descricao com listas");
    assert_eq!(props["interessados"][0]["id"], "020");
    assert_eq!(props["destinatarios"][0]["id"], "022");
    assert_eq!(props["assuntos"][0]["id"], "21");

    let troca = json(&saidas[5]);
    assert_eq!(troca["estado"], "confirmado");
    assert_eq!(troca["interessados"], serde_json::json!([]));
    assert_eq!(troca["destinatarios"], serde_json::json!([]));
    assert_eq!(troca["assuntos"][0]["id"], "022");

    let id_doc = estado
        .documentos
        .iter()
        .find(|d| d.numero_sei == "1000002")
        .expect("doc 1000002")
        .id;
    let part =
        documentos::participantes::ler(&estado.banco, &estado.instalacao, CENARIO, 'I', id_doc)
            .unwrap();
    assert!(part.interessados.is_empty());
    assert!(part.destinatarios.is_empty());
    assert_eq!(part.assuntos.len(), 1);
    assert_eq!(part.assuntos[0].id, "022");
}

#[test]
fn recusa_remetente_oculto_e_contato_ambiguo_sem_post() {
    let pasta = Pasta::nova();
    let cadastrar = criar(true);
    let remetente_oculto = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--remetente",
        "Entidade distinta",
    ];
    let contato_ambiguo = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "alterar",
        "1000002",
        "--interessado",
        "Entidade & <A> + %",
    ];
    let (saidas, trilha, _) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |_, _| {},
        |comando, _| {
            [
                comando(&cadastrar),
                comando(&remetente_oculto),
                comando(&contato_ambiguo),
            ]
        },
    );
    assert!(saidas[0].status.success());
    assert_eq!(saidas[1].status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saidas[1].stderr).contains("RemetenteSemEdicao"),
        "{}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    assert_eq!(saidas[2].status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&saidas[2].stderr).contains("ContatoAmbiguo"),
        "{}",
        String::from_utf8_lossy(&saidas[2].stderr)
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|e| e.starts_with("POST documento_alterar:"))
            .count(),
        0,
        "{trilha:?}"
    );
}
