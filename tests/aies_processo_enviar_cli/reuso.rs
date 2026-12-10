use super::{args, executar_com_indice, json};

const ABERTURA_FRIA: &[&str] = &[
    "GET procedimento_controlar",
    "POST protocolo_pesquisa_rapida",
    "GET procedimento_trabalhar",
    "GET procedimento_visualizar",
];
const ABERTURA_QUENTE: &[&str] = &["GET procedimento_trabalhar", "GET procedimento_visualizar"];
const FORMULARIO: &[&str] = &[
    "GET procedimento_enviar",
    "POST unidade_auto_completar_envio_processo",
];
const ENVIO: &[&str] = &["POST procedimento_enviar"];

#[test]
fn bdd_333_custo_compara_indice_desligado_e_aquecido() {
    let previa = args(false);
    let confirmacao = args(true);
    let (sem_indice, pedidos, depois) = executar_com_indice(&[&previa, &confirmacao], true);
    assert!(
        sem_indice.iter().all(|saida| saida.status.success()),
        "{pedidos:?}"
    );
    assert_eq!(json(&sem_indice[0])["requisicoes"], 6, "{pedidos:?}");
    assert_eq!(json(&sem_indice[1])["requisicoes"], 8, "{pedidos:?}");
    assert_eq!(depois.aberto_em, ["ORIGEM", "DESTINO"]);
    assert_eq!(
        pedidos,
        [
            ABERTURA_FRIA,
            FORMULARIO,
            ABERTURA_FRIA,
            FORMULARIO,
            ENVIO,
            &["GET procedimento_visualizar"]
        ]
        .concat()
    );

    let (aquecido, pedidos, depois) = executar_com_indice(&[&previa, &previa, &confirmacao], false);
    assert!(
        aquecido.iter().all(|saida| saida.status.success()),
        "{pedidos:?}"
    );
    assert_eq!(json(&aquecido[0])["requisicoes"], 6, "{pedidos:?}");
    assert_eq!(json(&aquecido[1])["requisicoes"], 4, "{pedidos:?}");
    assert_eq!(json(&aquecido[2])["requisicoes"], 6, "{pedidos:?}");
    assert_eq!(depois.aberto_em, ["ORIGEM", "DESTINO"]);
    assert_eq!(
        pedidos,
        [
            ABERTURA_FRIA,
            FORMULARIO,
            ABERTURA_QUENTE,
            FORMULARIO,
            ABERTURA_QUENTE,
            FORMULARIO,
            ENVIO,
            &["GET procedimento_visualizar"]
        ]
        .concat()
    );
}

#[test]
fn previa_e_confirmacao_do_envio_reutilizam_a_abertura() {
    for manter in [false, true] {
        let mut previa = args(false);
        let mut confirmacao = args(true);
        if !manter {
            previa.retain(|arg| *arg != "--manter-aberto");
            confirmacao.retain(|arg| *arg != "--manter-aberto");
        }
        for (sem_indice, abertura, custo_da_confirmacao) in
            [(true, ABERTURA_FRIA, 8), (false, ABERTURA_QUENTE, 6)]
        {
            let (saidas, pedidos, depois) =
                executar_com_indice(&[&previa, &confirmacao], sem_indice);
            assert!(
                saidas.iter().all(|saida| saida.status.success()),
                "{pedidos:?}"
            );
            assert_eq!(json(&saidas[0])["requisicoes"], 6, "{pedidos:?}");
            assert_eq!(
                json(&saidas[1])["requisicoes"],
                custo_da_confirmacao,
                "{pedidos:?}"
            );
            assert_eq!(pedidos.len(), 6 + custo_da_confirmacao);
            assert_eq!(
                pedidos,
                [
                    ABERTURA_FRIA,
                    FORMULARIO,
                    abertura,
                    FORMULARIO,
                    ENVIO,
                    &["GET procedimento_visualizar"]
                ]
                .concat()
            );
            let unidades: &[&str] = if manter {
                &["ORIGEM", "DESTINO"]
            } else {
                &["DESTINO"]
            };
            assert_eq!(depois.aberto_em, unidades);
        }
    }
}

#[test]
fn envio_sem_manter_aberto_rele_arvore_da_abertura_apos_post() {
    let mut confirmacao = args(true);
    confirmacao.retain(|arg| *arg != "--manter-aberto");
    let (saidas, pedidos, depois) = executar_com_indice(&[&confirmacao], true);
    assert!(saidas[0].status.success(), "{pedidos:?}");
    assert_eq!(json(&saidas[0])["requisicoes"], 8, "{pedidos:?}");
    assert_eq!(depois.aberto_em, ["DESTINO"]);
    assert_eq!(
        pedidos,
        [
            ABERTURA_FRIA,
            FORMULARIO,
            ENVIO,
            &["GET procedimento_visualizar"]
        ]
        .concat()
    );
}

#[test]
fn envio_com_unidade_explicita_rele_a_situacao_apos_post() {
    for manter in [false, true] {
        let mut previa = args(false);
        let mut confirmacao = args(true);
        if !manter {
            previa.retain(|arg| *arg != "--manter-aberto");
            confirmacao.retain(|arg| *arg != "--manter-aberto");
        }
        previa.extend(["--unidade", "ORIGEM"]);
        confirmacao.extend(["--unidade", "ORIGEM"]);

        for sem_indice in [true, false] {
            let (saidas, trilha, estado) =
                executar_com_indice(&[&previa, &confirmacao], sem_indice);
            assert!(
                saidas.iter().all(|saida| saida.status.success()),
                "{trilha:?}"
            );
            let custo_da_previa = json(&saidas[0])["requisicoes"].as_u64().unwrap() as usize;
            let custo_do_envio = json(&saidas[1])["requisicoes"].as_u64().unwrap() as usize;
            let (_, trilha_envio) = trilha.split_at(custo_da_previa);
            assert_eq!(custo_do_envio, trilha_envio.len(), "{trilha:?}");
            let envios = trilha_envio
                .iter()
                .filter(|pedido| *pedido == "POST procedimento_enviar")
                .count();
            assert_eq!(envios, 1, "{trilha:?}");
            let escrita = trilha_envio
                .iter()
                .position(|pedido| pedido == "POST procedimento_enviar")
                .expect("a confirmação envia um POST");
            assert!(
                trilha_envio[escrita + 1..]
                    .iter()
                    .any(|pedido| pedido == "GET procedimento_visualizar"),
                "{trilha:?}"
            );
            let unidades: &[&str] = if manter {
                &["ORIGEM", "DESTINO"]
            } else {
                &["DESTINO"]
            };
            assert_eq!(json(&saidas[1])["depois"], serde_json::json!(unidades));
            assert_eq!(estado.aberto_em, unidades);
            eprintln!(
                "envio explícito: manter={manter}, sem_indice={sem_indice}, prévia={custo_da_previa}, confirmação={custo_do_envio}; HTTP {trilha:?}"
            );
        }
    }
}
