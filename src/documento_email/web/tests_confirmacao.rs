use super::*;
use crate::formulario_web::{ErroSubmissaoFormulario, Redirecionamento302, RespostaDoEnvio};
use crate::historico_processo::{AndamentosLidos, TipoDoHistorico};
use crate::processo::Andamento;
use crate::transporte::FalhaTransporte;

fn historico(itens: Vec<Andamento>) -> AndamentosLidos {
    AndamentosLidos {
        tipo: TipoDoHistorico::Completo,
        total_declarado: u64::try_from(itens.len()).unwrap(),
        itens,
    }
}

fn andamento(descricao: &str) -> Andamento {
    Andamento {
        ocorrido_em: "10/12/2026 12:00:00".to_owned(),
        unidade: Some("TESTE".to_owned()),
        usuario: Some("usuario".to_owned()),
        descricao: descricao.to_owned(),
    }
}

fn historico_com_envio() -> AndamentosLidos {
    historico(vec![andamento(
        "Envio de correspondência eletrônica 42 ao destinatário",
    )])
}

#[test]
fn recusa_explicita_preserva_mensagem_sem_indicar_efeito_incerto() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
            "Destinatário recusado.".to_owned(),
        )),
        historico(Vec::new()),
        historico(Vec::new()),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailRecusadoPeloSei"), "{texto}");
    assert!(texto.contains("Destinatário recusado."), "{texto}");
    assert!(!texto.contains("EnvioDeEmailIncerto"), "{texto}");
}

#[test]
fn recusa_explicita_com_historico_alterado_nao_vira_recibo() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
            "Destinatário recusado.".to_owned(),
        )),
        historico(Vec::new()),
        historico_com_envio(),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailIncerto"), "{texto}");
    assert!(texto.contains("EnvioDeEmailRecusadoPeloSei"), "{texto}");
    assert!(texto.contains("Destinatário recusado."), "{texto}");
}

#[test]
fn falha_de_rede_permanece_incerta_mesmo_com_novo_andamento() {
    let erro = conferir_envio_e_historico(
        Err(ErroSubmissaoFormulario::Transporte(FalhaTransporte::Rede)),
        historico(Vec::new()),
        historico_com_envio(),
    )
    .unwrap_err();

    let texto = format!("{erro:#}");
    assert!(texto.contains("EnvioDeEmailIncerto"), "{texto}");
    assert!(!texto.contains("Envio de correspondência eletrônica 42"));
}

#[test]
fn resposta_ambigua_nao_vira_recibo_apenas_pelo_historico() {
    let resposta = RespostaDoEnvio::Redirecionamento(Redirecionamento302::sintetico(
        Some("controlador.php?acao=procedimento_trabalhar"),
        "https://sei.exemplo.test/sei/controlador.php?acao=documento_enviar_email",
    ));
    let erro =
        conferir_envio_e_historico(Ok(resposta), historico(Vec::new()), historico_com_envio())
            .unwrap_err();

    assert!(format!("{erro:#}").contains("EnvioDeEmailIncerto"));
}

#[test]
fn resposta_aceita_e_novo_andamento_preservam_o_recibo() {
    let resposta = RespostaDoEnvio::Html(crate::tela_html::HtmlServido::de_teste(
        r"<html><script>alert('E-mail enviado.\n\nVerifique posteriormente a caixa postal da unidade');</script></html>",
    ));
    let id = conferir_envio_e_historico(Ok(resposta), historico(Vec::new()), historico_com_envio())
        .unwrap();

    assert_eq!(id, "42");
}
