use crate::tela_html::HtmlServido;

#[test]
fn detalhe_direto_exige_sigla_publicada_e_igual_a_unidade_observada() {
    let exata = HtmlServido::de_teste("<a id='lnkInfraUnidade'>TESTE</a>");
    let ausente = HtmlServido::de_teste("<p>Detalhe do grupo</p>");
    let divergente = HtmlServido::de_teste("<a id='lnkInfraUnidade'>OUTRA</a>");

    assert!(super::unidade_publicada(&exata, "TESTE"));
    assert!(!super::unidade_publicada(&ausente, "TESTE"));
    assert!(!super::unidade_publicada(&divergente, "TESTE"));
}
