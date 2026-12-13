//! Testes das opções adicionais de envio: notificação por e-mail e
//! reabertura programada (recusas antes da consulta e envio confirmado).
use super::ErroEnviar;
use super::tests_apoio::*;
use crate::processo_concluir::tests_apoio::{
    ID, UNIDADE, abertura, ambiente, arvore, ok, rodar_com,
};
use crate::processo_prazo::PrazoProgramado;

#[test]
fn notificar_email_e_reabertura_recusam_quando_ausentes_ou_com_manter_aberto() {
    let amb = ambiente();
    let prazo = Some(PrazoProgramado::Dias {
        dias: 2,
        uteis: false,
    });
    let (r_conflito, pedidos_conflito) = rodar_com(&amb, vec![], |sessao, nup, indice, rede| {
        let pedido = super::PedidoDoEnvio {
            nup,
            unidade: None,
            para: DESTINO,
            outros: &[],
            manter_aberto: true,
            remover_anotacoes: false,
            notificar_email: false,
            retorno_programado: None,
            reabertura_programada: prazo,
            confirmar: false,
        };
        super::enviar_processo(sessao, &pedido, indice, rede)
    });
    assert!(matches!(
        r_conflito,
        Err(ErroEnviar::ReaberturaComManterAberto)
    ));
    assert!(pedidos_conflito.is_empty());

    let sem_email = tela_de_envio(Versao::V41, ID).replace(
        "name=\"chkSinEnviarEmailNotificacao\"",
        "name=\"chkSinEnviarEmailNotificacao\" disabled=\"disabled\"",
    );
    let (r_email, pedidos_email) = rodar_com(
        &amb,
        com(abertura(arvore(&[UNIDADE], &enviar())), vec![ok(sem_email)]),
        |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: false,
                notificar_email: true,
                retorno_programado: None,
                reabertura_programada: None,
                confirmar: true,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        },
    );
    assert!(matches!(
        r_email,
        Err(ErroEnviar::NotificacaoPorEmailNaoOferecida)
    ));
    assert_eq!(pedidos_email.len(), 4);

    let amb_reabrir = ambiente();
    let (r_reabrir, pedidos_reabrir) = rodar_com(
        &amb_reabrir,
        com(
            abertura(arvore(&[UNIDADE], &enviar())),
            vec![ok(tela_de_envio(Versao::V40, ID))],
        ),
        |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: false,
                notificar_email: false,
                retorno_programado: None,
                reabertura_programada: prazo,
                confirmar: true,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        },
    );
    assert!(matches!(
        r_reabrir,
        Err(ErroEnviar::ReaberturaProgramadaNaoOferecida)
    ));
    assert_eq!(pedidos_reabrir.len(), 4);
}
