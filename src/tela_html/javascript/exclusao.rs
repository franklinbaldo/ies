//! Ação individual de exclusão publicada em um script inline.
use super::Documento;

pub(crate) fn url_de_exclusao_inline(dom: &Documento, formulario: &str) -> Option<String> {
    url_da_acao_individual_inline(dom, formulario, "acaoExcluir")
}

pub(crate) fn url_da_acao_individual_inline(
    dom: &Documento,
    formulario: &str,
    funcao: &str,
) -> Option<String> {
    let declaracao = format!("function {funcao}(");
    let mut destino = None;
    for script in dom.elementos("script") {
        if script.presente("src")
            || script
                .atributo("type")
                .is_some_and(|tipo| !tipo.trim().eq_ignore_ascii_case("text/javascript"))
        {
            continue;
        }
        let codigo = script.texto();
        if codigo.contains(&declaracao)
            && let Some(funcao) = funcao_da_acao(&codigo, &declaracao)?
        {
            let url = destino_na_funcao(funcao, formulario)?;
            if destino.replace(url.to_owned()).is_some() {
                return None;
            }
        }
    }
    destino
}

// Delimita a declaração ativa; ocorrências em comentários ou cadeias não
// representam uma segunda oferta. Não interpreta o fluxo de controle do JS.
fn funcao_da_acao<'a>(codigo: &'a str, declaracao: &str) -> Option<Option<&'a str>> {
    let mut inicio = None;
    let mut fim = None;
    super::visitar_codigo(codigo, |indice, atual, profundidade, ultimo| {
        if atual == 'f' && profundidade == 0 && codigo.get(indice..)?.starts_with(declaracao) {
            if inicio.is_some() || matches!(ultimo, '=' | '(' | ',' | '[' | ':') {
                return None;
            }
            inicio = Some(indice);
        }
        if inicio.is_some() && fim.is_none() && atual == '}' && profundidade == 1 {
            fim = Some(indice);
        }
        Some(())
    })?;
    match (inicio, fim) {
        (None, None) => Some(None),
        (Some(inicio), Some(fim)) => codigo.get(inicio..=fim).map(Some),
        _ => None,
    }
}

fn destino_na_funcao<'a>(funcao: &'a str, formulario: &str) -> Option<&'a str> {
    let prefixo = format!("document.getElementById('{formulario}').action='");
    let gravar = "document.getElementById('hdnInfraItemId').value=id;";
    let enviar = format!("document.getElementById('{formulario}').submit();");
    let mut gravado = false;
    let mut destino = None;
    let mut enviado = false;
    super::visitar_codigo(funcao, |indice, atual, profundidade, ultimo| {
        if atual != 'd' || profundidade == 0 || !matches!(ultimo, '{' | ';' | '}') {
            return Some(());
        }
        let resto = funcao.get(indice..)?;
        if resto.starts_with(gravar) {
            if gravado {
                return None;
            }
            gravado = true;
        } else if let Some(resto) = resto.strip_prefix(&prefixo) {
            if !gravado || destino.is_some() {
                return None;
            }
            let (url, depois) = resto.split_once('\'')?;
            if !depois.starts_with(';') {
                return None;
            }
            destino = Some(url);
        } else if resto.starts_with(&enviar) {
            if destino.is_none() || enviado {
                return None;
            }
            enviado = true;
        }
        Some(())
    })?;
    if enviado { destino } else { None }
}
