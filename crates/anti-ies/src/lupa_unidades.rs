//! Projeta a página única da lupa observada na UnB (cassette 57497bc11c4f).
use crate::processo_envio::{campo_unico, pares};
use crate::{Estado, Resposta, escapar, protocolo_sintetico::INFRA_HASH};
use iesei::grupos_envio::Escopo;
use iesei::lupa_unidades::{self, Unidade};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const ACAO: &str = "unidade_selecionar_envio_processo";

fn destino() -> String {
    format!("controlador.php?acao={ACAO}&amp;infra_hash={INFRA_HASH}")
}

pub(crate) fn oferecer(mut resposta: Resposta, banco: &Connection, escopo: Escopo<'_>) -> Resposta {
    if matches!(lupa_unidades::publicada(banco, escopo), Ok(true)) {
        let link = format!("<a href='{}'>Selecionar unidades</a>", destino());
        resposta.corpo = resposta
            .corpo
            .replacen("</form>", &format!("{link}</form>"), 1);
    }
    resposta
}

pub(crate) fn responder(
    metodo: &str,
    corpo: &str,
    banco: &Connection,
    escopo: Escopo<'_>,
) -> Resposta {
    match metodo {
        "GET" => {}
        "POST" if consulta_integral(corpo) => {}
        "POST" => return Resposta::nova(Estado::RequisicaoInvalida),
        _ => return Resposta::nova(Estado::MetodoNaoPermitido),
    }
    match lupa_unidades::listar(banco, escopo) {
        Ok(Some(unidades)) => pagina(&unidades),
        _ => Resposta::nova(Estado::DadosInsuficientes),
    }
}

fn consulta_integral(corpo: &str) -> bool {
    pares(corpo).is_some_and(|campos| {
        let esperados = [
            ("selOrgaoUnidade", ""),
            ("txtSiglaUnidade", ""),
            ("txtDescricaoUnidade", ""),
            ("hdnInfraPaginaAtual", "0"),
        ];
        campos.len() == esperados.len()
            && esperados
                .into_iter()
                .all(|(nome, valor)| campo_unico(&campos, nome) == Some(valor))
    })
}

fn pagina(unidades: &[Unidade]) -> Resposta {
    let total = unidades.len();
    let registros = if total == 1 { "registro" } else { "registros" };
    let mut html = format!(
        "<html><body><form id='frmUnidadeLista' method='post' action='{}'>\
         <input type='hidden' name='hdnInfraPaginaAtual' value='0'>\
         <select name='selOrgaoUnidade'><option value=''>Todos</option></select>\
         <input name='txtSiglaUnidade' value=''><input name='txtDescricaoUnidade' value=''>\
         <button id='btnPesquisar' type='submit'>Pesquisar</button>\
         <table class='infraTable'><caption>Lista de Unidades ({total} {registros}):</caption>\
         <tr><th></th><th>Sigla</th><th>Descrição</th><th>Órgão</th></tr>",
        destino()
    );
    for unidade in unidades {
        let _ = write!(
            html,
            "<tr><td><input type='checkbox' value='{}'></td><td>{}</td><td>{}</td><td>{}</td></tr>",
            escapar(&unidade.id),
            escapar(&unidade.sigla),
            escapar(&unidade.descricao),
            escapar(&unidade.orgao)
        );
    }
    html.push_str("</table></form></body></html>");
    Resposta::html(html)
}
