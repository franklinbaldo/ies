//! RED/GREEN da tela "Conclusão de Processo" (lista fechada de controles,
//! opção e processo), do corpo derivado pelo primitivo e do 302 esperado.
//! Telas sintéticas na forma das cinco instalações 4.1/5.0.
use super::tela::{
    CAMPOS_DO_ENVIO, CONCLUIR_PROCESSO, conferir_tela_de_conclusao, redirecionamento_esperado,
};
use super::tests_apoio::*;
use crate::arvore_processo::tests_tela::instalacao;
use crate::formulario_web::{CodificacaoDaTela, TelaServida, derivar_submissao};
use crate::tela_html::HtmlServido;

fn conferir(html: &str) -> Result<(), super::erro::ErroTelaDeConclusao> {
    conferir_tela_de_conclusao(&HtmlServido::de_teste(html), ID)
}

#[test]
fn tela_observada_passa_e_o_corpo_e_o_do_navegador() {
    let html = tela_de_conclusao(ID);
    assert_eq!(conferir(&html), Ok(()));
    let url = absoluta(&link_de_concluir(ID));
    let tela = TelaServida {
        url: &url,
        html: &HtmlServido::de_teste(&html),
        codificacao: CodificacaoDaTela::Iso88591,
    };
    let submissao = derivar_submissao(
        &CONCLUIR_PROCESSO,
        &instalacao(),
        &tela,
        Some(UNIDADE),
        &CAMPOS_DO_ENVIO,
    )
    .unwrap();
    assert_eq!(submissao.url(), absoluta(&action_de_concluir()));
    assert_eq!(
        String::from_utf8(submissao.corpo().to_vec()).unwrap(),
        CORPO_DA_CONCLUSAO
    );
}

#[test]
fn controle_fora_da_lista_e_recusado() {
    let html = tela_de_conclusao(ID);
    let extra = html.replace(
        "</form>",
        "<input type=\"text\" name=\"txtMotivo\" value=\"\" /></form>",
    );
    assert_eq!(
        conferir(&extra),
        Err(super::erro::ErroTelaDeConclusao::CampoNaoPrevistoNaTelaDeConclusao)
    );
    let oculto = html.replace(
        "</form>",
        "<input type=\"hidden\" name=\"hdnOutro\" value=\"1\" /></form>",
    );
    assert_eq!(
        conferir(&oculto),
        Err(super::erro::ErroTelaDeConclusao::CampoNaoPrevistoNaTelaDeConclusao)
    );
    // Botão `button` e controle desabilitado não participam do envio.
    let neutros = html.replace(
        "</form>",
        "<button type=\"button\" name=\"btnX\">x</button><input type=\"text\" name=\"txtY\" disabled=\"disabled\" /></form>",
    );
    assert_eq!(conferir(&neutros), Ok(()));
}

#[test]
fn sem_formulario_de_outro_processo_ou_sem_somente_concluir() {
    assert_eq!(
        conferir("<html><body></body></html>"),
        Err(
            super::erro::ErroTelaDeConclusao::FormularioDeConclusaoAusente(
                crate::formulario_web::ErroSubmissaoFormulario::FormularioAusenteNaTela
            )
        )
    );
    assert_eq!(
        conferir_tela_de_conclusao(&HtmlServido::de_teste(&tela_de_conclusao("11")), ID),
        Err(super::erro::ErroTelaDeConclusao::TelaDeConclusaoDeOutroProcesso)
    );
    let html = tela_de_conclusao(ID);
    let desmarcada = html.replace("value=\"S\" checked=\"checked\"", "value=\"S\"");
    assert_eq!(
        conferir(&desmarcada),
        Err(super::erro::ErroTelaDeConclusao::OpcaoSomenteConcluirNaoMarcada)
    );
    let agendar = desmarcada.replace("value=\"V\" ", "value=\"V\" checked=\"checked\" ");
    assert_eq!(
        conferir(&agendar),
        Err(super::erro::ErroTelaDeConclusao::OpcaoSomenteConcluirNaoMarcada)
    );
    let sem_s = html.replace(
        "value=\"S\" checked=\"checked\"",
        "value=\"X\" checked=\"checked\"",
    );
    assert_eq!(
        conferir(&sem_s),
        Err(super::erro::ErroTelaDeConclusao::OpcaoSomenteConcluirNaoMarcada)
    );
}

#[test]
fn reabertura_preenchida_ou_processo_selecionado_e_recusa() {
    let html = tela_de_conclusao(ID);
    for preenchida in [
        html.replace(
            "value=\"1\" class=\"infraRadio\"/>",
            "value=\"1\" class=\"infraRadio\" checked=\"checked\"/>",
        ),
        html.replace(
            "class=\"infraText\" value=\"\" tabindex=\"505\"",
            "class=\"infraText\" value=\"01/01/2027\" tabindex=\"505\"",
        ),
        html.replace(
            "class=\"infraCheckbox\"  tabindex",
            "class=\"infraCheckbox\" checked=\"checked\" tabindex",
        ),
        html.replace(
            &format!("<option value=\"{ID}\">"),
            &format!("<option value=\"{ID}\" selected=\"selected\">"),
        ),
    ] {
        assert_eq!(
            conferir(&preenchida),
            Err(super::erro::ErroTelaDeConclusao::TelaDeConclusaoComReaberturaPreenchida)
        );
    }
}

#[test]
fn redirecionamento_esperado_so_para_a_arvore_ou_o_controle_desta_conclusao() {
    let post = absoluta("controlador.php?acao=procedimento_concluir");
    let esperado = |l: Option<&str>, id: &str| redirecionamento_esperado(l, &post, id);
    let arvore = volta_a_arvore();
    assert!(esperado(Some(&arvore), ID));
    // A forma gravada é a relativa; no host e na pasta do POST, `http://`
    // (medido pelo Todos no GO, issue #766) ou `https://`, é o mesmo
    // controlador. Outro host não é.
    assert!(esperado(Some(&absoluta(&arvore)), ID));
    assert!(esperado(
        Some(&absoluta(&arvore).replacen("https://", "http://", 1)),
        ID
    ));
    assert!(!esperado(
        Some(&absoluta(&arvore).replacen("sei.exemplo.gov.br", "outro.exemplo.gov.br", 1)),
        ID
    ));
    let principal = arvore.replace("acao=arvore_visualizar", "acao=principal");
    assert!(esperado(Some(&principal), ID));
    assert!(!esperado(None, ID));
    assert!(!esperado(Some(&arvore), "11"));
    let outra_origem = arvore.replace("acao_origem=procedimento_concluir", "acao_origem=x");
    assert!(!esperado(Some(&outra_origem), ID));
    let outro_destino = arvore.replace("acao=arvore_visualizar", "acao=procedimento_controlar");
    assert!(!esperado(Some(&outro_destino), ID));
    assert!(!esperado(
        Some("https://sip.exemplo.gov.br/sip/login.php"),
        ID
    ));
}

#[test]
fn reabertura_programada_na_tela_deriva_rdo_concluir_v_e_campos() {
    use super::tela::{campos_do_envio_com_reabertura, conferir_tela_de_conclusao_com_reabertura};
    use crate::processo_prazo::PrazoProgramado;
    use crate::unidade_retornos::DataCivil;

    let html = tela_de_conclusao(ID);
    let tela =
        conferir_tela_de_conclusao_com_reabertura(&HtmlServido::de_teste(&html), ID).unwrap();
    let data = DataCivil::ler("30/12/2026").unwrap();
    assert!(tela.suporta_reabertura(PrazoProgramado::Ate(data)));
    assert!(tela.suporta_reabertura(PrazoProgramado::Dias {
        dias: 5,
        uteis: true,
    }));
    let campos_data = campos_do_envio_com_reabertura(&tela, Some(PrazoProgramado::Ate(data)));
    assert_eq!(
        campos_data,
        [
            ("rdoConcluir", "V".to_owned()),
            ("rdoPrazoReaberturaProgramada", "1".to_owned()),
            ("txtPrazoReaberturaProgramada", "30/12/2026".to_owned()),
            ("txtDiasReaberturaProgramada", String::new()),
        ]
    );
    let campos_dias = campos_do_envio_com_reabertura(
        &tela,
        Some(PrazoProgramado::Dias {
            dias: 5,
            uteis: true,
        }),
    );
    assert_eq!(
        campos_dias,
        [
            ("rdoConcluir", "V".to_owned()),
            ("rdoPrazoReaberturaProgramada", "2".to_owned()),
            ("txtPrazoReaberturaProgramada", String::new()),
            ("txtDiasReaberturaProgramada", "5".to_owned()),
            ("chkSinDiasUteisReaberturaProgramada", "on".to_owned()),
        ]
    );

    let sem_agendar = html.replace("value=\"V\"", "value=\"V\" disabled=\"disabled\"");
    let tela_sem =
        conferir_tela_de_conclusao_com_reabertura(&HtmlServido::de_teste(&sem_agendar), ID)
            .unwrap();
    assert!(!tela_sem.suporta_reabertura(PrazoProgramado::Ate(data)));
}
