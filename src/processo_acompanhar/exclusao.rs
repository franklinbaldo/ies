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
        if codigo.matches("function acaoExcluir(").count() != 1 {
            return Err(recusada());
        }
        let (_, apos_decl) = codigo
            .split_once("function acaoExcluir(")
            .ok_or_else(recusada)?;
        let corpo_excluir = apos_decl.split("function ").next().unwrap_or(apos_decl);
        let (antes, resto) = corpo_excluir.split_once(prefixo).ok_or_else(recusada)?;
        let (destino, depois) = resto.split_once('\'').ok_or_else(recusada)?;
        if !antes.contains(gravar)
            || !depois.contains(enviar)
            || corpo_excluir.matches(prefixo).count() != 1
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tela_html::HtmlServido;

    #[test]
    fn reconhece_acao_excluir_com_exclusao_multipla_no_mesmo_script() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let hash = "a".repeat(64);
        let acao_excluir = format!(
            "controlador.php?acao=acompanhamento_excluir&acao_origem=acompanhamento_gerenciar&id_procedimento=10&infra_hash={hash}"
        );
        let html = HtmlServido::de_teste(&format!(
            r##"<html><head><script type="text/javascript" charset="iso-8859-1">
<!--//--><![CDATA[//><!--
function acaoExcluir(id,desc){{
  if (confirm("Confirma exclusão do Acompanhamento Especial do processo?")){{
    document.getElementById('hdnInfraItemId').value=id;
    document.getElementById('frmGerenciarAcompanhamento').action='{acao_excluir}';
    document.getElementById('frmGerenciarAcompanhamento').submit();
  }}
}}
function acaoExclusaoMultipla(){{
  if (confirm("Confirma remoção?")){{
    document.getElementById('hdnInfraItemId').value='';
    document.getElementById('frmGerenciarAcompanhamento').action='{acao_excluir}';
    document.getElementById('frmGerenciarAcompanhamento').submit();
  }}
}}
//--><!]]>
</script></head><body>
<form id="frmGerenciarAcompanhamento" method="post" action="controlador.php?acao=acompanhamento_gerenciar&id_procedimento=10&infra_hash={hash}">
<input type="hidden" id="hdnInfraItemId" name="hdnInfraItemId" value="" />
<a href="#ID-40" onclick="acaoExcluir('40','Acompanhamento fictício');" >Excluir</a>
</form></body></html>"##
        ));
        let destino = destino_oferecido(&instalacao, &html, "10", "40").unwrap();
        assert_eq!(destino, acao_excluir);
    }
}
