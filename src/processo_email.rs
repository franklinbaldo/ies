//! Oferta de correspondência eletrônica do processo (PEN1 e Goiás).
use crate::acao_do_sei::AcaoDoSei;
use crate::arvore_processo::endereco::conferir_endereco_relativo_por;
use crate::consulta_do_controlador::ConsultaDoControlador;
use crate::documento_email::web::scripts;
use crate::instalacao::Instalacao;
use crate::tela_html::{HtmlServido, arvore};
use anyhow::{Context, Result, ensure};

pub(crate) const ACAO: AcaoDoSei = AcaoDoSei::ProcedimentoEnviarEmail;

pub(crate) fn conferir_endereco(inst: &Instalacao, url: &str, processo: &str) -> Result<String> {
    let url = conferir_endereco_relativo_por(inst, url, ACAO, "id_procedimento", processo)?;
    let consulta = ConsultaDoControlador::da_url(url.split_once('?').map(|(_, q)| q))?;
    ensure!(
        consulta.valores("id_documento").next().is_none(),
        "Oferta não corresponde ao processo inteiro"
    );
    Ok(url)
}

pub(crate) fn link_do_formulario(
    inst: &Instalacao,
    tela: &HtmlServido,
    processo: &str,
) -> Result<String> {
    let dom = arvore(tela);
    let mut urls = Vec::new();
    for script in scripts(&dom) {
        let texto = script.texto();
        let mut linhas = texto.lines().map(str::trim);
        while let Some(linha) = linhas.next() {
            if let Some(literal) = linha.strip_prefix("var linkProcedimentoEnviarEmail = '") {
                let href = literal
                    .strip_suffix("';")
                    .context("Variável de envio fora da forma original")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            } else if linha == "function enviarEmailProcedimento(){" {
                let chamada = linhas.next().context("Função de envio sem janela")?;
                let (_, url) = chamada
                    .strip_prefix("abrirJanela('")
                    .and_then(|a| a.split_once("','"))
                    .context("Janela de envio fora da forma original")?;
                let (href, _) = url
                    .split_once('\'')
                    .context("Endereço de envio não literal")?;
                urls.push(conferir_endereco(inst, href, processo)?);
            }
        }
    }
    let [url] = urls.as_slice() else {
        anyhow::bail!("Endereço de envio do processo ausente ou ambíguo")
    };
    Ok(url.clone())
}
