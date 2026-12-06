//! Projeção da criação pública observada em Goiás, 2026-12-06.
use crate::{Resposta, escapar};
use iesei::criacao_processo::TipoDeProcesso;
use iesei::instalacao::Instalacao;
use std::fmt::Write as _;

const DATA: &str = "06/12/2026";

pub(super) fn da_instalacao(instalacao: &Instalacao) -> bool {
    instalacao.url_base() == "https://seitreinamento.go.gov.br/sei"
}

pub(super) fn formulario(tipo: &TipoDeProcesso) -> Resposta {
    let id = escapar(&tipo.id);
    let nome = escapar(&tipo.nome);
    let assunto_id = escapar(&tipo.id_assunto);
    let assunto = escapar(&tipo.assunto);
    let mut html = format!(
        "<html><body><form id='frmProcedimentoCadastro' method='post'
         action='controlador.php?acao=procedimento_gerar&amp;infra_hash={hash}'>
         <input type='hidden' name='hdnInfraTipoPagina' value='1'>
         <select name='selTipoProcedimento'><option value='{id}' selected>{nome}</option></select>
         <input type='text' name='txtDescricao' maxlength='250'>
         <select name='selTipoPrioridade'><option value='null' selected></option></select>
         <input type='text' name='txtAssunto'>
         <input type='hidden' name='hdnIdAssunto' value=''>
         <select name='selAssuntos' multiple><option value='{assunto_id}'>{assunto}</option></select>
         <input type='text' name='txtInteressadoProcedimento'>
         <input type='hidden' name='hdnIdInteressadoProcedimento' value=''>
         <input type='text' name='txtInteressadoUsuario'>
         <input type='hidden' name='hdnIdInteressadoUsuario' value=''>
         <textarea name='txaObservacoes'></textarea>
         <select name='selGrauSigilo'><option value='null' selected></option></select>
         <input type='radio' name='rdoNivelAcesso' value='0' checked>
         <input type='radio' name='rdoNivelAcesso' value='1'>
         <select name='selHipoteseLegal'><option value='null' selected></option></select>",
        hash = super::HASH,
    );
    for (nome, valor) in [
        ("hdnFlagProcedimentoCadastro", "0"),
        ("hdnIdTipoProcedimento", id.as_str()),
        ("hdnNomeTipoProcedimento", ""),
        ("hdnAssuntos", ""),
        ("hdnInteressadosProcedimento", ""),
        ("hdnIdProcedimento", ""),
        ("hdnProtocoloFormatado", ""),
        ("hdnStaNivelAcessoGlobal", ""),
        ("hdnSinIndividual", "N"),
        ("hdnIdHipoteseLegalSugestao", ""),
        ("hdnDtaGeracao", DATA),
        ("hdnContatoObject", ""),
        ("hdnContatoIdentificador", ""),
        ("hdnAssuntoIdentificador", ""),
    ] {
        write!(html, "<input type='hidden' name='{nome}' value='{valor}'>")
            .expect("formatação String");
    }
    html.push_str("</form></body></html>");
    // Entidades deixam os bytes do HTML ASCII mesmo com rótulos acentuados.
    let mut corpo = String::with_capacity(html.len());
    for c in html.chars() {
        if c.is_ascii() {
            corpo.push(c);
        } else {
            write!(corpo, "&#{};", u32::from(c)).expect("formatação String");
        }
    }
    let mut resposta = Resposta::html(corpo);
    resposta.tipo_conteudo = "text/html; charset=iso-8859-1";
    resposta
}

pub(super) fn confere_envio(campos: &[(String, String)], id_tipo: &str) -> bool {
    let esperados = [
        ("hdnInfraTipoPagina", Some("1")),
        ("selTipoProcedimento", Some(id_tipo)),
        ("txtDescricao", None),
        ("selTipoPrioridade", Some("null")),
        ("txtAssunto", Some("")),
        ("hdnIdAssunto", Some("")),
        ("txtInteressadoProcedimento", Some("")),
        ("hdnIdInteressadoProcedimento", Some("")),
        ("txtInteressadoUsuario", Some("")),
        ("hdnIdInteressadoUsuario", Some("")),
        ("txaObservacoes", Some("")),
        ("selGrauSigilo", Some("null")),
        ("rdoNivelAcesso", Some("0")),
        ("selHipoteseLegal", Some("null")),
        ("hdnFlagProcedimentoCadastro", Some("2")),
        ("hdnIdTipoProcedimento", Some(id_tipo)),
        ("hdnNomeTipoProcedimento", Some("")),
        ("hdnAssuntos", None),
        ("hdnInteressadosProcedimento", Some("")),
        ("hdnIdProcedimento", Some("")),
        ("hdnProtocoloFormatado", Some("")),
        ("hdnStaNivelAcessoGlobal", Some("")),
        ("hdnSinIndividual", Some("N")),
        ("hdnIdHipoteseLegalSugestao", Some("")),
        ("hdnDtaGeracao", Some(DATA)),
        ("hdnContatoObject", Some("")),
        ("hdnContatoIdentificador", Some("")),
        ("hdnAssuntoIdentificador", Some("")),
    ];
    campos.len() == esperados.len()
        && campos
            .iter()
            .zip(esperados)
            .all(|((chave, valor), (nome, esperado))| {
                chave == nome && esperado.is_none_or(|esperado| valor == esperado)
            })
}
