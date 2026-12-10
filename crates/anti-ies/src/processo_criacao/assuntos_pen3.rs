//! Formulário público de alteração de assunto observado no PEN3.
use super::{HASH, campo_unico};
use crate::{Resposta, escapar};
use iesei::criacao_processo::Criado;
use iesei::instalacao::Instalacao;
use std::fmt::Write as _;

const DATA: &str = "06/12/2026";
pub(super) const CATALOGO: &[(&str, &str)] = &[(
    "030",
    "930.a - FEIRAS. SALÕES. EXPOSIÇÕES. MOSTRAS. CONCURSOS. FESTAS",
)];

pub(super) fn da_instalacao(instalacao: &Instalacao) -> bool {
    instalacao.url_base() == "https://sei.orgao3.tramita.processoeletronico.gov.br/sei"
}

pub(super) fn formulario(criado: &Criado, contexto: &str) -> Resposta {
    let id = escapar(&criado.id_procedimento);
    let nup = escapar(&criado.nup);
    let tipo_id = escapar(&criado.id_tipo);
    let tipo = escapar(&criado.tipo);
    let descricao = escapar(&criado.especificacao);
    let mut html = format!(
        "<html><body><form id='frmProcedimentoCadastro' method='post'
         action='controlador.php?acao=procedimento_alterar&amp;id_procedimento={id}{contexto}&amp;infra_hash={HASH}'>
         <input id='hdnInfraTipoPagina' type='hidden' name='hdnInfraTipoPagina' value='2'>
         <select id='selTipoProcedimento' name='selTipoProcedimento'><option value='{tipo_id}' selected>{tipo}</option></select>
         <input id='txtDescricao' name='txtDescricao' value='{descricao}'>
         <select id='selTipoPrioridade' name='selTipoPrioridade'><option value='null' selected></option></select>
         <input id='txtAssunto' name='txtAssunto'>
         <input id='hdnIdAssunto' name='hdnIdAssunto' type='hidden' value=''>
         <select id='selAssuntos' name='selAssuntos' multiple>"
    );
    for assunto in &criado.assuntos {
        write!(
            html,
            "<option value='{}'>{}</option>",
            escapar(&assunto.id),
            escapar(&assunto.rotulo)
        )
        .expect("formatação String");
    }
    html.push_str(
        "</select>
         <input id='txtInteressadoProcedimento' name='txtInteressadoProcedimento'>
         <input type='hidden' name='hdnIdInteressadoProcedimento' value=''>
         <select id='selInteressadosProcedimento' name='selInteressadosProcedimento' multiple></select>
         <input id='txtInteressadoUsuario' name='txtInteressadoUsuario'>
         <input type='hidden' name='hdnIdInteressadoUsuario' value=''>
         <textarea id='txaObservacoes' name='txaObservacoes'></textarea>
         <select id='selGrauSigilo' name='selGrauSigilo'><option value='null' selected></option></select>
         <input type='radio' id='optPublico' name='rdoNivelAcesso' value='0' checked>
         <select id='selHipoteseLegal' name='selHipoteseLegal'><option value='null' selected></option></select>",
    );
    for (nome, valor) in [
        ("hdnFlagProcedimentoCadastro", "1"),
        ("hdnIdTipoProcedimento", &tipo_id),
        ("hdnNomeTipoProcedimento", ""),
        ("hdnAssuntos", ""),
        ("hdnInteressadosProcedimento", ""),
        ("hdnIdProcedimento", &id),
        ("hdnProtocoloFormatado", &nup),
        ("hdnStaNivelAcessoGlobal", "0"),
        ("hdnSinIndividual", "N"),
        ("hdnIdHipoteseLegalSugestao", ""),
        ("hdnDtaGeracao", DATA),
        ("hdnContatoObject", ""),
        ("hdnContatoIdentificador", ""),
        ("hdnAssuntoIdentificador", ""),
    ] {
        write!(
            html,
            "<input type='hidden' id='{nome}' name='{nome}' value='{valor}'>"
        )
        .expect("formatação String");
    }
    write!(
        html,
        "</form><script>\nobjAutoCompletarAssuntoRI1223 = new infraAjaxAutoCompletar('hdnIdAssunto','txtAssunto','controlador_ajax.php?acao_ajax=assunto_auto_completar_RI1223&infra_hash={HASH}');\n</script></body></html>",
    )
    .expect("formatação String");
    // O proxy serializa o HTML como String. As entidades preservam os bytes ASCII.
    let mut corpo = String::with_capacity(html.len());
    for caractere in html.chars() {
        if caractere.is_ascii() {
            corpo.push(caractere);
        } else {
            write!(corpo, "&#{};", u32::from(caractere)).expect("formatação String");
        }
    }
    let mut resposta = Resposta::html(corpo);
    resposta.tipo_conteudo = "text/html; charset=iso-8859-1";
    resposta
}

pub(super) fn confere_envio(
    campos: &[(String, String)],
    criado: &Criado,
    anterior: &str,
    pedido: &str,
) -> bool {
    let Some(id) = campo_unico(campos, "hdnIdAssunto") else {
        return false;
    };
    // A inclusão foi observada com o ID do autocomplete também no select.
    let mut esperados = vec![
        ("hdnInfraTipoPagina", "2"),
        ("selTipoProcedimento", &criado.id_tipo),
        ("txtDescricao", &criado.especificacao),
        ("selTipoPrioridade", "null"),
        ("txtAssunto", ""),
        ("hdnIdAssunto", id),
    ];
    if !id.is_empty() {
        if !CATALOGO.iter().any(|(id_oferecido, rotulo)| {
            id == *id_oferecido && pedido == format!("{anterior}¥{id}±{rotulo}")
        }) {
            return false;
        }
        esperados.push(("selAssuntos", id));
    } else if pedido.split('¥').count() >= anterior.split('¥').count() {
        return false;
    }
    esperados.extend([
        ("txtInteressadoProcedimento", ""),
        ("hdnIdInteressadoProcedimento", ""),
        ("txtInteressadoUsuario", ""),
        ("hdnIdInteressadoUsuario", ""),
        ("txaObservacoes", ""),
        ("selGrauSigilo", "null"),
        ("rdoNivelAcesso", "0"),
        ("selHipoteseLegal", "null"),
        ("hdnFlagProcedimentoCadastro", "2"),
        ("hdnIdTipoProcedimento", &criado.id_tipo),
        ("hdnNomeTipoProcedimento", ""),
        ("hdnAssuntos", pedido),
        ("hdnInteressadosProcedimento", ""),
        ("hdnIdProcedimento", &criado.id_procedimento),
        ("hdnProtocoloFormatado", &criado.nup),
        ("hdnStaNivelAcessoGlobal", "0"),
        ("hdnSinIndividual", "N"),
        ("hdnIdHipoteseLegalSugestao", ""),
        ("hdnDtaGeracao", DATA),
        ("hdnContatoObject", ""),
        ("hdnContatoIdentificador", ""),
        ("hdnAssuntoIdentificador", ""),
    ]);
    campos.len() == esperados.len()
        && campos
            .iter()
            .zip(esperados)
            .all(|((chave, valor), (nome, esperado))| chave == nome && valor == esperado)
}
