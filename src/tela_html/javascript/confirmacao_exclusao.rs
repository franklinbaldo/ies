//! URL literal na função inline de exclusão, protegida por uma confirmação ativa.
use super::{Documento, visitar_codigo};

fn confirmacao_literal(linha: &str) -> bool {
    let Some(mensagem) = linha
        .strip_prefix("if (confirm(")
        .and_then(|s| s.strip_suffix(")){"))
    else {
        return false;
    };
    let Some(aspas) = mensagem.chars().next().filter(|c| matches!(*c, '\'' | '"')) else {
        return false;
    };
    mensagem
        .strip_prefix(aspas)
        .and_then(|s| s.strip_suffix(aspas))
        .is_some_and(|s| !s.contains([aspas, '\\']))
}

pub(crate) fn destinos_da_confirmacao_inline(dom: &Documento, nome: &str) -> Option<Vec<String>> {
    let declaracao = format!("function {nome}(");
    let assinatura = format!("{declaracao}){{");
    let mut destinos = Vec::new();
    for script in dom.elementos("script").filter(|script| {
        !script.presente("src")
            && script
                .atributo("type")
                .is_none_or(|tipo| tipo.trim().eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if !codigo.contains(&declaracao) {
            continue;
        }
        visitar_codigo(&codigo, |posicao, atual, profundidade, ultimo| {
            let trecho = codigo.get(posicao..)?;
            if atual != 'f' || profundidade != 0 || !trecho.starts_with(&declaracao) {
                return Some(());
            }
            if !matches!(ultimo, ' ' | ';' | '}')
                || !codigo
                    .get(..posicao)?
                    .rsplit('\n')
                    .next()?
                    .trim()
                    .is_empty()
            {
                return None;
            }
            let mut linhas = trecho.lines().take(5).map(str::trim);
            if linhas.next()? != assinatura || !confirmacao_literal(linhas.next()?) {
                return None;
            }
            let url = linhas
                .next()?
                .strip_prefix("location.href = '")?
                .strip_suffix("';")?;
            if linhas.next()? != "}" || linhas.next()? != "}" {
                return None;
            }
            destinos.push(url.to_owned());
            Some(())
        })?;
    }
    Some(destinos)
}

pub(crate) fn variaveis_ativas_inline(dom: &Documento, nome: &str) -> Option<Vec<String>> {
    let declaracao = format!("var {nome}");
    let mut destinos = Vec::new();
    for script in dom.elementos("script").filter(|script| {
        !script.presente("src")
            && script
                .atributo("type")
                .is_none_or(|tipo| tipo.trim().eq_ignore_ascii_case("text/javascript"))
    }) {
        let codigo = script.texto();
        if !codigo.contains(&declaracao) {
            continue;
        }
        visitar_codigo(&codigo, |posicao, atual, profundidade, ultimo| {
            let trecho = codigo.get(posicao..)?;
            if atual != 'v' || profundidade != 0 || !trecho.starts_with(&declaracao) {
                return Some(());
            }
            if !matches!(ultimo, ' ' | ';' | '}')
                || !codigo
                    .get(..posicao)?
                    .rsplit('\n')
                    .next()?
                    .trim()
                    .is_empty()
            {
                return None;
            }
            let linha = trecho.lines().next()?.trim_end();
            let atribuicao = linha.strip_prefix(&declaracao)?;
            if atribuicao
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_whitespace() && c != '=')
            {
                return Some(());
            }
            let valor = atribuicao.trim_start().strip_prefix('=')?.trim_start();
            let (url, resto) = valor.strip_prefix('\'')?.split_once('\'')?;
            if url.contains('\\') || resto.trim() != ";" {
                return None;
            }
            destinos.push(url.to_owned());
            Some(())
        })?;
    }
    Some(destinos)
}

#[cfg(test)]
mod tests {
    use super::{destinos_da_confirmacao_inline, variaveis_ativas_inline};
    use crate::tela_html::{HtmlServido, arvore};

    #[test]
    fn exige_funcao_ativa_e_confirmacao_literal() {
        let funcao = "function excluirProcesso(){\nif (confirm('Confirma?')){\nlocation.href = 'destino';\n}\n}";
        let selecionar = |html: &str| {
            let html = HtmlServido::novo(html.to_owned()).unwrap();
            destinos_da_confirmacao_inline(&arvore(&html), "excluirProcesso")
        };
        let ativa = format!("<script>\n{funcao}\n</script>");
        assert_eq!(selecionar(&ativa).unwrap(), ["destino"]);
        for inativa in [
            format!("<pre>\n{funcao}\n</pre>"),
            format!("<script>\n/*\n{funcao}\n*/\n</script>"),
            format!("<script src='externo.js'>\n{funcao}\n</script>"),
            format!("<script type='text/plain'>\n{funcao}\n</script>"),
        ] {
            assert!(selecionar(&inativa).unwrap().is_empty());
        }
        for fora_da_forma in [
            ativa.replace("if (confirm(", "//if (confirm("),
            ativa.replace("')){", "') || true){"),
            ativa.replace("')){", "') === false){"),
        ] {
            assert!(selecionar(&fora_da_forma).is_none());
        }
    }

    #[test]
    fn exige_variavel_ativa_e_literal_simples() {
        let var_decl = "var linkExcluirProcesso = 'destino';";
        let selecionar = |html: &str| {
            let html = HtmlServido::novo(html.to_owned()).unwrap();
            variaveis_ativas_inline(&arvore(&html), "linkExcluirProcesso")
        };
        let ativa = format!(
            "<script type=\"text/javascript\">\n<!--//--><![CDATA[//><!--\nvar linkExcluirProcessoOutro = 'outro';\n{var_decl}\n//--><!]]>\n</script>"
        );
        assert_eq!(selecionar(&ativa).unwrap(), ["destino"]);
        for inativa in [
            format!("<pre>\n{var_decl}\n</pre>"),
            format!("<script>\n/*\n{var_decl}\n*/\n</script>"),
            format!("<script src='externo.js'>\n{var_decl}\n</script>"),
            format!("<script>\nfunction f(){{\n{var_decl}\n}}\n</script>"),
        ] {
            assert!(selecionar(&inativa).unwrap().is_empty());
        }
        for fora_da_forma in [
            ativa.replace("= 'destino';", "= outraVar;"),
            ativa.replace("= 'destino';", "= 'des\\'tino';"),
        ] {
            assert!(selecionar(&fora_da_forma).is_none());
        }
    }
}
