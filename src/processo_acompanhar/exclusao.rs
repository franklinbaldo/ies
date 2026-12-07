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

    let mut destinos = Vec::new();
    for no in dom.elementos("script") {
        if no.presente("src")
            || no
                .atributo("type")
                .is_some_and(|tipo| !tipo.trim().eq_ignore_ascii_case("text/javascript"))
        {
            continue;
        }
        let codigo = no.texto();
        if !codigo.contains("function acaoExcluir(") {
            continue;
        }
        let Some(destino) = crate::tela_html::javascript::destino_da_exclusao(
            &codigo,
            "frmGerenciarAcompanhamento",
        )
        .ok_or_else(recusada)?
        else {
            continue;
        };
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

    #[test]
    fn ignora_ofertas_inertes_e_reconhece_declaracao_ativa() {
        let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
        let hash = "a".repeat(64);
        let destino = format!(
            "controlador.php?acao=acompanhamento_excluir&acao_origem=acompanhamento_gerenciar&id_procedimento=10&infra_hash={hash}"
        );
        let corpo = format!(
            "document.getElementById('hdnInfraItemId').value=id;\n\
             document.getElementById('frmGerenciarAcompanhamento').action='{destino}';\n\
             document.getElementById('frmGerenciarAcompanhamento').submit();"
        );
        let ativa = format!("function acaoExcluir(id,desc){{{corpo}}}");
        let verificar_script = |atributos: &str, codigo: &str| {
            let html = HtmlServido::de_teste(&format!(
                r#"<script{atributos}>{codigo}</script>
<form id="frmGerenciarAcompanhamento" method="post" action="controlador.php?acao=acompanhamento_gerenciar&id_procedimento=10&infra_hash={hash}">
<input type="hidden" id="hdnInfraItemId" name="hdnInfraItemId" value="">
<a onclick="acaoExcluir('40','');">Excluir</a>
</form>"#
            ));
            destino_oferecido(&instalacao, &html, "10", "40")
        };
        let verificar = |codigo: &str| verificar_script("", codigo);
        let ativa_em_uma_linha = ativa.replace('\n', " ");
        assert!(matches!(
            verificar(&format!("<!-- {ativa_em_uma_linha}")),
            Err(ErroAcompanhar::ExclusaoNaoOferecida)
        ));
        assert_eq!(
            verificar(&format!("<!--\n{ativa}\n//-->")).unwrap(),
            destino
        );
        for separador in ["\n", "\r", "\r\n", "\u{2028}", "\u{2029}"] {
            assert_eq!(
                verificar(&format!("<!-- {ativa_em_uma_linha}{separador}{ativa}")).unwrap(),
                destino
            );
        }
        assert_eq!(
            verificar(&format!("const texto='<!--';\n{ativa}")).unwrap(),
            destino
        );
        for atributos in [r#" type="application/json""#, r#" src="externo.js""#] {
            assert!(matches!(
                verificar_script(atributos, &ativa),
                Err(ErroAcompanhar::ExclusaoNaoOferecida)
            ));
        }
        for inerte in [
            format!("/* {ativa} */"),
            format!("const texto = {0}{ativa}{0};", '\u{60}'),
            format!("function acaoExcluir(id,desc){{/* {corpo} */}}"),
            format!(
                "function acaoExcluir(id,desc){{const t={0}{corpo}{0};}}",
                '\u{60}'
            ),
            format!("function acaoExcluir(id,desc){{}} /* {corpo} */"),
        ] {
            assert!(matches!(
                verificar(&inerte),
                Err(ErroAcompanhar::ExclusaoNaoOferecida)
            ));
        }
        assert_eq!(
            verificar(&format!("/* {ativa} */\n{ativa}")).unwrap(),
            destino
        );
        assert_eq!(
            verificar(&format!(
                "function acaoExcluir(id,desc){{const texto='function auxiliar';{corpo}}}"
            ))
            .unwrap(),
            destino
        );
        assert!(matches!(
            verificar(&format!("{ativa}\n{ativa}")),
            Err(ErroAcompanhar::ExclusaoNaoOferecida)
        ));
    }
}
