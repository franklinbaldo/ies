//! Bancada de seleção na caixa e geração atômica em processos.
use crate::{Estado, Resposta, documentos::campo_formulario_unico, escapar, parametro_unico};
use iesei::{
    banco_cassettes::{self, ControleResumido},
    documentos_simulados::{self, Tipo},
    instalacao::Instalacao,
    processos,
};
use rusqlite::Connection;
use std::fmt::Write as _;

pub(crate) const RECEBIDOS: (&str, &str) = ("chkRecebidosItem", "hdnRecebidosItensSelecionados");
pub(crate) const GERADOS: (&str, &str) = ("chkGeradosItem", "hdnGeradosItensSelecionados");

fn endereco(origem: &str) -> String {
    format!(
        "controlador.php?acao=documento_gerar_multiplo&acao_origem={origem}&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )
}

pub(crate) fn oferece(
    controle: &ControleResumido,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> bool {
    controle
        .recebidos
        .linhas
        .iter()
        .chain(&controle.gerados.linhas)
        .filter(|linha| {
            documentos_simulados::tipos(banco, origem, cenario, &linha.id)
                .is_ok_and(|t| !t.is_empty())
        })
        .take(2)
        .count()
        == 2
}

pub(crate) fn abrir_caixa() -> String {
    let selecao = escapar(&endereco("procedimento_controlar"));
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    format!(
        r#"<form id="frmProcedimentoControlar" method="post" action="controlador.php?acao=procedimento_controlar&amp;infra_hash={hash}">
<input type="hidden" name="hdnRecebidosItensSelecionados" value="">
<input type="hidden" name="hdnGeradosItensSelecionados" value="">
<button type="button" onclick="return acaoControleProcessos('{selecao}', true, true)">Incluir Documento em Processos</button>"#
    )
}

fn selecionados<'a>(
    controle: &'a ControleResumido,
    corpo: &str,
) -> Result<Vec<(&'a str, &'a str)>, Estado> {
    let mut alvos = Vec::new();
    let mut checkboxes = 0;
    for ((prefixo, campo), linhas) in [
        (RECEBIDOS, &controle.recebidos.linhas),
        (GERADOS, &controle.gerados.linhas),
    ] {
        let ids = campo_formulario_unico(corpo, campo).ok_or(Estado::RequisicaoInvalida)?;
        for id in ids.split(',').filter(|s| !s.is_empty()) {
            let (posicao, linha) = linhas
                .iter()
                .enumerate()
                .find(|(_, l)| l.id == id)
                .ok_or(Estado::RequisicaoInvalida)?;
            let nome = format!("{prefixo}{}", posicao + 1);
            if campo_formulario_unico(corpo, &nome).as_deref() != Some(id)
                || alvos.iter().any(|(outro, _)| *outro == id)
            {
                return Err(Estado::RequisicaoInvalida);
            }
            checkboxes += 1;
            alvos.push((linha.id.as_str(), linha.numero.as_str()));
        }
    }
    let transmitidos = corpo
        .split('&')
        .filter(|p| p.starts_with(RECEBIDOS.0) || p.starts_with(GERADOS.0))
        .count();
    if alvos.len() < 2 || transmitidos != checkboxes {
        return Err(Estado::RequisicaoInvalida);
    }
    Ok(alvos)
}

fn tela(alvos: &[(&str, &str)], series: &[Tipo]) -> Resposta {
    let action = escapar(&endereco("documento_gerar_multiplo"));
    let mut html = format!(
        r#"<html><body><form id="frmDocumentoGeracaoMultiplo" method="post" action="{action}">
<button type="submit" name="sbmGerar" value="Salvar">Salvar</button>
<input type="hidden" name="hdnProcedimentos" value="">
<select name="selProcedimentos" id="selProcedimentos" multiple>"#
    );
    for (id, numero) in alvos {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(id),
            escapar(numero)
        )
        .expect("formatação String");
    }
    html.push_str("</select><select name='selSerie' id='selSerie'>");
    for serie in series {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(&serie.id),
            escapar(&serie.nome)
        )
        .expect("formatação String");
    }
    html.push_str(
        "</select><input type='radio' name='rdoTextoInicial' value='D' checked>\
         <input type='text' name='txtProtocoloDocumentoTextoBase' value=''>\
         <input type='radio' name='rdoNivelAcesso' value='0'>\
         </form></body></html>",
    );
    Resposta::html(html)
}

fn catalogo(
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
    alvos: &[(&str, &str)],
) -> Result<Vec<Tipo>, Estado> {
    let mut grupos = alvos
        .iter()
        .map(|(id, _)| documentos_simulados::tipos(banco, origem, cenario, id));
    let mut comuns = grupos
        .next()
        .ok_or(Estado::RequisicaoInvalida)?
        .map_err(|_| Estado::DadosInsuficientes)?;
    for outros in grupos {
        let outros = outros.map_err(|_| Estado::DadosInsuficientes)?;
        comuns.retain(|tipo| outros.contains(tipo));
    }
    if comuns.is_empty() {
        return Err(Estado::DadosInsuficientes);
    }
    Ok(comuns)
}

fn gerar(
    controle: &ControleResumido,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Result<Resposta, Estado> {
    let campo = |nome| campo_formulario_unico(corpo, nome).ok_or(Estado::RequisicaoInvalida);
    if campo("rdoTextoInicial")? != "D"
        || campo("rdoNivelAcesso")? != "0"
        || campo("sbmGerar")? != "Salvar"
    {
        return Err(Estado::RequisicaoInvalida);
    }
    let procedimentos = campo("hdnProcedimentos")?;
    let mut ids = Vec::new();
    for item in procedimentos.split('¥') {
        let (id, numero) = item.split_once('±').ok_or(Estado::RequisicaoInvalida)?;
        let visivel = controle
            .recebidos
            .linhas
            .iter()
            .chain(&controle.gerados.linhas)
            .any(|r| r.id == id && r.numero == numero);
        if !visivel || ids.contains(&id) {
            return Err(Estado::RequisicaoInvalida);
        }
        ids.push(id);
    }
    documentos_simulados::criar_multiplo(
        banco,
        origem,
        cenario,
        controle.unidade.as_str(),
        &ids,
        &campo("selSerie")?,
        &campo("txtProtocoloDocumentoTextoBase")?,
    )
    .map_err(|e| crate::documentos::erros_de_modelo(&e).estado)?;
    Ok(Resposta::redirecionar(format!(
        "controlador.php?acao=procedimento_controlar&infra_hash={}",
        crate::protocolo_sintetico::INFRA_HASH
    )))
}

pub(crate) fn responder(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    origem: &Instalacao,
    cenario: &str,
) -> Resposta {
    let r = (|| {
        if metodo != "POST" {
            return Err(Estado::MetodoNaoPermitido);
        }
        let controle = banco_cassettes::ler(banco, origem, cenario)
            .map_err(|_| Estado::DadosInsuficientes)?
            .ok_or(Estado::DadosInsuficientes)?;
        let controle = processos::controle_da_unidade(banco, origem, cenario, controle)
            .map_err(|_| Estado::DadosInsuficientes)?;
        match parametro_unico(alvo, "acao_origem") {
            Some("procedimento_controlar") => {
                let alvos = selecionados(&controle, corpo)?;
                Ok(tela(&alvos, &catalogo(banco, origem, cenario, &alvos)?))
            }
            Some("documento_gerar_multiplo") => gerar(&controle, corpo, banco, origem, cenario),
            _ => Err(Estado::RequisicaoInvalida),
        }
    })();
    r.unwrap_or_else(Resposta::nova)
}

#[cfg(test)]
#[path = "documento_incluir/tests.rs"]
mod tests;
