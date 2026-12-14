use super::{Estado, Resposta, html};
use iesei::documentos_simulados;
use iesei::instalacao::Instalacao;
use rusqlite::Connection;

pub(super) fn processo_cadastrado(
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
    processo: &str,
    documento: &str,
    acao: Option<&str>,
) -> Option<Resposta> {
    match documentos_simulados::ler_processo(banco, instalacao, cenario, processo) {
        Ok(Some(processo)) if acao == Some("procedimento_visualizar") => {
            let mut resposta = crate::documentos::arvore_do_processo_cadastrado(
                banco, instalacao, cenario, &processo,
            );
            if resposta.estado == Estado::Ok
                && matches!(
                    iesei::andamentos::ler(banco, instalacao, cenario, &processo.id),
                    Ok(Some(_))
                )
            {
                let link = crate::processo_envio::link_consulta_historico(&processo.id, true);
                resposta.corpo = resposta
                    .corpo
                    .replacen("</body>", &format!("{link}</body>"), 1);
            }
            Some(resposta)
        }
        Ok(Some(processo)) => Some(html(trabalhar(&processo.id, documento, &processo.unidade))),
        Ok(None) => None,
        Err(_) => Some(Resposta::nova(Estado::DadosInsuficientes)),
    }
}

pub(super) fn trabalhar(p: &str, id: &str, unidade: &str) -> String {
    let unidade = unidade
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let hash = "e".repeat(64);
    format!(
        r##"<html><head><title>SEI - Processo</title></head><body>
<a id="lnkInfraUnidade" href="#">{unidade}</a>
<iframe id="ifrArvore" name="ifrArvore" src="controlador.php?acao=procedimento_visualizar&acao_origem=procedimento_trabalhar&acao_retorno=principal&id_procedimento={p}&id_documento={id}&infra_sistema=100000100&infra_unidade_atual=110000001&infra_hash={hash}"></iframe>
<iframe id="ifrVisualizacao" src="about:blank"></iframe></body></html>"##
    )
}
