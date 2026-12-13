//! Tela "Conclusão de Processo" e o Salvar (forma `tela`, SEI 4.1 e 5.0).
//!
//! Da fonte (docs/como-o-sei-funciona/conclusao-do-processo.md, cassettes
//! GO 5.0.3, UFRJ e PEN): o formulário `frmDesentranharDocumento`, os sete
//! pares que o navegador envia, o 302 para `arvore_visualizar` com
//! `acao_origem=procedimento_concluir` e o efeito (só a unidade da sessão
//! sai de `aberto_em`). Hipótese sintética: o HTML, o `infra_hash`, o
//! `Location` relativo e a recusa do processo já concluído na unidade (o
//! SEI não gravou essa tela).
use crate::documentos::campo_formulario_unico;
use crate::processo_envio::unidade_da_sessao;
use crate::{Estado, Resposta, escapar, parametro_unico};
use iesei::conclusoes::{self, ErroConclusao};
use iesei::instalacao::Instalacao;
use iesei::processos;
use rusqlite::Connection;

/// Os pares do Salvar com "Somente concluir", na ordem do documento.
const PARES_DO_SALVAR: usize = 7;

/// GET: a tela; POST: conclui uma vez na unidade da sessão.
pub(crate) fn concluir(
    metodo: &str,
    alvo: &str,
    corpo: &str,
    banco: &Connection,
    instalacao: &Instalacao,
    cenario: &str,
) -> Resposta {
    if !matches!(metodo, "GET" | "POST") {
        return Resposta::nova(Estado::MetodoNaoPermitido);
    }
    let Some(id) = parametro_unico(alvo, "id_procedimento")
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
    else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    let Ok(Some(processo)) = processos::ler(banco, instalacao, cenario, id) else {
        return Resposta::nova(Estado::DadosInsuficientes);
    };
    let unidade = match unidade_da_sessao(banco, instalacao, cenario, &processo) {
        Ok(unidade) => unidade,
        Err(estado) => return Resposta::nova(estado),
    };
    if !processo.aberto_em.contains(&unidade) {
        return Resposta::nova(Estado::RequisicaoInvalida);
    }
    if metodo == "GET" {
        return Resposta::html(tela(id, &processo.numero));
    }
    let Ok(reabertura) = interpretar_salvar(corpo, id) else {
        return Resposta::nova(Estado::RequisicaoInvalida);
    };
    match conclusoes::concluir_com_reabertura(
        banco,
        instalacao,
        cenario,
        id,
        &unidade,
        reabertura.as_ref(),
    ) {
        Ok(()) => Resposta::redirecionar(format!(
            "controlador.php?acao=arvore_visualizar&acao_origem=procedimento_concluir&atualizar_arvore=1&id_procedimento={id}&arvore=1"
        )),
        Err(ErroConclusao::NaoAbertoNaUnidade) => Resposta::nova(Estado::RequisicaoInvalida),
        Err(ErroConclusao::Sqlite(_)) => Resposta::nova(Estado::DadosInsuficientes),
    }
}

/// Aceita `rdoConcluir=S` (os sete pares exatos) ou `rdoConcluir=V` com
/// `rdoPrazoReaberturaProgramada` válido. Qualquer outro corpo falha sem escrever.
fn interpretar_salvar(
    corpo: &str,
    id: &str,
) -> Result<Option<conclusoes::ReaberturaProgramada>, ()> {
    if salvar_somente_concluir(corpo, id) {
        return Ok(None);
    }
    let campos = crate::processo_envio::pares(corpo).ok_or(())?;
    let unico = |nome: &str| crate::processo_envio::campo_unico(&campos, nome);
    let permitido = |nome: &str| {
        matches!(
            nome,
            "hdnInfraTipoPagina"
                | "sbmSalvar"
                | "rdoConcluir"
                | "rdoPrazoReaberturaProgramada"
                | "txtPrazoReaberturaProgramada"
                | "txtDiasReaberturaProgramada"
                | "chkSinDiasUteisReaberturaProgramada"
                | "hdnIdProtocolos"
                | "hdnIdProcedimentoDestino"
        )
    };
    if !campos.iter().all(|(k, _)| permitido(k))
        || unico("hdnInfraTipoPagina") != Some("2")
        || unico("sbmSalvar") != Some("Salvar")
        || unico("rdoConcluir") != Some("V")
        || unico("hdnIdProtocolos") != Some(id)
        || unico("hdnIdProcedimentoDestino") != Some("")
    {
        return Err(());
    }
    let data = unico("txtPrazoReaberturaProgramada")
        .and_then(crate::processo_envio::decodificar_formulario)
        .ok_or(())?;
    let dias = unico("txtDiasReaberturaProgramada")
        .and_then(crate::processo_envio::decodificar_formulario)
        .ok_or(())?;
    let uteis = match unico("chkSinDiasUteisReaberturaProgramada") {
        None if campos
            .iter()
            .all(|(k, _)| *k != "chkSinDiasUteisReaberturaProgramada") =>
        {
            false
        }
        Some("on") => true,
        _ => return Err(()),
    };
    match unico("rdoPrazoReaberturaProgramada") {
        Some("1") if dias.is_empty() && !uteis => {
            iesei::calendario::DataCivil::ler(&data).ok_or(())?;
            Ok(Some(conclusoes::ReaberturaProgramada::Data(data)))
        }
        Some("2") if data.is_empty() => {
            let numero = dias
                .parse::<u16>()
                .ok()
                .filter(|n| (1..=999).contains(n))
                .ok_or(())?;
            Ok(Some(conclusoes::ReaberturaProgramada::Dias {
                dias: numero,
                uteis,
            }))
        }
        _ => Err(()),
    }
}

/// O corpo observado: exatamente os sete pares, "Somente concluir", sem
/// reabertura programada e o id da tela. Qualquer outro não escreve.
fn salvar_somente_concluir(corpo: &str, id: &str) -> bool {
    let esperados = [
        ("hdnInfraTipoPagina", "2"),
        ("sbmSalvar", "Salvar"),
        ("rdoConcluir", "S"),
        ("txtPrazoReaberturaProgramada", ""),
        ("txtDiasReaberturaProgramada", ""),
        ("hdnIdProtocolos", id),
        ("hdnIdProcedimentoDestino", ""),
    ];
    if corpo.split('&').count() != PARES_DO_SALVAR {
        return false;
    }
    esperados
        .iter()
        .all(|(nome, valor)| campo_formulario_unico(corpo, nome).as_deref() == Some(*valor))
}

/// A tela na estrutura observada nas cinco instalações 4.1/5.0.
fn tela(id: &str, numero: &str) -> String {
    let hash = crate::protocolo_sintetico::INFRA_HASH;
    let numero = escapar(numero);
    format!(
        r#"<html><head><title>SEI - Concluir Processo</title></head><body>
<div id="divInfraBarraLocalizacao" class="infraBarraLocalizacao">Conclusão de Processo</div>
<form id="frmDesentranharDocumento" method="post" onsubmit="return OnSubmitForm();" action="controlador.php?acao=procedimento_concluir&amp;acao_origem=procedimento_concluir&amp;id_procedimento={id}&amp;arvore=1&amp;infra_hash={hash}">
<input type="hidden" id="hdnInfraTipoPagina" name="hdnInfraTipoPagina" value="2"/>
<button type="submit" accesskey="S" name="sbmSalvar" id="sbmSalvar" value="Salvar" class="infraButton">Salvar</button>
<button type="button" accesskey="C" id="btnCancelar" name="btnCancelar" value="Cancelar" class="infraButton">Cancelar</button>
<select id="selProcedimentos" name="selProcedimentos" size="4" class="infraSelect" multiple="multiple">
<option value="{id}">{numero}</option>
</select>
<input type="radio" name="rdoConcluir" id="optSomenteConcluir" value="S" checked="checked" class="infraRadio" />
<input type="radio" name="rdoConcluir" id="optConcluirAgendar" value="V" class="infraRadio" />
<input type="radio" name="rdoPrazoReaberturaProgramada" id="optDataCertaReaberturaProgramada" value="1" class="infraRadio"/>
<input type="text" id="txtPrazoReaberturaProgramada" name="txtPrazoReaberturaProgramada" class="infraText" value="" />
<input type="radio" name="rdoPrazoReaberturaProgramada" id="optDiasReaberturaProgramada" value="2" class="infraRadio"/>
<input type="text" id="txtDiasReaberturaProgramada" name="txtDiasReaberturaProgramada" class="infraText" value="" maxlength="3" />
<input type="checkbox" id="chkSinDiasUteisReaberturaProgramada" name="chkSinDiasUteisReaberturaProgramada" class="infraCheckbox" />
<input type="hidden" id="hdnIdProtocolos" name="hdnIdProtocolos" value="{id}" />
<input type="hidden" id="hdnIdProcedimentoDestino" name="hdnIdProcedimentoDestino" value="" />
</form></body></html>"#
    )
}

#[cfg(test)]
#[path = "tests_conclusao.rs"]
mod tests;
