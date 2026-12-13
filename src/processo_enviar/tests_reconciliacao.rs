//! RED/GREEN do `--confirmar` de `processo enviar`: um POST, a leitura de
//! verificação e a tabela de reconciliação do contrato.
use super::tests_apoio::*;
use super::{DesfechoDoEnvio, ProcessoEnviado};
use crate::formulario_web::ErroSubmissaoFormulario;
use crate::processo_concluir::tests_apoio::*;
use crate::processo_concluir::{FalhaDoEnvio, VerificacaoPorLeitura};
use crate::transporte::FalhaTransporte;

/// Abertura, tela, consulta, resposta do POST e a árvore relida.
fn respostas(versao: Versao, resposta: Resposta, relida: Resposta) -> Vec<Resposta> {
    com(
        abertura(arvore(&[UNIDADE], &enviar())),
        vec![
            ok(tela_de_envio(versao, ID)),
            ok(um_destino()),
            resposta,
            relida,
        ],
    )
}

fn enviado(manter: bool, depois: &[&str]) -> ProcessoEnviado {
    ProcessoEnviado {
        desfecho: DesfechoDoEnvio::Enviado {
            depois: siglas(depois),
            reconciliado_por: None,
        },
        requisicoes: 7,
        ..previa(&[UNIDADE], manter)
    }
}

#[test]
fn confirmar_envia_uma_vez_e_verifica() {
    for versao in [Versao::V40, Versao::V41] {
        for (manter, depois) in [(false, &[DESTINO][..]), (true, &[UNIDADE, DESTINO][..])] {
            let (r, feitos) = rodar_envio(
                DESTINO,
                manter,
                true,
                respostas(
                    versao,
                    r302(&volta_a_arvore_do_envio()),
                    ok(arvore(depois, &[])),
                ),
            );
            assert_eq!(r.unwrap(), enviado(manter, depois));
            assert_eq!(feitos, pedidos_da_escrita(versao, manter));
        }
    }
}

#[test]
fn indice_aquecido_nao_autoriza_envio_sem_situacao_remota() {
    let amb = ambiente();
    let inst = crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap();
    amb.indice.registrar_processo(&inst, NUP, ID);
    amb.indice.registrar_entrada_por_id(&inst, false);
    let roteiro = respostas(
        Versao::V41,
        r302(&volta_a_arvore_do_envio()),
        ok(arvore(&[UNIDADE], &[])),
    );
    let (resultado, pedidos) = rodar_com(&amb, roteiro, |sessao, nup, indice, envio| {
        let pedido = super::PedidoDoEnvio {
            nup,
            unidade: None,
            para: DESTINO,
            outros: &[],
            manter_aberto: false,
            remover_anotacoes: false,
            notificar_email: false,
            retorno_programado: None,
            reabertura_programada: None,
            confirmar: true,
        };
        super::enviar_processo(sessao, &pedido, indice, envio)
    });
    assert!(
        resultado.is_err(),
        "destino ausente na leitura não é sucesso"
    );
    assert_eq!(pedidos, pedidos_da_escrita(Versao::V41, false));
    assert_eq!(pedidos.last(), Some(&get(&url_arvore())));
}

#[test]
fn location_http_no_mesmo_host_e_a_resposta_esperada() {
    // Issue #766 do Todos (GO): `Location` em `http://` no host do POST.
    let http = crate::arvore_processo::tests_concluir::absoluta(&volta_a_arvore_do_envio())
        .replacen("https://", "http://", 1);
    let (r, feitos) = rodar_envio(
        DESTINO,
        true,
        true,
        respostas(
            Versao::V41,
            r302(&http),
            ok(arvore(&[UNIDADE, DESTINO], &[])),
        ),
    );
    assert_eq!(r.unwrap(), enviado(true, &[UNIDADE, DESTINO]));
    assert_eq!(feitos, pedidos_da_escrita(Versao::V41, true));
}

#[test]
fn resposta_nao_esperada_e_reconciliada_pela_leitura() {
    for (resposta, falha) in [
        (
            r302("controlador.php?acao=principal"),
            FalhaDoEnvio::RedirecionamentoNaoReconhecidoAposEnviar,
        ),
        (
            ok("<html><body>ok</body></html>".into()),
            FalhaDoEnvio::RespostaDoEnvioSemRedirecionamento,
        ),
        (
            Err(FalhaTransporte::Rede),
            FalhaDoEnvio::Envio(ErroSubmissaoFormulario::Transporte(FalhaTransporte::Rede)),
        ),
    ] {
        let (r, feitos) = rodar_envio(
            DESTINO,
            false,
            true,
            respostas(Versao::V41, resposta, ok(arvore(&[DESTINO], &[]))),
        );
        assert_eq!(
            r.unwrap(),
            ProcessoEnviado {
                desfecho: DesfechoDoEnvio::Enviado {
                    depois: siglas(&[DESTINO]),
                    reconciliado_por: Some(falha),
                },
                ..enviado(false, &[DESTINO])
            }
        );
        assert_eq!(feitos, pedidos_da_escrita(Versao::V41, false));
    }
}

#[test]
fn recusa_explicita_mantem_o_resultado_da_releitura_sem_confirmar_o_envio() {
    for (relida, falhou) in [
        (ok(arvore(&[DESTINO], &[])), false),
        (Err(FalhaTransporte::Rede), true),
    ] {
        let (resultado, pedidos) = rodar_envio(
            DESTINO,
            false,
            true,
            respostas(Versao::V41, recusa_de_validacao(), relida),
        );
        let erro = resultado.unwrap_err();
        assert!(matches!(
            erro,
            super::ErroEnviar::EnvioRecusadoPeloSei {
                aberto_em,
                anotacao_depois: None,
                falha_da_releitura_da_anotacao: None,
                falha_do_envio: FalhaDoEnvio::Envio(
                    ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(mensagem),
                ),
                verificacao,
            } if aberto_em == siglas(&[UNIDADE])
                && mensagem == "Validação recusada."
                && if falhou {
                    matches!(verificacao.as_ref(), VerificacaoPorLeitura::LeituraFalhou(_))
                } else {
                    matches!(
                        verificacao.as_ref(),
                        VerificacaoPorLeitura::Lida(siglas) if siglas.as_slice() == [DESTINO]
                    )
                }
        ));
        assert_eq!(pedidos, pedidos_da_escrita(Versao::V41, false));
    }
}

#[test]
fn leitura_sem_o_destino_e_escrita_nao_aplicada() {
    let (r, feitos) = rodar_envio(
        DESTINO,
        false,
        true,
        respostas(
            Versao::V41,
            r302(&volta_a_arvore_do_envio()),
            ok(arvore(&[UNIDADE], &enviar())),
        ),
    );
    let erro = r.unwrap_err();
    assert!(matches!(
        erro,
        super::erro::ErroEnviar::EnvioNaoAplicado {
            aberto_em,
            depois,
            anotacao_depois: None,
            falha_do_envio: None,
        } if aberto_em == siglas(&[UNIDADE]) && depois == siglas(&[UNIDADE])
    ));
    assert_eq!(feitos, pedidos_da_escrita(Versao::V41, false));
}

#[test]
fn origem_diferente_do_pedido_e_escrita_diferente() {
    for (manter, depois) in [(false, &[UNIDADE, DESTINO][..]), (true, &[DESTINO][..])] {
        let (r, _) = rodar_envio(
            DESTINO,
            manter,
            true,
            respostas(
                Versao::V40,
                r302(&volta_a_arvore_do_envio()),
                ok(arvore(depois, &[])),
            ),
        );
        let erro = r.unwrap_err();
        assert!(matches!(
            erro,
            super::erro::ErroEnviar::SituacaoDaOrigemDiferenteDaPedidaAposEnvio {
                aberto_em,
                depois: depois_do_envio,
                anotacao_depois: None,
                falha_do_envio: None,
            } if aberto_em == siglas(&[UNIDADE]) && depois_do_envio == siglas(depois)
        ));
    }
}

#[test]
fn leitura_que_falha_e_nao_confirmado_sem_retry() {
    let (r, feitos) = rodar_envio(
        DESTINO,
        false,
        true,
        respostas(
            Versao::V41,
            Err(FalhaTransporte::Rede),
            Err(FalhaTransporte::Rede),
        ),
    );
    let erro = r.unwrap_err();
    assert!(
        matches!(
            &erro,
            super::erro::ErroEnviar::NaoConfirmadoNoEnvio { verificacao, falha_do_envio: Some(_), .. }
                if matches!(**verificacao, VerificacaoPorLeitura::LeituraFalhou(_))
        ),
        "{erro:?}"
    );
    assert_eq!(feitos, pedidos_da_escrita(Versao::V41, false));
}

#[test]
fn dois_destinos_exigem_releitura_integral() {
    for (depois, completo) in [(&[DESTINO, "OUTRA"][..], true), (&[DESTINO][..], false)] {
        let amb = ambiente();
        let roteiro = com(
            abertura(arvore(&[UNIDADE], &enviar())),
            vec![
                ok(tela_de_envio(Versao::V41, ID)),
                ok(um_destino()),
                ok(resposta_xml(&[("900", "OUTRA - Outra unidade")])),
                r302(&volta_a_arvore_do_envio()),
                ok(arvore(depois, &[])),
            ],
        );
        let (resultado, pedidos) = rodar_com(&amb, roteiro, |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &["OUTRA"],
                manter_aberto: false,
                remover_anotacoes: false,
                notificar_email: false,
                retorno_programado: None,
                reabertura_programada: None,
                confirmar: true,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        });
        if completo {
            let feito = resultado.unwrap();
            assert_eq!(feito.depois_esperado(), siglas(&[DESTINO, "OUTRA"]));
            assert_eq!(feito.depois(), Some(siglas(depois).as_slice()));
        } else {
            assert!(matches!(
                resultado,
                Err(super::ErroEnviar::EnvioNaoAplicado { .. })
            ));
        }
        let escritas: Vec<_> = pedidos
            .iter()
            .filter_map(|p| p.corpo.as_deref())
            .filter(|corpo| corpo.contains("hdnUnidades="))
            .collect();
        assert_eq!(escritas.len(), 1);
        assert_eq!(
            escritas[0],
            format!(
                "{}%A5900%B1OUTRA+-+Outra+unidade",
                corpo_do_envio(Versao::V41, false)
            )
        );
        assert_eq!(pedidos.last(), Some(&get(&url_arvore())));
    }
}

#[test]
fn segundo_destino_invalido_interrompe_sem_escrita() {
    let amb = ambiente();
    let roteiro = com(
        abertura(arvore(&[UNIDADE], &enviar())),
        vec![
            ok(tela_de_envio(Versao::V41, ID)),
            ok(um_destino()),
            ok(resposta_xml(&[])),
        ],
    );
    let (resultado, pedidos) = rodar_com(&amb, roteiro, |sessao, nup, indice, rede| {
        let pedido = super::PedidoDoEnvio {
            nup,
            unidade: None,
            para: DESTINO,
            outros: &["OUTRA"],
            manter_aberto: false,
            remover_anotacoes: false,
            notificar_email: false,
            retorno_programado: None,
            reabertura_programada: None,
            confirmar: true,
        };
        super::enviar_processo(sessao, &pedido, indice, rede)
    });
    assert!(matches!(
        resultado,
        Err(super::ErroEnviar::DestinoNaoOferecidoPeloSei { .. })
    ));
    assert!(!pedidos.iter().any(|p| {
        p.corpo
            .as_deref()
            .is_some_and(|c| c.contains("hdnUnidades="))
    }));
}

#[test]
fn grupo_exige_preservacao_das_unidades_antes_abertas() {
    for (grupo, depois, sucesso) in [
        (true, &[DESTINO][..], false),
        (true, &[DESTINO, "A"][..], true),
        (true, &[DESTINO, "A", "CONCORRENTE"][..], true),
        (false, &[DESTINO][..], true),
    ] {
        let amb = ambiente();
        let roteiro = com(
            abertura(arvore(&[UNIDADE, "A"], &enviar())),
            vec![
                ok(tela_de_envio(Versao::V41, ID)),
                ok(um_destino()),
                r302("controlador.php?acao=principal"),
                ok(arvore(depois, &[])),
            ],
        );
        let (resultado, pedidos) = rodar_com(&amb, roteiro, |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: false,
                notificar_email: false,
                retorno_programado: None,
                reabertura_programada: None,
                confirmar: true,
            };
            if grupo {
                super::enviar_processo_com_membros(
                    sessao,
                    &pedido,
                    indice,
                    rede,
                    &[(ID_DESTINO, DESTINO)],
                    None,
                )
            } else {
                super::enviar_processo(sessao, &pedido, indice, rede)
            }
        });
        if sucesso {
            let feito = resultado.unwrap();
            assert_eq!(feito.depois(), Some(siglas(depois).as_slice()));
            assert!(feito.reconciliado_por().is_some());
        } else {
            assert!(matches!(
                resultado,
                Err(super::ErroEnviar::UnidadesPreexistentesAusentesAposEnvio {
                    aberto_em,
                    depois: observado,
                    anotacao_depois: None,
                    falha_do_envio: Some(FalhaDoEnvio::RedirecionamentoNaoReconhecidoAposEnviar),
                }) if aberto_em == siglas(&[UNIDADE, "A"]) && observado == siglas(depois)
            ));
        }
        assert_eq!(pedidos, pedidos_da_escrita(Versao::V41, false));
    }
}
