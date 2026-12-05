//! Oferta de retirada: reconhece somente os literais publicados na tela.
//! Não executa nem interpreta JavaScript e não inventa action assinada.
use super::{ErroAcompanhar, campo};
use crate::acao_do_sei::AcaoDoSei;
use crate::formulario_web::decodificar_atributo;
use crate::instalacao::Instalacao;

/// Confere formulário, linha e literal do script observado para o processo.
pub(super) fn destino_oferecido(
    instalacao: &Instalacao,
    html: &crate::tela_html::HtmlServido,
    id_procedimento: &str,
    id_alvo: &str,
) -> Result<String, ErroAcompanhar> {
    let recusada = || ErroAcompanhar::ExclusaoNaoOferecida;
    if !id_alvo.bytes().all(|b| b.is_ascii_digit()) || id_alvo.is_empty() {
        return Err(recusada());
    }
    let dom = crate::tela_html::arvore(html);
    let form = crate::formulario_web::localizar_formulario(&dom, "frmGerenciarAcompanhamento")
        .map_err(ErroAcompanhar::Formulario)?;
    let action = campo(form, "action").ok_or_else(recusada)?;
    crate::arvore_processo::conferir_endereco_relativo(
        instalacao,
        &action,
        AcaoDoSei::AcompanhamentoGerenciar,
        id_procedimento,
    )
    .map_err(ErroAcompanhar::EnderecoDaExclusaoRecusado)?;

    // Mesmo alvo na checkbox, no link da linha e no campo enviado.
    let mut campos = 0;
    let mut links = 0;
    let assinatura = format!("acaoExcluir('{id_alvo}',");
    for tag in form.descendentes() {
        if tag.nome() == "input"
            && campo(tag, "name").as_deref() == Some("hdnInfraItemId")
            && campo(tag, "id").as_deref() == Some("hdnInfraItemId")
            && campo(tag, "type").as_deref() == Some("hidden")
        {
            campos += 1;
        }
        if tag.nome() == "a" {
            let onclick = campo(tag, "onclick").unwrap_or_default();
            if onclick.trim().starts_with(&assinatura) && onclick.trim().ends_with(");") {
                links += 1;
            }
        }
    }
    if campos != 1 || links != 1 {
        return Err(recusada());
    }

    let prefixo = "document.getElementById('frmGerenciarAcompanhamento').action='";
    let gravar = "document.getElementById('hdnInfraItemId').value=id;";
    let enviar = "document.getElementById('frmGerenciarAcompanhamento').submit();";
    let mut destinos = Vec::new();
    for no in dom.elementos("script") {
        let codigo = no.texto();
        if !codigo.contains("function acaoExcluir(") {
            continue;
        }
        let funcao = funcao_acao_excluir(&codigo).ok_or_else(recusada)?;
        let (antes, resto) = funcao.split_once(prefixo).ok_or_else(recusada)?;
        let (destino, depois) = resto.split_once('\'').ok_or_else(recusada)?;
        if !antes.contains(gravar)
            || !depois.contains(enviar)
            || funcao.matches(prefixo).count() != 1
        {
            return Err(recusada());
        }
        let destino = decodificar_atributo(destino);
        crate::arvore_processo::conferir_endereco_relativo(
            instalacao,
            &destino,
            AcaoDoSei::AcompanhamentoExcluir,
            id_procedimento,
        )
        .map_err(ErroAcompanhar::EnderecoDaExclusaoRecusado)?;
        destinos.push(destino);
    }
    match destinos.as_slice() {
        [destino] => Ok(destino.clone()),
        _ => Err(recusada()),
    }
}

fn funcao_acao_excluir(codigo: &str) -> Option<&str> {
    let mut inicio = None;
    let mut aberta = false;
    let mut fim = None;
    crate::tela_html::javascript::visitar_codigo(codigo, |indice, atual, profundidade, ultimo| {
        let resto = codigo.get(indice..)?;
        if inicio.is_none() && atual == 'f' && resto.starts_with("function acaoExcluir(") {
            if profundidade != 0 || matches!(ultimo, '=' | '(' | ',' | '[' | ':') {
                return None;
            }
            inicio = Some(indice);
            return Some(());
        }
        if inicio.is_some() && fim.is_none() {
            if atual == '{' && profundidade == 0 {
                aberta = true;
            } else if atual == '}' && aberta && profundidade == 1 {
                fim = Some(indice);
            } else if atual == 'f'
                && profundidade == 0
                && resto.starts_with("function acaoExcluir(")
            {
                return None;
            }
        } else if fim.is_some()
            && atual == 'f'
            && profundidade == 0
            && resto.starts_with("function acaoExcluir(")
        {
            return None;
        }
        Some(())
    })?;
    let inicio = inicio?;
    let fim = fim?;
    codigo.get(inicio..=fim)
}
