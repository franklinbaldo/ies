//! Leitura e sanitização léxica de arquivos Rust do `anti-ies` para inspeção estrutural.
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn raiz_anti_ies() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

pub(crate) fn ler_fonte(relativo: &str) -> String {
    let caminho = raiz_anti_ies().join(relativo);
    fs::read_to_string(&caminho)
        .unwrap_or_else(|e| panic!("falha ao ler {}: {e}", caminho.display()))
}

/// Remove comentários (`//`, `/* ... */`) e blocos `#[cfg(test)]`, preservando
/// strings literais para que fixtures de teste não gerem falsos positivos.
pub(crate) fn remover_comentarios_e_testes(codigo: &str) -> String {
    let sem_comentarios = remover_comentarios(codigo);
    remover_blocos_cfg_test(&sem_comentarios)
}

fn remover_comentarios(codigo: &str) -> String {
    let bytes = codigo.as_bytes();
    let mut out = String::with_capacity(codigo.len());
    let mut i = 0;
    while i < bytes.len() {
        if let Some(saltado) = tentar_pular_string(&bytes[i..]) {
            out.push_str(&codigo[i..i + saltado]);
            i += saltado;
            continue;
        }
        if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i..].starts_with(b"/*") {
            i += 2;
            let mut profundidade = 1usize;
            while i < bytes.len() && profundidade > 0 {
                if bytes[i..].starts_with(b"/*") {
                    profundidade += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    profundidade -= 1;
                    i += 2;
                } else {
                    if bytes[i] == b'\n' {
                        out.push('\n');
                    }
                    i += 1;
                }
            }
            continue;
        }
        let ch = codigo[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub(crate) fn tentar_pular_string(bytes: &[u8]) -> Option<usize> {
    if bytes.starts_with(b"r#") || bytes.starts_with(b"r\"") || bytes.starts_with(b"br") {
        let mut idx = if bytes.starts_with(b"br") { 2 } else { 1 };
        let mut hashes = 0usize;
        while idx < bytes.len() && bytes[idx] == b'#' {
            hashes += 1;
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'"' {
            idx += 1;
            while idx < bytes.len() {
                if bytes[idx] == b'"'
                    && bytes.len() > idx + hashes
                    && bytes[idx + 1..idx + 1 + hashes].iter().all(|b| *b == b'#')
                {
                    return Some(idx + 1 + hashes);
                }
                idx += 1;
            }
            return Some(bytes.len());
        }
    }
    if bytes.starts_with(b"b\"") || bytes.starts_with(b"\"") {
        let mut idx = if bytes.starts_with(b"b\"") { 2 } else { 1 };
        while idx < bytes.len() {
            if bytes[idx] == b'\\' {
                idx += 2;
                continue;
            }
            if bytes[idx] == b'"' {
                return Some(idx + 1);
            }
            idx += 1;
        }
        return Some(bytes.len());
    }
    None
}

fn remover_blocos_cfg_test(codigo: &str) -> String {
    let mut out = String::with_capacity(codigo.len());
    let mut resto = codigo;
    while let Some(pos) = resto.find("#[cfg(test)]") {
        out.push_str(&resto[..pos]);
        let apos = &resto[pos + "#[cfg(test)]".len()..];
        let mut i = 0;
        let bytes = apos.as_bytes();
        let mut terminou_item = false;
        while i < bytes.len() {
            if let Some(s) = tentar_pular_string(&bytes[i..]) {
                i += s;
                continue;
            }
            if bytes[i] == b'{' {
                i += 1;
                let mut prof = 1usize;
                while i < bytes.len() && prof > 0 {
                    if let Some(s) = tentar_pular_string(&bytes[i..]) {
                        i += s;
                        continue;
                    }
                    if bytes[i] == b'{' {
                        prof += 1;
                    } else if bytes[i] == b'}' {
                        prof -= 1;
                    }
                    i += 1;
                }
                terminou_item = true;
                break;
            }
            if bytes[i] == b';' {
                let antes = &apos[..i];
                if antes.matches('[').count() <= antes.matches(']').count() {
                    i += 1;
                    terminou_item = true;
                    break;
                }
            }
            i += 1;
        }
        resto = if terminou_item { &apos[i..] } else { "" };
    }
    out.push_str(resto);
    out
}

pub(crate) fn corpo_funcao<'a>(codigo: &'a str, assinatura: &str) -> &'a str {
    let inicio = codigo
        .find(assinatura)
        .unwrap_or_else(|| panic!("assinatura ausente: {assinatura}"));
    let trecho = &codigo[inicio..];
    let bytes = trecho.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(s) = tentar_pular_string(&bytes[i..]) {
            i += s;
            continue;
        }
        if bytes[i] == b'{' {
            let comeco_corpo = i + 1;
            i += 1;
            let mut prof = 1usize;
            while i < bytes.len() && prof > 0 {
                if let Some(s) = tentar_pular_string(&bytes[i..]) {
                    i += s;
                    continue;
                }
                if bytes[i] == b'{' {
                    prof += 1;
                } else if bytes[i] == b'}' {
                    prof -= 1;
                    if prof == 0 {
                        return &trecho[comeco_corpo..i];
                    }
                }
                i += 1;
            }
        }
        i += 1;
    }
    panic!("corpo de funcao nao fechado: {assinatura}");
}

pub(crate) fn bloco_delimitado(trecho: &str, abre: char, fecha: char) -> &str {
    let bytes = trecho.as_bytes();
    let mut i = 0;
    let mut prof = 0usize;
    let mut inicio = None;
    while i < bytes.len() {
        if let Some(s) = tentar_pular_string(&bytes[i..]) {
            i += s;
            continue;
        }
        let ch = bytes[i] as char;
        if ch == abre {
            if prof == 0 {
                inicio = Some(i + 1);
            }
            prof += 1;
        } else if ch == fecha {
            prof -= 1;
            if prof == 0 {
                return &trecho[inicio.unwrap()..i];
            }
        }
        i += 1;
    }
    panic!("bloco {abre}..{fecha} nao fechado");
}
