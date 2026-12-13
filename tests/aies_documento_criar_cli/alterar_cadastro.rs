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
        "--numero",
        "99/2026",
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
        "--numero",
        "",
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
    assert_eq!(previa["numero_documento_anterior"], "");
    assert_eq!(previa["numero_documento"], "99/2026");
    assert_eq!(previa["observacao"], "Linha 1\nLinha 2");
    assert_eq!(previa["nome_arvore"], "Na arvore");
    assert_eq!(previa["nivel_anterior"], "publico");
    assert_eq!(previa["nivel"], "restrito#31#Base B");

    let confirmada = json(&saidas[2]);
    assert_eq!(confirmada["estado"], "confirmado");
    assert_eq!(confirmada["descricao"], "Doc restrito");
    assert_eq!(confirmada["numero_documento"], "99/2026");
    assert_eq!(confirmada["observacao"], "Linha 1\nLinha 2");
    assert_eq!(confirmada["nome_arvore"], "Na arvore");
    assert_eq!(confirmada["nivel"], "restrito#31#Base B");

    let noop = json(&saidas[3]);
    assert_eq!(noop["estado"], "sem_alteracao");
    assert_eq!(noop["requisicoes"], 1, "{trilha:?}");

    let publico = json(&saidas[4]);
    assert_eq!(publico["estado"], "confirmado");
    assert_eq!(publico["numero_documento_anterior"], "99/2026");
    assert_eq!(publico["numero_documento"], "");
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
