use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::conferir_endereco_relativo;
use crate::consulta_do_controlador::id_decimal_do_controlador;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore, javascript::visitar_codigo};
use anyhow::{Context as _, ensure};

pub(super) struct Destino {
    pub(super) url: String,
    pub(super) id: String,
}

pub(super) fn destino(
    instalacao: &Instalacao,
    html: &HtmlServido,
    origem: &str,
) -> anyhow::Result<Destino> {
    const PREFIXO: &str = "window.parent.parent.document.location.href = '";
    let dom = arvore(html);
    let mut urls = Vec::new();
    for script in dom.elementos("script").filter(|e| !e.presente("src")) {
        let texto = script.texto();
        if !texto.contains(PREFIXO) {
            continue;
        }
        visitar_codigo(&texto, |pos, atual, _, _| {
            if atual == 'w'
                && let Some(resto) = texto.get(pos..)?.strip_prefix(PREFIXO)
            {
                let (url, _) = resto.split_once("';")?;
                urls.push(url.to_owned());
            }
            Some(())
        })
        .context("ScriptDeDuplicacaoNaoReconhecido")?;
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("IdentidadeNovaAusenteOuAmbigua");
    };
    let id = id_decimal_do_controlador(url, "id_procedimento")?;
    ensure!(id != origem, "DuplicacaoRetornouOrigem");
    let url = conferir_endereco_relativo(instalacao, url, AcaoDoSei::ProcedimentoTrabalhar, id)?;
    Ok(Destino {
        url,
        id: id.to_owned(),
    })
}

#[cfg(test)]
pub(super) fn id_novo(
    instalacao: &Instalacao,
    html: &HtmlServido,
    origem: &str,
) -> anyhow::Result<String> {
    destino(instalacao, html, origem).map(|novo| novo.id)
}

#[test]
fn aceite_exige_identidade_distinta_e_script_unico() {
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    let url = format!(
        "controlador.php?acao=procedimento_trabalhar&id_procedimento=013&infra_hash={}",
        "a".repeat(64)
    );
    let script = format!("<script>window.parent.parent.document.location.href = '{url}';</script>");
    assert_eq!(
        id_novo(&instalacao, &HtmlServido::de_teste(&script), "13").unwrap(),
        "013"
    );
    assert!(id_novo(&instalacao, &HtmlServido::de_teste(&script), "013").is_err());
    for invalido in [
        format!("{script}{script}"),
        script.replace("controlador.php", "https://outro.test/controlador.php"),
        script.replace("procedimento_trabalhar", "procedimento_duplicar"),
        script.replace("<script>", "<script>//"),
        "<html></html>".to_owned(),
    ] {
        assert!(id_novo(&instalacao, &HtmlServido::de_teste(&invalido), "13").is_err());
    }
}
