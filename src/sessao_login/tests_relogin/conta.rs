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
