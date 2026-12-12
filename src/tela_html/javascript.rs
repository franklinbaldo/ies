//! Extração lexical de declarações inline observadas; não executa JavaScript.
use super::Documento;

mod confirmacao_exclusao;
mod exclusao;
pub(crate) use confirmacao_exclusao::{destinos_da_confirmacao_inline, variaveis_ativas_inline};
pub(crate) use exclusao::{url_da_acao_individual_inline, url_de_exclusao_inline};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Contexto {
    Codigo,
    ComentarioDeLinha,
    ComentarioDeBloco,
    Cadeia(char),
    Regex { classe: bool },
}

/// Visita somente caracteres em contexto léxico de código; não executa JS.
/// Profundidade e último caractere significativo pertencem ao prefixo.
pub(crate) fn visitar_codigo(
    texto: &str,
    mut visitar: impl FnMut(usize, char, u32, char) -> Option<()>,
) -> Option<()> {
    let mut contexto = Contexto::Codigo;
    let mut profundidade = 0_u32;
    let mut ultimo = ' ';
    let mut caracteres = texto.char_indices().peekable();
    while let Some((indice, atual)) = caracteres.next() {
        match contexto {
            Contexto::Codigo => {
                // Em scripts clássicos, <!-- inicia comentário de linha.
                if atual == '<' && texto.get(indice..)?.starts_with("<!--") {
                    contexto = Contexto::ComentarioDeLinha;
                    continue;
                }
                visitar(indice, atual, profundidade, ultimo)?;
                match atual {
                    '/' if caracteres.peek().is_some_and(|&(_, c)| c == '/') => {
                        caracteres.next();
                        contexto = Contexto::ComentarioDeLinha;
                    }
                    '/' if caracteres.peek().is_some_and(|&(_, c)| c == '*') => {
                        caracteres.next();
                        contexto = Contexto::ComentarioDeBloco;
                    }
                    '\'' | '"' | '\u{60}' => contexto = Contexto::Cadeia(atual),
                    '/' if matches!(ultimo, '=' | ':' | '(' | ',' | '[' | '!') => {
                        contexto = Contexto::Regex { classe: false };
                    }
                    '{' => {
                        profundidade = profundidade.checked_add(1)?;
                        ultimo = atual;
                    }
                    '}' => {
                        profundidade = profundidade.checked_sub(1)?;
                        ultimo = atual;
                    }
                    _ => {
                        if !atual.is_ascii_whitespace() {
                            ultimo = atual;
                        }
                    }
                }
            }
            Contexto::ComentarioDeLinha => {
                if matches!(atual, '\n' | '\r' | '\u{2028}' | '\u{2029}') {
                    contexto = Contexto::Codigo;
                }
            }
            Contexto::ComentarioDeBloco => {
                if atual == '*' && caracteres.peek().is_some_and(|&(_, c)| c == '/') {
                    caracteres.next();
                    contexto = Contexto::Codigo;
                }
            }
            Contexto::Cadeia(delimitador) => {
                if atual == '\\' {
                    caracteres.next()?;
                } else if atual == delimitador {
                    contexto = Contexto::Codigo;
                }
            }
            Contexto::Regex { classe } => match atual {
                '\\' => {
                    caracteres.next()?;
                }
                '[' if !classe => contexto = Contexto::Regex { classe: true },
                ']' if classe => contexto = Contexto::Regex { classe: false },
                '/' if !classe => contexto = Contexto::Codigo,
                _ => {}
            },
        }
    }
    if !matches!(contexto, Contexto::Codigo | Contexto::ComentarioDeLinha) || profundidade != 0 {
        return None;
    }
    Some(())
}

/// URL única do construtor literal publicado em script inline.
pub(crate) fn url_de_autocomplete(dom: &Documento, prefixo: &str) -> Option<String> {
    let inicializar_no_onload = dom
        .elementos("body")
        .any(|body| body.atributo("onload").map(str::trim) == Some("inicializar();"));
    let mut urls = Vec::new();
    for script in dom.elementos("script") {
        if script.presente("src")
            || script
                .atributo("type")
                .is_some_and(|tipo| !tipo.trim().eq_ignore_ascii_case("text/javascript"))
        {
            continue;
        }
        let texto = script.texto();
        if texto.contains(prefixo) {
            urls.extend(urls_declaradas(&texto, inicializar_no_onload, prefixo)?);
        }
    }
    match urls.as_slice() {
        [url] if url.starts_with("controlador_ajax.php?") => Some(url.clone()),
        _ => None,
    }
}

/// Reconhece a forma inline sintética e a função inicializar publicada
/// pelo cadastro observado. Não interpreta o fluxo de controle do JS.
fn urls_declaradas(texto: &str, chamado_no_onload: bool, prefixo: &str) -> Option<Vec<String>> {
    let mut urls = Vec::new();
    let mut urls_inicializar = Vec::new();
    let mut em_inicializar = false;
    let mut chamado = chamado_no_onload;
    visitar_codigo(texto, |indice, atual, profundidade, ultimo| {
        if atual == '}' && profundidade == 1 {
            em_inicializar = false;
        }
        if !matches!(atual, 'f' | 'i' | 'o')
            || !texto.get(..indice)?.rsplit('\n').next()?.trim().is_empty()
            || !matches!(ultimo, ' ' | ';' | '}' | '{')
        {
            return Some(());
        }
        let linha = texto.get(indice..)?.lines().next()?.trim_end();
        if profundidade == 0 {
            if matches!(
                linha,
                "function inicializar(){" | "function inicializar() {"
            ) {
                em_inicializar = true;
            } else if linha == "inicializar();" {
                chamado = true;
            }
        }
        if let Some(url) = linha
            .strip_prefix(prefixo)
            .and_then(|resto| resto.strip_suffix("');"))
        {
            if profundidade == 0 {
                urls.push(url.to_owned());
            } else if profundidade == 1 && em_inicializar {
                urls_inicializar.push(url.to_owned());
            }
        }
        Some(())
    })?;
    if chamado {
        urls.extend(urls_inicializar);
    }
    Some(urls)
}
