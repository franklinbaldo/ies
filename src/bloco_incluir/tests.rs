//! `frmBlocoEscolher` da cassette `bloco-incluir-anotar-retirar-unb`
//! (interação 24), com `infra_hash` e hash dos itens sintéticos.
use super::*;
use crate::tela_html::HtmlServido;

const TELA_UNB: &str = include_str!("tela_unb.html");

#[test]
fn tela_da_unb_oferece_blocos_e_documentos_do_processo() {
    let tela = ler_tela_de_escolha(&HtmlServido::de_teste(TELA_UNB)).unwrap();
    assert_eq!(tela.blocos, ["2195", "2135", "2093", "2092", "1485"]);
    assert_eq!(
        tela.documentos
            .iter()
            .map(|d| d.numero.as_str())
            .collect::<Vec<_>>(),
        ["0011392", "0011393"]
    );
    assert_eq!(tela.documentos[0].nome, "chkDocumentosItem0");
    assert_eq!(tela.documentos[1].id, "50692");
}

#[test]
fn sem_formulario_ou_com_selecao_repetida_e_recusa() {
    assert!(matches!(
        ler_tela_de_escolha(&HtmlServido::de_teste("<html><body></body></html>")),
        Err(ErroIncluir::FormularioDeEscolherBlocoAusente)
    ));
    let repetida = HtmlServido::de_teste(&TELA_UNB.replacen(
        "</form>",
        "<select id=\"selBloco\" name=\"selBloco\"></select></form>",
        1,
    ));
    assert!(matches!(
        ler_tela_de_escolha(&repetida),
        Err(ErroIncluir::SelecoesDeBlocoRepetidas)
    ));
}

#[test]
fn opcao_de_bloco_fora_da_forma_e_recusa() {
    let tela = HtmlServido::de_teste(&TELA_UNB.replacen("value=\"2195\"", "value=\"2195a\"", 1));
    assert!(ler_tela_de_escolha(&tela).is_err());
}

#[test]
fn recusa_explicita_nao_vira_sucesso_com_releitura_compativel_e_preserva_causa() {
    let causa = ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(
        "Documento recusado pela validação".into(),
    );
    let erro = conferir_resultado_post(RespostaDaInclusao::Recusada(causa), Ok(true))
        .expect_err("a recusa explícita não é anulada por uma mudança concorrente");
    assert!(matches!(
        erro,
        ErroIncluir::RecusaDoSeiNaInclusao {
            causa: ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(ref mensagem),
            releitura: Ok(PresencaRelida::DocumentoObservado),
        } if mensagem == "Documento recusado pela validação"
    ));
}

#[test]
fn recusa_explicita_preserva_tambem_falha_da_releitura() {
    let causa = ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei("Recusado".into());
    let erro = conferir_resultado_post(
        RespostaDaInclusao::Recusada(causa),
        Err(FalhaLeitura::NaoConfirmado),
    )
    .expect_err("a releitura falha sem converter o resultado em sucesso");
    assert!(matches!(
        erro,
        ErroIncluir::RecusaDoSeiNaInclusao {
            causa: ErroSubmissaoFormulario::ValidacaoRecusadaPeloSei(ref mensagem),
            releitura: Err(ref falha),
        } if mensagem == "Recusado" && matches!(**falha, FalhaLeitura::NaoConfirmado)
    ));
}
