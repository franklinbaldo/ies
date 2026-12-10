//! A criação relacionada usa a oferta documental, um POST e releitura da árvore.
use super::*;
use iesei::publicacao_documento::{self, Publicacao, relacionada};

#[test]
fn cli_cria_relacionada_so_do_documento_publicado() {
    for com_indice in [false, true] {
        for unidade_explicita in [false, true] {
            conferir_criacao_relacionada(com_indice, unidade_explicita);
        }
    }
}

fn conferir_criacao_relacionada(com_indice: bool, unidade_explicita: bool) {
    let pasta = Pasta::nova();
    let mut args = vec!["--json"];
    if unidade_explicita {
        args.extend(["--unidade", "TESTE"]);
    }
    args.extend([
        "documento",
        "criar-relacionada",
        "1000001",
        "--processo",
        NUP,
    ]);
    let mut recusa = args.clone();
    let origem = recusa
        .iter_mut()
        .find(|argumento| **argumento == "1000001")
        .unwrap();
    *origem = "1000002";
    recusa.push("--confirmar");
    let mut gravacao = args.clone();
    gravacao.push("--confirmar");
    let excluir_publicado = [
        "--json",
        "documento",
        "--processo",
        NUP,
        "excluir",
        "1000001",
        "--confirmar",
    ];
    let ((saidas, fim_da_previa, fim_da_criacao), trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        com_indice,
        |banco, origem| {
            documentos::registrar_tipo(
                banco,
                origem,
                CENARIO,
                "10",
                &Tipo {
                    id: "292".into(),
                    nome: "Retificação".into(),
                },
            )
            .unwrap();
            let vizinho =
                documentos::criar(banco, origem, CENARIO, "10", "291", "Vizinho").unwrap();
            assert_eq!(vizinho.numero_sei, "1000002");
            for (id, numero, agendamento) in [("1", "1000001", None), ("2", "1000002", Some("10"))]
            {
                publicacao_documento::registrar(
                    banco,
                    origem,
                    CENARIO,
                    "10",
                    id,
                    &Publicacao {
                        numero: numero.into(),
                        agendamento: agendamento.map(str::to_owned),
                        tipo: "Despacho".into(),
                        veiculo: "Boletim sintético".into(),
                        data: "30/11/2026".into(),
                        motivo: "Publicação".into(),
                        resumo: "Ensaio sintético".into(),
                    },
                )
                .unwrap();
            }
            assert!(
                relacionada::registrar_oferta(banco, origem, CENARIO, "10", "1", "292").unwrap()
            );
        },
        |comando, trilha| {
            let previa = comando(&args);
            let fim_da_previa = trilha.lock().unwrap().len();
            let criacao = comando(&gravacao);
            let fim_da_criacao = trilha.lock().unwrap().len();
            let recusa = comando(&recusa);
            let exclusao = comando(&excluir_publicado);
            (
                [previa, criacao, recusa, exclusao],
                fim_da_previa,
                fim_da_criacao,
            )
        },
    );
    let documentos = estado.documentos;
    let previa = json(&saidas[0]);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["tipo"], "Retificação");
    assert_eq!(previa["numero_documento_origem"], "1000001");
    assert_eq!(previa["unidade"], "TESTE");
    assert!(previa["numero_sei"].is_null());
    assert!(!saidas[2].status.success());
    assert!(String::from_utf8_lossy(&saidas[2].stderr).contains("não oferece criação relacionada"));
    let criado = json(&saidas[1]);
    assert_eq!(previa["requisicoes"], fim_da_previa);
    assert_eq!(criado["requisicoes"], fim_da_criacao - fim_da_previa);

    let abertura = [
        "GET procedimento_controlar: 200",
        "POST protocolo_pesquisa_rapida: 302",
        "GET procedimento_trabalhar: 200",
        "GET procedimento_visualizar: 200",
    ];
    let formulario = "GET publicacao_gerar_relacionada: 200";
    let criar = "POST publicacao_gerar_relacionada: 302";
    let pedidos: Vec<_> = trilha[..fim_da_criacao]
        .iter()
        .map(|pedido| pedido.split_once(" [").unwrap().0)
        .collect();
    assert_eq!(
        &pedidos[..fim_da_previa],
        [abertura.as_slice(), &[formulario]].concat()
    );
    let abertura_da_confirmacao = if com_indice {
        &abertura[2..]
    } else {
        &abertura[..]
    };
    let releitura_apos_post = match (unidade_explicita, com_indice) {
        (false, _) => &abertura[3..],
        (true, true) => &abertura[2..],
        (true, false) => &abertura[..],
    };
    let confirmacao = [
        abertura_da_confirmacao,
        &[formulario, criar],
        releitura_apos_post,
    ]
    .concat();
    assert_eq!(&pedidos[fim_da_previa..], confirmacao, "HTTP: {pedidos:?}");
    let confirmacao_esperada = match (unidade_explicita, com_indice) {
        (false, false) => 7,
        (false, true) => 5,
        (true, false) => 10,
        (true, true) => 6,
    };
    assert_eq!(
        fim_da_criacao - fim_da_previa,
        confirmacao_esperada,
        "índice={com_indice}; unidade explícita={unidade_explicita}; HTTP={pedidos:?}"
    );
    assert_eq!(criado["confirmado"], true);
    assert_eq!(criado["numero_sei"], "1000003");
    assert_eq!(documentos.len(), 3);
    assert_eq!(documentos[0].descricao, "Anterior");
    assert_eq!(documentos[1].descricao, "Vizinho");
    assert_eq!(documentos[2].tipo, "Retificação");
    assert!(!saidas[3].status.success());
    assert!(String::from_utf8_lossy(&saidas[3].stderr).contains("ExclusaoDeDocumentoNaoOferecida"));

    let post = trilha
        .iter()
        .enumerate()
        .filter(|(_, pedido)| pedido.starts_with("POST publicacao_gerar_relacionada:"))
        .collect::<Vec<_>>();
    let [(posicao, pedido)] = post.as_slice() else {
        panic!("esperado um POST criador: {trilha:?}");
    };
    assert!(
        pedido.starts_with("POST publicacao_gerar_relacionada: 302"),
        "{trilha:?}"
    );
    for nome in [
        "hdnIdDocumento",
        "hdnIdProcedimento",
        "hdnIdSerie",
        "rdoNivelAcesso",
    ] {
        assert!(pedido.contains(nome), "{trilha:?}");
    }
    let releitura_esperada = match (unidade_explicita, com_indice) {
        (false, _) => &["GET procedimento_visualizar: 200"][..],
        (true, true) => &[
            "GET procedimento_trabalhar: 200",
            "GET procedimento_visualizar: 200",
        ][..],
        (true, false) => &abertura[..],
    };
    let releitura = &pedidos[*posicao + 1..];
    assert_eq!(releitura, releitura_esperada);
    assert!(
        !trilha
            .iter()
            .any(|pedido| pedido.starts_with("GET documento_excluir:"))
    );
    eprintln!(
        "Criação relacionada: índice={com_indice}; unidade explícita={unidade_explicita}; prévia={fim_da_previa}; confirmação={confirmacao_esperada}; HTTP={pedidos:?}"
    );
}
