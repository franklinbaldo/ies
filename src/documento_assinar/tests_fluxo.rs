//! RED/GREEN do fluxo de `documento assinar`: sequências exatas de
//! requisições (orçamento do contrato: prévia 5, escrita 7 a frio por
//! `--processo`), decisão antes de escrever, um POST com a senha e a tabela
//! de reconciliação. Telas sintéticas.
use super::erro::{ErroAssinar, FalhaDoEnvio, VerificacaoDaAssinatura};
use super::tests_apoio::*;
use crate::arvore_processo::ErroAssinaturaNaArvore;
use crate::arvore_processo::{Assinante, EdicaoNaBarra};
use crate::formulario_web::ErroSubmissaoFormulario;
use crate::transporte::FalhaTransporte;

fn com(mut base: Vec<Resposta>, depois: Vec<Resposta>) -> Vec<Resposta> {
    base.extend(depois);
    base
}

fn pedidos(depois: Vec<Pedido>) -> Vec<Pedido> {
    let mut todos = pedidos_da_abertura();
    todos.extend(depois);
    todos
}

/// Abertura (3), tela do documento (5.0) e tela de assinatura.
fn ate_a_tela(arvore: String) -> Vec<Resposta> {
    com(
        abertura(arvore),
        vec![ok(tela_do_documento_50(ID, ID_DOC)), ok(tela_padrao())],
    )
}

fn pedidos_ate_a_tela() -> Vec<Pedido> {
    pedidos(vec![
        get(&url_da_tela_do_documento()),
        get(&url_de_assinar()),
    ])
}

fn pedidos_da_escrita() -> Vec<Pedido> {
    let mut todos = pedidos_ate_a_tela();
    todos.push(post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA));
    todos.push(get(&url_arvore()));
    todos
}

fn rodar_assinar_com_unidade(
    ambiente: &Ambiente,
    confirmar: bool,
    respostas: Vec<Resposta>,
) -> (Result<super::DocumentoAssinado, ErroAssinar>, Vec<Pedido>) {
    use super::{AcaoDaAssinatura, Confirmacao, PedidoDaAssinatura, assinar_documento};
    use crate::documento::NumeroDocumento;

    let credenciais = credenciais();
    rodar_com(ambiente, respostas, |sessao, processo, indice, rede| {
        let numero = NumeroDocumento::novo(DOC).unwrap();
        let acao = if confirmar {
            AcaoDaAssinatura::Confirmar(Confirmacao {
                cargo: CARGO,
                credenciais: &credenciais,
            })
        } else {
            AcaoDaAssinatura::Previa { cargo: Some(CARGO) }
        };
        let pedido = PedidoDaAssinatura {
            numero: &numero,
            unidade: Some(UNIDADE),
            processo: Some(processo),
            acao,
        };
        assinar_documento(sessao, &pedido, indice, rede)
    })
}

fn da_sessao(cargo: &str) -> Assinante {
    Assinante {
        nome: ASSINANTE.into(),
        cargo: cargo.into(),
        unidade: UNIDADE.into(),
    }
}

#[test]
fn previa_abre_as_telas_e_nao_envia() {
    let (r, feitos) = rodar_assinar(None, false, ate_a_tela(arvore_do_documento('N', &[])));
    let feito = r.unwrap();
    assert_eq!(feitos, pedidos_ate_a_tela());
    assert!(matches!(
        &feito.resultado,
        super::ResultadoDaAssinatura::Previa
    ));
    let saida = crate::documento_assinar_cli::json_de_sucesso(&feito).unwrap();
    assert_eq!(saida["confirmado"], false);
    assert_eq!(saida["alterado"], false);
    assert_eq!(saida["assinaturas_depois"], serde_json::Value::Null);
    assert_eq!(
        (feito.numero.as_str(), feito.id_documento.as_str()),
        (DOC, ID_DOC)
    );
    assert_eq!(feito.assinante, ASSINANTE);
    assert_eq!(feito.cargo, None);
    assert_eq!(feito.cargo_da_tela.as_deref(), Some(CARGO));
    assert_eq!(
        feito.cargos,
        vec![CARGO.to_owned(), "Presidente".to_owned()]
    );
    assert_eq!(feito.assinaturas, Vec::<Assinante>::new());
    assert_eq!(feito.edicao, EdicaoNaBarra::NaoAssinado);
    assert_eq!(feito.requisicoes, 5);
}

#[test]
fn previa_pela_tela_do_documento_40() {
    let respostas = com(
        abertura(arvore_do_documento('N', &[])),
        vec![ok(tela_do_documento_40(ID, ID_DOC)), ok(tela_padrao())],
    );
    let (r, feitos) = rodar_assinar(Some("Presidente"), false, respostas);
    assert_eq!(r.unwrap().cargo.as_deref(), Some("Presidente"));
    assert_eq!(feitos, pedidos_ate_a_tela());
}

#[test]
fn cargo_fora_das_opcoes_e_recusa_sem_post() {
    for confirmar in [false, true] {
        let (r, feitos) = rodar_assinar(
            Some("Assessor"),
            confirmar,
            ate_a_tela(arvore_do_documento('N', &[])),
        );
        assert_eq!(
            r,
            Err(ErroAssinar::CargoNaoOferecidoPelaTela {
                cargos: vec![CARGO.into(), "Presidente".into()]
            })
        );
        assert_eq!(feitos, pedidos_ate_a_tela());
    }
}

#[test]
fn barra_sem_assinar_para_na_abertura() {
    let arvore = arvore_assinavel(ID, ID_DOC, DOC, "", &[]);
    let (r, feitos) = rodar_assinar(Some(CARGO), true, abertura(arvore));
    assert_eq!(r, Err(ErroAssinar::AssinaturaNaoPublicadaNaBarra));
    assert_eq!(feitos, pedidos_da_abertura());
}

#[test]
fn caneta_fora_da_forma_para_na_abertura() {
    let dupla = caneta_da_sessao(CARGO).replace("\\nTESTE\",", "\\nTESTE\\nOutro\\nX\\nY\",");
    let (r, feitos) = rodar_assinar(None, false, abertura(arvore_do_documento('S', &[dupla])));
    assert_eq!(
        r,
        Err(ErroAssinar::Arvore(
            ErroAssinaturaNaArvore::AssinaturasDoDocumentoForaDaFormaObservada
        ))
    );
    assert_eq!(feitos, pedidos_da_abertura());
}

#[test]
fn ja_assinado_pela_sessao_nao_envia_nem_com_confirmar() {
    let arvore = arvore_do_documento('S', &[caneta_da_sessao("Presidente")]);
    let (r, feitos) = rodar_assinar(Some(CARGO), true, ate_a_tela(arvore));
    let feito = r.unwrap();
    assert_eq!(
        feito.resultado,
        super::ResultadoDaAssinatura::JaAssinadoPelaSessao {
            confirmacao_pedida: true
        }
    );
    let saida = crate::documento_assinar_cli::json_de_sucesso(&feito).unwrap();
    assert_eq!(saida["confirmado"], true);
    assert_eq!(saida["alterado"], false);
    assert_eq!(saida["ja_assinado_pela_sessao"], true);
    assert_eq!(feito.assinaturas, vec![da_sessao("Presidente")]);
    assert_eq!(feito.edicao, EdicaoNaBarra::Assinado);
    assert_eq!(feitos, pedidos_ate_a_tela());
}

#[test]
fn assinado_por_outro_usuario_e_recusa() {
    let outra = caneta(0, ID_DOC, "Outra Pessoa", "Presidente", "TESTE", true);
    let (r, feitos) = rodar_assinar(
        Some(CARGO),
        true,
        ate_a_tela(arvore_do_documento('S', &[outra])),
    );
    assert!(matches!(
        r,
        Err(ErroAssinar::DocumentoAssinadoPorOutroUsuario { .. })
    ));
    assert_eq!(feitos, pedidos_ate_a_tela());
}

#[test]
fn confirmar_envia_um_post_com_a_senha_e_confere_a_caneta() {
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![
            ok(resposta_aceita()),
            ok(arvore_do_documento('S', &[caneta_da_sessao(CARGO)])),
        ],
    );
    let (r, feitos) = rodar_assinar(Some(CARGO), true, respostas);
    let feito = r.unwrap();
    assert_eq!(feitos, pedidos_da_escrita());
    assert_eq!(
        feito.resultado,
        super::ResultadoDaAssinatura::Comprovada {
            assinatura_depois: da_sessao(CARGO),
            edicao_depois: EdicaoNaBarra::Assinado,
            reconciliado_por: None,
        }
    );
    assert_eq!(feito.cargo.as_deref(), Some(CARGO));
    let saida = crate::documento_assinar_cli::json_de_sucesso(&feito).unwrap();
    assert_eq!(saida["confirmado"], true);
    assert_eq!(saida["alterado"], true);
    assert_eq!(saida["edicao_depois"], "assinado");
    assert_eq!(saida["reconciliado_por_leitura"], false);
    assert_eq!(feito.requisicoes, 7);
    assert!(!format!("{feito:?}").contains(SENHA));
}

#[test]
fn indice_quente_nao_confirma_assinatura_ausente_na_arvore_relida() {
    let amb = ambiente();
    let inst = crate::instalacao::Instalacao::interpretar(ORIGEM).unwrap();
    amb.indice.registrar_processo(&inst, NUP, ID);
    amb.indice.registrar_entrada_por_id(&inst, false);
    let credenciais = credenciais();
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![ok(resposta_aceita()), ok(arvore_do_documento('N', &[]))],
    );
    let (resultado, pedidos) = rodar_com(&amb, respostas, |sessao, nup, indice, envio| {
        let numero = crate::documento::NumeroDocumento::novo(DOC).unwrap();
        let confirmar = super::Confirmacao {
            cargo: CARGO,
            credenciais: &credenciais,
        };
        let pedido = super::PedidoDaAssinatura {
            numero: &numero,
            unidade: None,
            processo: Some(nup),
            acao: super::AcaoDaAssinatura::Confirmar(confirmar),
        };
        super::assinar_documento(sessao, &pedido, indice, envio)
    });
    assert!(
        resultado.is_err(),
        "sem caneta relida não há assinatura provada"
    );
    assert_eq!(pedidos, pedidos_da_escrita());
    assert_eq!(pedidos.last(), Some(&get(&url_arvore())));
}

#[test]
fn resposta_sem_finalizar_reconciliada_pela_leitura() {
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![
            ok(tela_padrao()),
            ok(arvore_do_documento('S', &[caneta_da_sessao(CARGO)])),
        ],
    );
    let (r, feitos) = rodar_assinar(Some(CARGO), true, respostas);
    let feito = r.unwrap();
    assert_eq!(
        feito.resultado,
        super::ResultadoDaAssinatura::Comprovada {
            assinatura_depois: da_sessao(CARGO),
            edicao_depois: EdicaoNaBarra::Assinado,
            reconciliado_por: Some(FalhaDoEnvio::RespostaSemFinalizacao),
        }
    );
    let saida = crate::documento_assinar_cli::json_de_sucesso(&feito).unwrap();
    assert_eq!(saida["reconciliado_por_leitura"], true);
    assert_eq!(saida["falha_do_envio"], "RespostaSemFinalizacao");
    assert_eq!(feitos, pedidos_da_escrita());
}

#[test]
fn leitura_sem_caneta_e_assinatura_nao_aplicada() {
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![ok(tela_padrao()), ok(arvore_do_documento('N', &[]))],
    );
    let (r, feitos) = rodar_assinar(Some(CARGO), true, respostas);
    let erro = r.unwrap_err();
    assert_eq!(
        erro,
        ErroAssinar::AssinaturaNaoAplicada {
            antes: vec![],
            falha_do_envio: Some(FalhaDoEnvio::RespostaSemFinalizacao),
        }
    );
    assert_eq!(feitos, pedidos_da_escrita());
}

#[test]
fn falha_depois_do_envio_e_leitura_falha_sao_nao_confirmado_sem_retry() {
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![Err(FalhaTransporte::Rede), Err(FalhaTransporte::Rede)],
    );
    let (r, feitos) = rodar_assinar(Some(CARGO), true, respostas);
    let erro = r.unwrap_err();
    let ErroAssinar::NaoConfirmadoNaAssinatura {
        falha_do_envio,
        verificacao,
        ..
    } = &erro
    else {
        panic!("esperado efeito incerto: {erro:?}");
    };
    assert_eq!(
        falha_do_envio,
        &Some(FalhaDoEnvio::Envio(ErroSubmissaoFormulario::Transporte(
            FalhaTransporte::Rede
        )))
    );
    assert!(matches!(
        verificacao.as_ref(),
        VerificacaoDaAssinatura::LeituraFalhou(_)
    ));
    assert_eq!(feitos, pedidos_da_escrita());
    assert!(!format!("{erro:?}").contains(SENHA));
}

#[test]
fn caneta_com_outro_cargo_e_nao_confirmado() {
    let respostas = com(
        ate_a_tela(arvore_do_documento('N', &[])),
        vec![
            ok(resposta_aceita()),
            ok(arvore_do_documento('S', &[caneta_da_sessao("Presidente")])),
        ],
    );
    let (r, _) = rodar_assinar(Some(CARGO), true, respostas);
    let _erro = r.unwrap_err();
}

#[test]
fn arvore_guardada_reduz_a_previa_e_a_confirmacao_de_assinatura() {
    use super::{AcaoDaAssinatura, Confirmacao, PedidoDaAssinatura, assinar_documento};
    use crate::documento::NumeroDocumento;
    use crate::indice_local::IndiceLocal;

    let numero = NumeroDocumento::novo(DOC).unwrap();
    let credenciais = credenciais();
    let executar = |ambiente: &Ambiente, acao, respostas| {
        rodar_com(ambiente, respostas, |sessao, processo, indice, rede| {
            let pedido = PedidoDaAssinatura {
                numero: &numero,
                unidade: None,
                processo: Some(processo),
                acao,
            };
            assinar_documento(sessao, &pedido, indice, rede)
        })
    };
    let inicial = || arvore_do_documento('N', &[]);
    let assinada = || arvore_do_documento('S', &[caneta_da_sessao(CARGO)]);
    let previa = || AcaoDaAssinatura::Previa { cargo: Some(CARGO) };
    let confirmar = || {
        AcaoDaAssinatura::Confirmar(Confirmacao {
            cargo: CARGO,
            credenciais: &credenciais,
        })
    };
    let formulario = || vec![ok(tela_do_documento_50(ID, ID_DOC)), ok(tela_padrao())];

    let com_indice = ambiente();
    let (primeira, feitos) = executar(&com_indice, previa(), ate_a_tela(inicial()));
    let primeira = primeira.unwrap();
    assert_eq!(primeira.requisicoes, 5);
    assert_eq!(feitos, pedidos_ate_a_tela());

    let (quente, feitos) = executar(
        &com_indice,
        previa(),
        com(vec![ok(inicial())], formulario()),
    );
    let quente = quente.unwrap();
    assert_eq!(quente.requisicoes, 3);
    assert_eq!(feitos, pedidos_ate_a_tela()[2..]);

    let (quente, feitos) = executar(
        &com_indice,
        confirmar(),
        com(
            com(vec![ok(inicial())], formulario()),
            vec![ok(resposta_aceita()), ok(assinada())],
        ),
    );
    let quente = quente.unwrap();
    assert_eq!(quente.requisicoes, 5);
    assert_eq!(feitos, pedidos_da_escrita()[2..]);

    let mut sem_indice = ambiente();
    sem_indice.indice = IndiceLocal::desligado();
    let (previa_sem_indice, feitos) = executar(&sem_indice, previa(), ate_a_tela(inicial()));
    let previa_sem_indice = previa_sem_indice.unwrap();
    assert_eq!(previa_sem_indice.requisicoes, 5);
    assert_eq!(feitos, pedidos_ate_a_tela());
    let (fria, feitos) = executar(
        &sem_indice,
        confirmar(),
        com(
            ate_a_tela(inicial()),
            vec![ok(resposta_aceita()), ok(assinada())],
        ),
    );
    let fria = fria.unwrap();
    assert_eq!(fria.requisicoes, 7);
    assert_eq!(feitos, pedidos_da_escrita());
    assert_eq!(fria.resultado, quente.resultado);
    assert_eq!(previa_sem_indice.requisicoes + fria.requisicoes, 12);
    assert_eq!(primeira.requisicoes + quente.requisicoes, 10);
}

#[test]
fn unidade_explicita_reaproveita_arvore_fresca_na_releitura_com_ou_sem_indice() {
    use crate::indice_local::IndiceLocal;

    let inicial = || arvore_do_documento('N', &[]);
    let assinada = || arvore_do_documento('S', &[caneta_da_sessao(CARGO)]);
    let respostas = || {
        com(
            ate_a_tela(inicial()),
            vec![ok(resposta_aceita()), ok(assinada())],
        )
    };
    for indice_ligado in [false, true] {
        let mut ambiente = ambiente();
        if !indice_ligado {
            ambiente.indice = IndiceLocal::desligado();
        }
        let (resultado, feitos) = rodar_assinar_com_unidade(&ambiente, true, respostas());
        let resultado = resultado.unwrap();
        assert_eq!(resultado.requisicoes, 7, "indice_ligado={indice_ligado}");
        assert!(matches!(
            resultado.resultado,
            super::ResultadoDaAssinatura::Comprovada { assinatura_depois, .. }
                if assinatura_depois == da_sessao(CARGO)
        ));
        assert_eq!(feitos, pedidos_da_escrita());
    }

    let ambiente_quente = ambiente();
    let (previa, feitos) =
        rodar_assinar_com_unidade(&ambiente_quente, false, ate_a_tela(inicial()));
    assert_eq!(previa.unwrap().requisicoes, 5);
    assert_eq!(feitos, pedidos_ate_a_tela());

    let (quente, feitos) = rodar_assinar_com_unidade(
        &ambiente_quente,
        true,
        vec![
            ok(trabalhar()),
            ok(inicial()),
            ok(tela_do_documento_50(ID, ID_DOC)),
            ok(tela_padrao()),
            ok(resposta_aceita()),
            ok(assinada()),
        ],
    );
    assert_eq!(quente.unwrap().requisicoes, 6);
    assert_eq!(
        feitos,
        [
            get(&absoluta(&trabalhar_controle(ID))),
            get(&url_arvore()),
            get(&url_da_tela_do_documento()),
            get(&url_de_assinar()),
            post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA),
            get(&url_arvore()),
        ]
    );
}

#[test]
fn releitura_de_unidade_explicita_recusada_refaz_abertura_pelo_trabalho() {
    let ambiente = {
        let mut ambiente = ambiente();
        ambiente.indice = crate::indice_local::IndiceLocal::desligado();
        ambiente
    };
    let inicial = arvore_do_documento('N', &[]);
    let sem_raiz = "<html><body>Árvore indisponível</body></html>".to_owned();
    let assinada = arvore_do_documento('S', &[caneta_da_sessao(CARGO)]);
    let respostas = com(
        ate_a_tela(inicial),
        vec![
            ok(resposta_aceita()),
            ok(sem_raiz),
            ok(trabalhar()),
            ok(assinada),
        ],
    );
    let (resultado, feitos) = rodar_assinar_com_unidade(&ambiente, true, respostas);
    let resultado = resultado.unwrap();
    assert_eq!(resultado.requisicoes, 9);
    assert!(matches!(
        resultado.resultado,
        super::ResultadoDaAssinatura::Comprovada { assinatura_depois, .. }
            if assinatura_depois == da_sessao(CARGO)
    ));
    let mut esperados = pedidos_ate_a_tela();
    esperados.push(post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA));
    esperados.push(get(&url_arvore()));
    esperados.push(get(&absoluta(&trabalhar_controle(ID))));
    esperados.push(get(&url_arvore()));
    assert_eq!(feitos, esperados);
    assert_eq!(
        feitos
            .iter()
            .filter(|pedido| {
                pedido.metodo == "POST" && pedido.url.contains("acao=documento_assinar")
            })
            .count(),
        1
    );
}

#[test]
fn assinatura_por_numero_rele_arvore_sem_repetir_a_abertura() {
    use super::{AcaoDaAssinatura, Confirmacao, PedidoDaAssinatura, assinar_documento};
    use crate::arvore_processo::tests_conteudo::src_da_arvore_do_documento;
    use crate::arvore_processo::tests_tela::tela_do_processo;
    use crate::documento::NumeroDocumento;
    use crate::indice_local::IndiceLocal;

    let escopo = "infra_sistema=100000100&infra_unidade_atual=110000001";
    let pesquisa = format!(
        "controlador.php?acao=protocolo_pesquisa_rapida&{escopo}&infra_hash={}",
        "b".repeat(64)
    );
    let trabalho = format!(
        "controlador.php?acao=procedimento_trabalhar&acao_origem=protocolo_pesquisa_rapida&id_documento={ID_DOC}&{escopo}&infra_hash={}",
        "c".repeat(64)
    );
    let formulario = format!(
        "<form id=\"frmProtocoloPesquisaRapida\" method=\"post\" action=\"{pesquisa}\">\
         <input type=\"text\" id=\"txtPesquisaRapida\" name=\"txtPesquisaRapida\"></form>"
    );
    let controle_com_pesquisa = controle().replace("</body>", &format!("{formulario}</body>"));
    let arvore = src_da_arvore_do_documento(ID, ID_DOC);
    let tela = tela_do_processo(UNIDADE, std::slice::from_ref(&arvore));
    let respostas = vec![
        ok(controle_com_pesquisa),
        r302(&trabalho),
        ok(tela),
        ok(arvore_do_documento('N', &[])),
        ok(tela_do_documento_50(ID, ID_DOC)),
        ok(tela_padrao()),
        ok(resposta_aceita()),
        ok(arvore_do_documento('S', &[caneta_da_sessao(CARGO)])),
    ];
    let mut ambiente = ambiente();
    ambiente.indice = IndiceLocal::desligado();
    let (resultado, pedidos) = rodar_com(&ambiente, respostas, |sessao, _, indice, rede| {
        let numero = NumeroDocumento::novo(DOC).unwrap();
        let credenciais = credenciais();
        let pedido = PedidoDaAssinatura {
            numero: &numero,
            processo: None,
            unidade: None,
            acao: AcaoDaAssinatura::Confirmar(Confirmacao {
                cargo: CARGO,
                credenciais: &credenciais,
            }),
        };
        assinar_documento(sessao, &pedido, indice, rede)
    });
    let resultado = resultado.unwrap();
    assert_eq!(resultado.requisicoes, 8);
    assert!(matches!(
        resultado.resultado,
        super::ResultadoDaAssinatura::Comprovada { assinatura_depois, .. }
            if assinatura_depois == da_sessao(CARGO)
    ));
    assert_eq!(
        pedidos,
        [
            get(&url_controle()),
            post(&absoluta(&pesquisa), &format!("txtPesquisaRapida={DOC}")),
            get(&absoluta(&trabalho)),
            get(&absoluta(&arvore)),
            get(&url_da_tela_do_documento()),
            get(&url_de_assinar()),
            post(&absoluta(&action_de_assinar()), CORPO_DA_ASSINATURA),
            get(&absoluta(&arvore)),
        ]
    );
}
