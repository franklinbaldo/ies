use super::*;
use crate::formulario_web::{
    derivar_submissao,
    tests::{instalacao, tela_iso},
};
use crate::propriedades_processo::tests_apoio::{
    link_das_propriedades, tela_das_propriedades, tela_restrita,
};
use crate::tela_html::HtmlServido;

fn corpo(html: &str) -> String {
    let html = HtmlServido::de_teste(html);
    let pares = pares_de_alteracao(&html, "Nova descrição & café", None, None, None, None, None)
        .unwrap();
    let refs: Vec<_> = pares.iter().map(|(n, v)| (*n, v.as_str())).collect();
    let url = format!(
        "https://sei.exemplo.gov.br/sei/{}",
        link_das_propriedades(crate::acao_do_sei::AcaoDoSei::ProcedimentoAlterar, "10")
    );
    let sub = derivar_submissao(
        &ALTERAR_CADASTRO,
        &instalacao(),
        &tela_iso(&url, &html),
        None,
        &refs,
    )
    .unwrap();
    String::from_utf8(sub.corpo().to_vec()).unwrap()
}

#[test]
fn derivacao_nao_usa_projecao_normalizada_da_lupa() {
    let html = tela_das_propriedades("00001.000001/2026-01", "10");
    for (rotulo, codificado) in [
        ("Pessoa Sintetica A", "Pessoa+Sintetica+A"),
        ("Pessoa&nbsp;Sintetica A", "Pessoa%A0Sintetica+A"),
        ("Pessoa  Sintetica A", "Pessoa++Sintetica+A"),
        ("Pessoa\nSintetica A", "Pessoa%0ASintetica+A"),
    ] {
        let variante = html.replace("Pessoa Sintetica A", rotulo);
        let corpo = corpo(&variante);
        let esperado =
            format!("hdnInteressadosProcedimento=301%B1{codificado}%A5302%B1Entidade+Sintetica+B");
        assert!(corpo.split('&').any(|par| par == esperado));
    }
}

#[test]
fn publica_e_restrita_preservam_controles() {
    let nup = "00001.000001/2026-01";
    let publica = corpo(&tela_das_propriedades(nup, "10"));
    for par in [
        "txtDescricao=Nova+descri%E7%E3o+%26+caf%E9",
        "txaObservacoes=Observa%E7%E3o+sint%E9tica",
        "selTipoProcedimento=100000002",
        "hdnAssuntos=2001%B1000.01+-+Assunto+sint%E9tico+um",
        "hdnInteressadosProcedimento=301%B1Pessoa+Sintetica+A%A5302%B1Entidade+Sintetica+B",
        "hdnFlagProcedimentoCadastro=2",
        "rdoNivelAcesso=0",
        "selGrauSigilo=null",
        "txtAssunto=",
        "txtInteressadoProcedimento=",
        "txtInteressadoUsuario=",
    ] {
        assert!(publica.split('&').any(|p| p == par), "par ausente: {par}");
    }
    for nome in [
        "selHipoteseLegal",
        "btnSalvar",
        "selAssuntos",
        "selInteressadosProcedimento",
        "hdnInfraPrefixoCookie",
    ] {
        assert!(
            !publica
                .split('&')
                .any(|p| p.starts_with(&format!("{nome}=")))
        );
    }
    let restrita = corpo(&tela_restrita(nup, "10"));
    assert!(restrita.split('&').any(|p| p == "rdoNivelAcesso=1"));
    assert!(restrita.split('&').any(|p| p == "selHipoteseLegal=7"));
    let placeholder = tela_das_propriedades(nup, "10").replace(
        "<select id=\"selHipoteseLegal\" name=\"selHipoteseLegal\" class=\"infraSelect\">\n</select>",
        "<select id=\"selHipoteseLegal\" name=\"selHipoteseLegal\" class=\"infraSelect\"><option value=\"null\">&nbsp;</option></select>");
    assert!(
        corpo(&placeholder)
            .split('&')
            .any(|p| p == "selHipoteseLegal=null")
    );
}

const CASOS_OBSERVACAO: [(&str, &str, &str); 9] = [
    ("", "", ""),
    (
        "\nObservação sintética",
        "Observação sintética",
        "Observa%E7%E3o+sint%E9tica",
    ),
    ("\n\nA", "\nA", "%0D%0AA"),
    ("\nA\nB", "A\nB", "A%0D%0AB"),
    ("\nA\n", "A\n", "A%0D%0A"),
    ("\nA\n\nB", "A\n\nB", "A%0D%0A%0D%0AB"),
    ("\nA%0A&amp;+\né", "A%0A&+\né", "A%250A%26%2B%0D%0A%E9"),
    ("\nA&#13;B", "A\rB", "A%0D%0AB"),
    ("\nA&#13;&#10;B", "A\r\nB", "A%0D%0AB"),
];

fn html_com_observacao(servido: &str) -> String {
    let html = tela_das_propriedades("00001.000001/2026-01", "10");
    let ancora = "\nObservação sintética</textarea>";
    assert_eq!(html.matches(ancora).count(), 1);
    html.replacen(ancora, &format!("{servido}</textarea>"), 1)
}

fn observacao_codificada(html: &str) -> String {
    let derivado = corpo(html);
    let mut valores = derivado
        .split('&')
        .filter_map(|par| par.strip_prefix("txaObservacoes="));
    let valor = valores.next().expect("txaObservacoes ausente");
    assert!(valores.next().is_none(), "txaObservacoes repetido");
    valor.to_owned()
}

#[test]
fn observacoes_dom_independentes_do_wire() {
    for (servido, dominio, _) in CASOS_OBSERVACAO {
        let html = html_com_observacao(servido);
        let lidas = ler_propriedades(
            &HtmlServido::de_teste(&html),
            "00001.000001/2026-01",
            "10",
            FonteDasPropriedades::Alterar,
        )
        .unwrap();
        assert_eq!(lidas.observacoes, dominio, "{servido:?}");
    }
}

#[test]
fn observacoes_wire_controles_sem_lf() {
    for &(servido, _, wire) in &CASOS_OBSERVACAO[..2] {
        assert_eq!(
            observacao_codificada(&html_com_observacao(servido)),
            wire,
            "{servido:?}"
        );
    }
}

#[test]
fn observacoes_wire_preserva_quebras_e_percentual_literal() {
    let casos = &CASOS_OBSERVACAO[2..];
    let obtidos: Vec<_> = casos
        .iter()
        .map(|(servido, _, _)| observacao_codificada(&html_com_observacao(servido)))
        .collect();
    let esperados: Vec<_> = casos.iter().map(|(_, _, wire)| wire.to_string()).collect();
    assert_eq!(obtidos, esperados);
}

#[test]
fn derivacao_preserva_hidden_nao_reescrito() {
    let html = tela_das_propriedades("00001.000001/2026-01", "10");
    let ancora = "name=\"hdnContatoObject\" value=\"\"";
    assert_eq!(html.matches(ancora).count(), 1);
    let variante = html.replacen(ancora, "name=\"hdnContatoObject\" value=\"A&#10;B\"", 1);
    let derivado = corpo(&variante);
    let pares: Vec<_> = derivado
        .split('&')
        .filter(|par| par.starts_with("hdnContatoObject="))
        .collect();
    assert_eq!(pares, ["hdnContatoObject=A%0AB"]);
}
