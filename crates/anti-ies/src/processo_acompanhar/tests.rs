use super::*;
use iesei::acompanhamentos::{self, Acompanhamento, Observacao};
use iesei::banco_cassettes;
use iesei::processos::{self, ProcessoSimulado};

#[test]
fn post_antigo_nao_exclui_acompanhamento_novo() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar("https://sei.exemplo/sei").unwrap();
    processos::guardar(
        &mut banco,
        &origem,
        "rota",
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: UNIDADE_ATUAL.into(),
            aberto_em: vec![UNIDADE_ATUAL.into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    acompanhamentos::registrar(
        &mut banco,
        &origem,
        "rota",
        "10",
        UNIDADE_ATUAL,
        &Observacao {
            itens: vec![Acompanhamento {
                id: "1".into(),
                grupo: "Grupo".into(),
                observacao: "antigo".into(),
            }],
        },
    )
    .unwrap();

    let excluir = format!(
        "controlador.php?acao=acompanhamento_excluir&id_procedimento=10&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={HASH}"
    );
    assert_eq!(
        responder(
            "POST",
            &excluir,
            "hdnInfraItemId=1",
            &banco,
            &origem,
            "rota"
        )
        .estado,
        crate::Estado::Redirecionamento
    );

    let cadastrar = format!(
        "controlador.php?acao=acompanhamento_cadastrar&id_procedimento=10&infra_unidade_atual={UNIDADE_ATUAL}&infra_hash={HASH}"
    );
    assert_eq!(
        responder(
            "POST",
            &cadastrar,
            "hdnIdProtocolo=10&selGrupoAcompanhamento=null&txaObservacao=novo&sbmCadastrarAcompanhamento=Salvar",
            &banco,
            &origem,
            "rota",
        )
        .estado,
        crate::Estado::Redirecionamento
    );
    assert_eq!(
        acompanhamentos::ler(&banco, &origem, "rota", "10", UNIDADE_ATUAL)
            .unwrap()
            .unwrap()
            .itens[0]
            .id,
        "2"
    );

    assert_eq!(
        responder(
            "POST",
            &excluir,
            "hdnInfraItemId=1",
            &banco,
            &origem,
            "rota"
        )
        .estado,
        crate::Estado::RequisicaoInvalida
    );
    let final_observado = acompanhamentos::ler(&banco, &origem, "rota", "10", UNIDADE_ATUAL)
        .unwrap()
        .unwrap();
    assert_eq!(final_observado.itens.len(), 1);
    assert_eq!(final_observado.itens[0].id, "2");
    assert_eq!(final_observado.itens[0].observacao, "novo");
}
