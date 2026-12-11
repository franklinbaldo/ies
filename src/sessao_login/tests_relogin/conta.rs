use super::*;
use crate::sessao_login::{Credenciais, entrar_via, gravacao};

fn sessao_gravada(com_conta: bool) -> Ambiente {
    let ambiente = Ambiente::novo();
    let credenciais = Credenciais::interpretar(CREDENCIAIS).unwrap();
    gravacao::gravar(
        &ambiente.arquivos,
        ORIGEM,
        &url_vencida(),
        VENCIDO,
        com_conta.then_some(&credenciais),
    )
    .unwrap();
    ambiente
}

#[test]
fn relogin_recusa_troca_de_usuario_ou_orgao_antes_de_autenticar() {
    for credenciais in [
        "usuario=outro.usuario\nsenha=outra\norgao=ORGAO-A\n",
        "usuario=usuario.teste\nsenha=outra\norgao=ORGAO-B\n",
    ] {
        let ambiente = sessao_gravada(true);
        let marcador_antes = Ambiente::ler(&ambiente.geracao());
        assert!(!marcador_antes.contains("usuario.teste"));
        assert!(!marcador_antes.contains("ORGAO-A"));
        assert!(!marcador_antes.contains(VENCIDO));
        privado(&ambiente.credenciais, credenciais);

        let r = roteiro(vec![vec![Ok(tela_de_login())]]);
        let erro = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {}).unwrap_err();
        assert!(matches!(
            erro,
            FalhaDaLeitura::Relogin(ErroLogin::ContaConfiguradaDiferenteDaSessao)
        ));
        assert_eq!(r.borrow().sequencia(), [format!("GET {}", url_vencida())]);
        assert!(r.borrow().esgotado());
        assert_eq!(Ambiente::ler(&ambiente.geracao()), marcador_antes);
        assert_eq!(Ambiente::ler(&ambiente.arquivos.cookie).trim(), VENCIDO);
        assert_eq!(
            Ambiente::ler(&ambiente.arquivos.url_controle).trim(),
            url_vencida()
        );
    }
}

#[test]
fn relogin_aceita_senha_nova_apos_regravar_url_e_vincula_sessao_legada() {
    for com_conta in [true, false] {
        let ambiente = sessao_gravada(com_conta);
        let antes: serde_json::Value =
            serde_json::from_str(&Ambiente::ler(&ambiente.geracao())).unwrap();
        assert_eq!(antes["vinculo_da_conta"].is_string(), com_conta);
        gravacao::regravar_url_do_controle(&ambiente.arquivos, &url_do_controle(), VENCIDO)
            .unwrap();
        let regravado: serde_json::Value =
            serde_json::from_str(&Ambiente::ler(&ambiente.geracao())).unwrap();
        assert_eq!(regravado["vinculo_da_conta"], antes["vinculo_da_conta"]);
        privado(
            &ambiente.credenciais,
            "usuario=usuario.teste\nsenha=senha-nova\norgao=ORGAO-A\n",
        );

        let r = roteiro(vec![
            vec![Ok(tela_de_login())],
            login_unb(),
            vec![Ok(r200(&controle("UNIDADE-TESTE"), &[]))],
        ]);
        let (_, nota) = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {}).unwrap();
        assert_eq!(nota.unwrap().total(), 7);
        let mut esperada = vec![format!("GET {}", url_do_controle())];
        esperada.extend(sequencia_do_login());
        esperada.push(format!("GET {}", url_do_controle()));
        assert_eq!(r.borrow().sequencia(), esperada);
        assert!(r.borrow().esgotado());
        let novo: serde_json::Value =
            serde_json::from_str(&Ambiente::ler(&ambiente.geracao())).unwrap();
        assert!(novo["vinculo_da_conta"].is_string());
        assert_ne!(novo["vinculo_da_conta"], antes["vinculo_da_conta"]);
    }
}

#[test]
fn login_forcado_pode_substituir_a_conta_que_o_relogin_recusa() {
    let ambiente = sessao_gravada(true);
    let conta_nova = "usuario=outra.conta\nsenha=senha-nova\norgao=ORGAO-A\n";
    privado(&ambiente.credenciais, conta_nova);
    let mut r = Roteiro::com_falhas(login_unb());
    entrar_via(&ambiente.pedido(true), &mut r).unwrap();
    assert_eq!(r.sequencia(), sequencia_do_login());
    assert!(r.esgotado());
    let marcador: serde_json::Value =
        serde_json::from_str(&Ambiente::ler(&ambiente.geracao())).unwrap();
    assert_eq!(marcador["geracao"], 2);
    let declarada = Credenciais::interpretar(conta_nova).unwrap();
    assert_eq!(
        marcador["vinculo_da_conta"],
        declarada.vinculo_da_conta(AUTENTICADO)
    );
}

fn publicar_sessao_concorrente(ambiente: &Ambiente, cookie: &str, credenciais: &str) {
    let _trava = gravacao::travar_o_login(&ambiente.arquivos.url_controle, Duration::ZERO).unwrap();
    let credenciais = Credenciais::interpretar(credenciais).unwrap();
    gravacao::gravar(
        &ambiente.arquivos,
        ORIGEM,
        &url_do_controle(),
        cookie,
        Some(&credenciais),
    )
    .unwrap();
}

const OUTRA_CONTA: &str = "usuario=outra.conta\nsenha=senha-nova\norgao=ORGAO-A\n";

#[test]
fn relogin_reusa_geracao_concorrente_da_mesma_conta() {
    let ambiente = sessao_gravada(true);
    let r = roteiro(vec![
        vec![Ok(tela_de_login())],
        vec![Ok(r200(&controle("UNIDADE-TESTE"), &[]))],
    ]);
    let (_, nota) = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {
        publicar_sessao_concorrente(&ambiente, AUTENTICADO, CREDENCIAIS);
    })
    .unwrap();
    assert_eq!(
        nota,
        Some(NotaDoRelogin {
            relogin: false,
            antes: 1,
            releitura: 1,
        })
    );
    let r = r.into_inner();
    assert!(r.esgotado());
    assert_eq!(r.pedidos[0].cookie, VENCIDO);
    assert_eq!(r.pedidos[1].cookie, AUTENTICADO);
}

#[test]
fn relogin_recusa_geracao_concorrente_de_outra_conta() {
    let ambiente = sessao_gravada(true);
    let r = roteiro(vec![vec![Ok(tela_de_login())]]);
    let erro = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {
        publicar_sessao_concorrente(&ambiente, AUTENTICADO, OUTRA_CONTA);
    })
    .unwrap_err();
    assert!(matches!(
        erro,
        FalhaDaLeitura::Relogin(ErroLogin::Transporte(
            FalhaTransporte::ContinuidadeDaContaNaoConfirmada
        ))
    ));
    assert_eq!(r.borrow().sequencia(), [format!("GET {}", url_vencida())]);
    assert!(r.borrow().esgotado());
    assert_eq!(Ambiente::ler(&ambiente.arquivos.cookie).trim(), AUTENTICADO);
}

#[test]
fn releitura_preserva_a_conta_apos_outra_invocacao_trocar_a_unidade() {
    let ambiente = sessao_gravada(true);
    let r = roteiro(vec![
        vec![Ok(tela_de_login())],
        vec![Ok(r200(&controle("UNIDADE-NOVA"), &[]))],
    ]);
    let (unidade, nota) = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {
        let _trava =
            gravacao::travar_o_login(&ambiente.arquivos.url_controle, Duration::ZERO).unwrap();
        gravacao::regravar_url_do_controle(&ambiente.arquivos, &url_do_controle(), VENCIDO)
            .unwrap();
    })
    .unwrap();
    assert_eq!(unidade, "UNIDADE-NOVA");
    assert!(!nota.unwrap().relogin);
    assert_eq!(
        r.borrow().sequencia(),
        [
            format!("GET {}", url_vencida()),
            format!("GET {}", url_do_controle())
        ]
    );
    assert_eq!(r.borrow().pedidos[1].cookie, VENCIDO);
    assert!(r.borrow().esgotado());
}

#[test]
fn releitura_confere_o_retrato_se_houver_outra_troca_apos_liberar_a_trava() {
    let ambiente = sessao_gravada(true);
    let r = roteiro(vec![vec![Ok(tela_de_login())]]);
    let contexto = ContextoDoRelogin {
        arquivos: &ambiente.arquivos,
        credenciais: Some(&ambiente.credenciais),
        unidade_esperada: None,
        espera_do_lock: Duration::from_millis(200),
        indice: &IndiceLocal::desligado(),
    };
    let erro = crate::sessao_login::relogin::ler_com_relogin_com_oferta(
        &contexto,
        &mut Compartilhado(&r),
        &|| r.borrow().pedidos.len(),
        crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso::sessao_encerrada,
        || {
            let lido = ler_controle(&r, &ambiente.arquivos);
            if r.borrow().pedidos.len() == 1 && lido.as_ref().is_err_and(|e| e.sessao_encerrada()) {
                publicar_sessao_concorrente(&ambiente, AUTENTICADO, CREDENCIAIS);
            }
            lido
        },
        |relogado| {
            assert!(matches!(
                relogado,
                crate::sessao_login::Relogado::GeracaoJaTrocada
            ));
            publicar_sessao_concorrente(&ambiente, "PHPSESSID=terceira", OUTRA_CONTA);
            None
        },
    )
    .unwrap_err();
    assert!(matches!(
        erro,
        FalhaDaLeitura::Leitura {
            erro: crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso::Transporte(
                FalhaTransporte::ContinuidadeDaContaNaoConfirmada
            ),
            nota: Some(NotaDoRelogin {
                relogin: false,
                antes: 1,
                releitura: 0,
            }),
        }
    ));
    assert_eq!(r.borrow().sequencia(), [format!("GET {}", url_vencida())]);
    assert!(r.borrow().esgotado());
}

#[test]
fn relogin_de_sessao_legada_confere_a_conta_recém_vinculada_na_releitura() {
    let ambiente = sessao_gravada(false);
    let r = roteiro(vec![vec![Ok(tela_de_login())], login_unb()]);
    let contexto = ContextoDoRelogin {
        arquivos: &ambiente.arquivos,
        credenciais: Some(&ambiente.credenciais),
        unidade_esperada: None,
        espera_do_lock: Duration::from_millis(200),
        indice: &IndiceLocal::desligado(),
    };
    let erro = crate::sessao_login::relogin::ler_com_relogin_com_oferta(
        &contexto,
        &mut Compartilhado(&r),
        &|| r.borrow().pedidos.len(),
        crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso::sessao_encerrada,
        || ler_controle(&r, &ambiente.arquivos),
        |relogado| {
            assert!(matches!(
                relogado,
                crate::sessao_login::Relogado::LoginRealizado { .. }
            ));
            publicar_sessao_concorrente(&ambiente, "PHPSESSID=terceira", OUTRA_CONTA);
            None
        },
    )
    .unwrap_err();
    assert!(matches!(
        erro,
        FalhaDaLeitura::Leitura {
            erro: crate::pesquisa_web::erro_busca::ErroBuscaDeProcesso::Transporte(
                FalhaTransporte::ContinuidadeDaContaNaoConfirmada
            ),
            nota: Some(NotaDoRelogin {
                relogin: true,
                antes: 6,
                releitura: 0,
            }),
        }
    ));
    let mut esperada = vec![format!("GET {}", url_vencida())];
    esperada.extend(sequencia_do_login());
    assert_eq!(r.borrow().sequencia(), esperada);
    assert!(r.borrow().esgotado());
}

#[test]
fn relogin_recusa_sessao_sem_marcador_quando_cookie_desaparece_sob_a_trava() {
    let ambiente = vencida();
    let r = roteiro(vec![vec![Ok(tela_de_login())]]);
    let erro = executar(&ambiente, Some(&ambiente.credenciais), None, &r, || {
        std::fs::remove_file(&ambiente.arquivos.cookie).unwrap();
    })
    .unwrap_err();
    assert!(matches!(
        erro,
        FalhaDaLeitura::Relogin(ErroLogin::SessaoNaoConfereComMarcadorNoRelogin)
    ));
    assert_eq!(r.borrow().sequencia(), [format!("GET {}", url_vencida())]);
    assert!(r.borrow().esgotado());
}
