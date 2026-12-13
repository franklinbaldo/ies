//! RED/GREEN da prévia e das recusas antes da escrita de `processo enviar`:
//! sequências exatas de requisições (orçamento do contrato).
use super::erro::{ErroEnviar, ErroTelaDeEnvio, FalhaDaConsulta};
use super::tests_apoio::*;
use crate::arvore_processo::tests_concluir::absoluta;
use crate::arvore_processo::{ErroEnviarNaBarra, MotivoAbertoEm};
use crate::processo_concluir::tests_apoio::*;
use crate::propriedades_processo::tests_apoio::acao_da_barra;
use crate::transporte::FalhaTransporte;

fn previa_respostas(versao: Versao, aberto_em: &[&str], consulta: String) -> Vec<Resposta> {
    com(
        abertura(arvore(aberto_em, &enviar())),
        vec![ok(tela_de_envio(versao, ID)), ok(consulta)],
    )
}

#[test]
fn previa_pede_a_tela_e_a_consulta_e_nao_escreve() {
    for versao in [Versao::V40, Versao::V41] {
        for manter in [false, true] {
            let (r, feitos) = rodar_envio(
                DESTINO,
                manter,
                false,
                previa_respostas(versao, &[UNIDADE], um_destino()),
            );
            let feito = r.unwrap();
            assert_eq!(feito, previa(&[UNIDADE], manter));
            let esperado = if manter {
                siglas(&[UNIDADE, DESTINO])
            } else {
                siglas(&[DESTINO])
            };
            assert_eq!(feito.depois_esperado(), esperado);
            assert_eq!(feitos, pedidos_da_previa(versao));
        }
    }
}

type Esperado = Box<dyn Fn(&ErroEnviar) -> bool>;

#[test]
fn recusas_pela_situacao_e_pela_barra_so_com_a_abertura() {
    let casos: Vec<(Vec<&str>, Vec<String>, Esperado)> = vec![
        (
            vec!["OUTRA"],
            vazio().to_vec(),
            Box::new(
                |e: &ErroEnviar| matches!(e, ErroEnviar::ProcessoNaoAbertoNaUnidadeDaSessao { aberto_em } if *aberto_em == siglas(&["OUTRA"])),
            ),
        ),
        (
            vec!["OUTRA"],
            enviar(),
            Box::new(
                |e: &ErroEnviar| matches!(e, ErroEnviar::UnidadeDaSessaoAusenteDaSituacao { aberto_em } if *aberto_em == siglas(&["OUTRA"])),
            ),
        ),
        (
            vec![UNIDADE],
            vazio().to_vec(),
            Box::new(
                |e: &ErroEnviar| matches!(e, ErroEnviar::EnvioNaoPublicadoNaBarra { aberto_em } if *aberto_em == siglas(&[UNIDADE])),
            ),
        ),
        (
            vec!["OUTRA"],
            vec![pelo_envio(ID), pelo_envio(ID)],
            Box::new(|e: &ErroEnviar| {
                matches!(
                    e,
                    ErroEnviar::Barra(ErroEnviarNaBarra::LinksDeEnviarRepetidosNaBarra)
                )
            }),
        ),
        (
            vec!["OUTRA"],
            vec![pelo_envio("11")],
            Box::new(|e: &ErroEnviar| {
                matches!(
                    e,
                    ErroEnviar::Barra(ErroEnviarNaBarra::EnderecoDoEnvioDeOutroProcesso)
                )
            }),
        ),
        (
            vec![UNIDADE],
            vec![pelo_envio(ID), pelo_envio(ID)],
            Box::new(|e: &ErroEnviar| {
                matches!(
                    e,
                    ErroEnviar::Barra(ErroEnviarNaBarra::LinksDeEnviarRepetidosNaBarra)
                )
            }),
        ),
        (
            vec![UNIDADE],
            vec![pelo_envio("11")],
            Box::new(|e: &ErroEnviar| {
                matches!(
                    e,
                    ErroEnviar::Barra(ErroEnviarNaBarra::EnderecoDoEnvioDeOutroProcesso)
                )
            }),
        ),
    ];
    for confirmar in [false, true] {
        for (aberto_em, acoes, esperado) in &casos {
            let (r, feitos) = rodar_envio(
                DESTINO,
                false,
                confirmar,
                abertura(arvore(aberto_em, acoes)),
            );
            assert!(r.as_ref().err().is_some_and(esperado), "{r:?}");
            assert_eq!(feitos, pedidos_da_abertura());
        }
    }
}

#[test]
fn situacao_nao_lida_recusa_antes_da_tela() {
    let sobrestado = arvore(&[UNIDADE], &enviar()).replace(
        "Processo aberto somente na unidade",
        "Processo sobrestado na unidade",
    );
    let (r, feitos) = rodar_envio(DESTINO, false, true, abertura(sobrestado));
    assert!(
        matches!(
            r,
            Err(ErroEnviar::SituacaoDoProcessoNaoLidaAntesDeEnviar { .. })
        ),
        "{r:?}"
    );
    assert_eq!(feitos, pedidos_da_abertura());
    let _ = MotivoAbertoEm::RaizPublicaOSobrestamento;
}

#[test]
fn tela_recusada_custa_um_get_sem_consulta() {
    let mut pedidos = pedidos_da_abertura();
    pedidos.push(get(&url_da_tela()));
    let fora = tela_de_envio(Versao::V41, ID).replace("frmAtividadeListar", "frmOutro");
    let (r, feitos) = rodar_envio(
        DESTINO,
        false,
        true,
        com(abertura(arvore(&[UNIDADE], &enviar())), vec![ok(fora)]),
    );
    assert!(
        matches!(
            r,
            Err(ErroEnviar::TelaDeEnvio(
                ErroTelaDeEnvio::FormularioDeEnvioAusente(_)
            ))
        ),
        "{r:?}"
    );
    assert_eq!(feitos, pedidos);
    let casos: Vec<(_, Esperado)> = vec![
        (
            r302("controlador.php?acao=principal"),
            Box::new(|e: &ErroEnviar| matches!(e, ErroEnviar::TelaDaEscritaRedirecionada)),
        ),
        (
            Err(FalhaTransporte::Rede),
            Box::new(|e: &ErroEnviar| {
                matches!(e, ErroEnviar::TelaDaEscrita(FalhaTransporte::Rede))
            }),
        ),
    ];
    for (resposta, esperado) in casos {
        let respostas = com(abertura(arvore(&[UNIDADE], &enviar())), vec![resposta]);
        let (r, feitos) = rodar_envio(DESTINO, false, true, respostas);
        assert!(r.as_ref().err().is_some_and(esperado), "{r:?}");
        assert_eq!(feitos, pedidos);
    }
}

#[test]
fn consulta_ou_destino_recusados_nao_escrevem() {
    let outro = resposta_xml(&[("9", "OUTRA - Outra unidade")]);
    let dois = resposta_xml(&[("1", "TESTE_1_1 - Um"), ("2", "TESTE_1_1 - Dois")]);
    let casos: [(String, Esperado); 3] = [
        (
            outro,
            Box::new(
                |e: &ErroEnviar| matches!(e, ErroEnviar::DestinoNaoOferecidoPeloSei { oferecidos } if *oferecidos == ["OUTRA - Outra unidade"]),
            ),
        ),
        (
            dois,
            Box::new(
                |e: &ErroEnviar| matches!(e, ErroEnviar::VariosDestinosComASigla { candidatos } if *candidatos == ["TESTE_1_1 - Um", "TESTE_1_1 - Dois"]),
            ),
        ),
        (
            "<html><body>Sessão</body></html>".to_owned(),
            Box::new(|e: &ErroEnviar| {
                matches!(
                    e,
                    ErroEnviar::Consulta(FalhaDaConsulta::RespostaDoAutocompletarNaoXml)
                )
            }),
        ),
    ];
    for confirmar in [false, true] {
        for (consulta, esperado) in &casos {
            let (r, feitos) = rodar_envio(
                DESTINO,
                false,
                confirmar,
                previa_respostas(Versao::V41, &[UNIDADE], consulta.clone()),
            );
            assert!(r.as_ref().err().is_some_and(esperado), "{r:?}");
            assert_eq!(feitos, pedidos_da_previa(Versao::V41));
        }
    }
}

#[test]
fn destino_ja_aberto_e_recusa_sem_escrita() {
    let (r, feitos) = rodar_envio(
        DESTINO,
        true,
        true,
        previa_respostas(Versao::V40, &[UNIDADE, DESTINO], um_destino()),
    );
    assert!(matches!(
        r,
        Err(ErroEnviar::ProcessoJaAbertoNoDestino { aberto_em })
            if aberto_em == siglas(&[UNIDADE, DESTINO])
    ));
    assert_eq!(feitos, pedidos_da_previa(Versao::V40));
}

#[test]
fn bdd_previa_remover_anotacoes_exige_checkbox_e_nao_escreve() {
    // Dado checkbox oferecido pela tela; quando peço a opção,
    // então a prévia apresenta a escolha com a mesma consulta de destino.
    for versao in [Versao::V40, Versao::V41] {
        let amb = ambiente();
        let acoes = vec![
            pelo_envio(ID),
            acao_da_barra(&super::tests_anotacoes::link_anotacao()),
        ];
        let respostas = com(
            abertura(arvore(&[UNIDADE], &acoes)),
            vec![
                ok(tela_de_envio(versao, ID)),
                ok(super::tests_anotacoes::anotacao("", ID)),
                ok(um_destino()),
            ],
        );
        let (resultado, pedidos) = rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: true,
                notificar_email: false,
                retorno_programado: None,
                reabertura_programada: None,
                confirmar: false,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        });
        let feito = resultado.unwrap();
        assert!(feito.remover_anotacoes());
        assert_eq!(feito.anotacao_antes(), Some(false));
        let mut esperado = pedidos_da_abertura();
        esperado.push(get(&url_da_tela()));
        esperado.push(get(&absoluta(&super::tests_anotacoes::link_anotacao())));
        esperado.push(post(
            &absoluta(&autocompletar()),
            &corpo_da_consulta(versao),
        ));
        assert_eq!(pedidos, esperado);
    }
}

#[test]
fn bdd_sem_checkbox_recusa_antes_da_consulta_autocomplete() {
    // Dado uma tela sem a opção, quando solicito remoção,
    // então não há sequer o POST de consulta, muito menos escrita.
    let tela =
        tela_de_envio(Versao::V41, ID).replace(r#"name="chkSinRemoverAnotacoes""#, r#"name="""#);
    let amb = ambiente();
    let (resultado, feitos) = rodar_com(
        &amb,
        com(abertura(arvore(&[UNIDADE], &enviar())), vec![ok(tela)]),
        |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: true,
                notificar_email: false,
                retorno_programado: None,
                reabertura_programada: None,
                confirmar: false,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        },
    );
    assert!(matches!(
        resultado,
        Err(ErroEnviar::RemocaoDeAnotacoesNaoOferecida)
    ));
    let mut esperado = pedidos_da_abertura();
    esperado.push(get(&url_da_tela()));
    assert_eq!(feitos, esperado);
}

#[test]
fn grupo_divergente_recusa_confirmacao_antes_da_limpeza_ou_envio() {
    let amb = ambiente();
    let versao = Versao::V41;
    let acoes = vec![
        pelo_envio(ID),
        acao_da_barra(&super::tests_anotacoes::link_anotacao()),
    ];
    // Mesmo formulário gravável do BDD-333-03, sem checkbox de remoção.
    let tela = tela_de_envio(versao, ID).replace(r#"name="chkSinRemoverAnotacoes""#, r#"name="""#);
    let texto = "Nota";
    let anotacao = format!(
        r#"<html><form id="frmAnotacaoCadastro" method="post" action="controlador.php?acao=anotacao_registrar&acao_origem=anotacao_registrar&id_procedimento={ID}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={HASH_ACTION_ENVIO}">
        <input type="hidden" name="hdnInfraTipoPagina" value="2">
        <button type="submit" name="sbmRegistrarAnotacao" value="Salvar">Salvar</button>
        <input type="hidden" name="hdnIdProtocolo" value="{ID}">
        <textarea name="txaDescricao">{texto}</textarea>
        </form></html>"#
    );
    let respostas = com(
        abertura(arvore(&[UNIDADE], &acoes)),
        vec![
            ok(tela),
            ok(anotacao),
            ok(resposta_xml(&[("1", "TESTE_1_1 - Unidade")])),
        ],
    );
    let (resultado, pedidos) = rodar_com(&amb, respostas, |sessao, nup, indice, rede| {
        let pedido = super::PedidoDoEnvio {
            nup,
            unidade: None,
            para: DESTINO,
            outros: &[],
            manter_aberto: false,
            remover_anotacoes: true,
            notificar_email: false,
            retorno_programado: None,
            reabertura_programada: None,
            confirmar: true,
        };
        super::enviar_processo_com_membros(sessao, &pedido, indice, rede, &[("001", DESTINO)], None)
    });
    assert!(matches!(
        resultado,
        Err(ErroEnviar::IdentidadeDoMembroDivergente { id }) if id == "001"
    ));
    let mut esperado = pedidos_da_abertura();
    esperado.push(get(&url_da_tela()));
    esperado.push(get(&absoluta(&super::tests_anotacoes::link_anotacao())));
    esperado.push(post(
        &absoluta(&autocompletar()),
        &corpo_da_consulta(versao),
    ));
    assert_eq!(pedidos, esperado);
}

#[test]
fn post_derivado_com_retorno_programado_nas_duas_familias() {
    use super::PrazoRetorno;
    use super::tela::{ENVIAR_PROCESSO, campos_do_envio_com_retorno, conferir_tela_de_envio};
    use crate::arvore_processo::tests_tela::instalacao;
    use crate::formulario_web::{CodificacaoDaTela, TelaServida, derivar_submissao};
    use crate::tela_html::HtmlServido;

    let data = crate::unidade_retornos::DataCivil::ler("25/12/2026").unwrap();
    for versao in [Versao::V40, Versao::V41] {
        let html = HtmlServido::de_teste(&tela_de_envio(versao, ID));
        let tela = conferir_tela_de_envio(&html, ID).unwrap();
        let url = url_da_tela();
        let servida = TelaServida {
            url: &url,
            html: &html,
            codificacao: CodificacaoDaTela::Iso88591,
        };
        for retorno in [
            PrazoRetorno::Ate(data),
            PrazoRetorno::Dias {
                dias: 5,
                uteis: false,
            },
            PrazoRetorno::Dias {
                dias: 5,
                uteis: true,
            },
        ] {
            assert!(tela.suporta_retorno(retorno));
            let campos =
                campos_do_envio_com_retorno(&tela, &[destino()], false, false, Some(retorno));
            let pares: Vec<(&str, &str)> = campos.iter().map(|(n, v)| (*n, v.as_str())).collect();
            let s =
                derivar_submissao(&ENVIAR_PROCESSO, &instalacao(), &servida, None, &pares).unwrap();
            let corpo = String::from_utf8(s.corpo().to_vec()).unwrap();
            match (versao, retorno) {
                (Versao::V40, PrazoRetorno::Ate(_)) => {
                    assert!(
                        corpo.contains("rdoPrazo=1&txtPrazo=25%2F12%2F2026&txtDias=&"),
                        "{corpo}"
                    );
                }
                (Versao::V40, PrazoRetorno::Dias { uteis: false, .. }) => {
                    assert!(corpo.contains("rdoPrazo=2&txtPrazo=&txtDias=5&"), "{corpo}");
                    assert!(!corpo.contains("chkSinDiasUteis="), "{corpo}");
                }
                (Versao::V40, PrazoRetorno::Dias { uteis: true, .. }) => {
                    assert!(
                        corpo.contains("rdoPrazo=2&txtPrazo=&txtDias=5&chkSinDiasUteis=on&"),
                        "{corpo}"
                    );
                }
                (Versao::V41, PrazoRetorno::Ate(_)) => {
                    assert!(
                        corpo.contains("rdoPrazoRetornoProgramado=1&txtPrazoRetornoProgramado=25%2F12%2F2026&txtDiasRetornoProgramado=&"),
                        "{corpo}"
                    );
                }
                (Versao::V41, PrazoRetorno::Dias { uteis: false, .. }) => {
                    assert!(
                        corpo.contains("rdoPrazoRetornoProgramado=2&txtPrazoRetornoProgramado=&txtDiasRetornoProgramado=5&"),
                        "{corpo}"
                    );
                    assert!(
                        !corpo.contains("chkSinDiasUteisRetornoProgramado="),
                        "{corpo}"
                    );
                }
                (Versao::V41, PrazoRetorno::Dias { uteis: true, .. }) => {
                    assert!(
                        corpo.contains("rdoPrazoRetornoProgramado=2&txtPrazoRetornoProgramado=&txtDiasRetornoProgramado=5&chkSinDiasUteisRetornoProgramado=on&"),
                        "{corpo}"
                    );
                }
            }
        }
    }
}

#[test]
fn retorno_programado_ausente_recusa_antes_do_autocomplete() {
    let tela = tela_de_envio(Versao::V41, ID).replace("rdoPrazoRetornoProgramado", "rdoOutro");
    let tela = tela.replace("name=\"rdoOutro\"", "name=\"rdoPrazoReaberturaProgramada\"");
    let amb = ambiente();
    let (resultado, feitos) = rodar_com(
        &amb,
        com(abertura(arvore(&[UNIDADE], &enviar())), vec![ok(tela)]),
        |sessao, nup, indice, rede| {
            let pedido = super::PedidoDoEnvio {
                nup,
                unidade: None,
                para: DESTINO,
                outros: &[],
                manter_aberto: false,
                remover_anotacoes: false,
                notificar_email: false,
                retorno_programado: Some(super::PrazoRetorno::Dias {
                    dias: 3,
                    uteis: false,
                }),
                reabertura_programada: None,
                confirmar: true,
            };
            super::enviar_processo(sessao, &pedido, indice, rede)
        },
    );
    assert!(matches!(
        resultado,
        Err(ErroEnviar::RetornoProgramadoNaoOferecido)
    ));
    let mut esperado = pedidos_da_abertura();
    esperado.push(get(&url_da_tela()));
    assert_eq!(feitos, esperado);
}
