//! Endereço do nó de documento publicado na árvore.
use super::endereco::conferir_endereco_relativo_por;
use super::literais::{Literal, ler_declaracao};
use crate::acao_do_sei::AcaoDoSei;
use crate::instalacao::Instalacao;
use anyhow::{Result, ensure};

pub(crate) fn tela_do_no_do_documento(
    instalacao: &Instalacao,
    html: &str,
    processo: &str,
    documento: &str,
) -> Result<String> {
    let mut achados = Vec::new();
    for linha in html.split('\n') {
        let Some((_, argumentos)) = ler_declaracao(linha)? else {
            continue;
        };
        if let [
            Literal::Texto(tipo),
            Literal::Texto(no),
            Literal::Texto(pai),
            Literal::Texto(href),
            ..,
        ] = argumentos.as_slice()
            && tipo == "DOCUMENTO"
            && no == documento
        {
            ensure!(pai == processo, "Nó de outro processo");
            achados.push(href.clone());
        }
    }
    let [href] = achados.as_slice() else {
        anyhow::bail!("Tela do nó do documento ausente ou ambígua");
    };
    let acao = AcaoDoSei::ArvoreVisualizar;
    conferir_endereco_relativo_por(instalacao, href, acao, "id_documento", documento)?;
    Ok(conferir_endereco_relativo_por(
        instalacao,
        href,
        acao,
        "id_procedimento",
        processo,
    )?)
}
