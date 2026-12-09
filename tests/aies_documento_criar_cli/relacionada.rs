//! A criação relacionada usa a oferta documental, um POST e releitura da árvore.
use super::*;
use iesei::publicacao_documento::{self, Publicacao, relacionada};

#[test]
fn cli_cria_relacionada_so_do_documento_publicado() {
    for com_indice in [false, true] {
        conferir_criacao_relacionada(com_indice);
    }
}

fn conferir_criacao_relacionada(com_indice: bool) {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "documento",
        "criar-relacionada",
        "1000001",
        "--processo",
        NUP,
    ];
    let mut recusa = args.to_vec();
    recusa[3] = "1000002";
    recusa.push("--confirmar");
    let mut gravacao = args.to_vec();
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
    let confirmacao = if com_indice {
        [&abertura[2..], &[formulario, criar], &abertura[3..]].concat()
    } else {
        [
            abertura.as_slice(),
            &[formulario, criar],
            abertura.as_slice(),
        ]
        .concat()
    };
    assert_eq!(&pedidos[fim_da_previa..], confirmacao);
    assert_eq!(fim_da_criacao, if com_indice { 10 } else { 15 });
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
    let releitura = &trilha[*posicao + 1..fim_da_criacao];
    if com_indice {
        let [arvore] = releitura else {
            panic!("esperava um único GET depois do POST: {releitura:?}");
        };
        assert!(arvore.starts_with("GET procedimento_visualizar: 200"));
    } else {
        assert!(releitura.len() > 1, "{releitura:?}");
        assert!(releitura[0].starts_with("GET procedimento_controlar: 200"));
        assert!(
            releitura
                .last()
                .unwrap()
                .starts_with("GET procedimento_visualizar: 200")
        );
    }
    assert!(
        !trilha
            .iter()
            .any(|pedido| pedido.starts_with("GET documento_excluir:"))
    );
}
