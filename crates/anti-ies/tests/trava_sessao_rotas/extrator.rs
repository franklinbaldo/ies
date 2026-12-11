//! Extrator estrutural de rotas `acao`, `acao_ajax` e guardas de sessão.
use super::fonte::{
    bloco_delimitado, corpo_funcao, ler_fonte, raiz_anti_ies, remover_comentarios_e_testes,
    tentar_pular_string,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub(crate) struct RotasExtraidas {
    pub(crate) acoes_controlador: BTreeSet<String>,
    pub(crate) acao_editor: String,
    pub(crate) acoes_ajax: BTreeSet<String>,
}

fn eh_identificador_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn modulo_por_arquivo(rel: &Path) -> String {
    let s = rel.to_string_lossy().replace('\\', "/");
    let sem_src = s.strip_prefix("src/").unwrap_or(&s);
    let sem_ext = sem_src.strip_suffix(".rs").unwrap_or(sem_src);
    if sem_ext == "lib" {
        "crate".to_owned()
    } else {
        format!("crate::{}", sem_ext.replace('/', "::"))
    }
}

fn coletar_rs_recursivo(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entradas.sort();
    for caminho in entradas {
        if caminho.is_dir() {
            coletar_rs_recursivo(&caminho, saida);
        } else if caminho.extension().is_some_and(|e| e == "rs") {
            let nome = caminho.file_name().unwrap().to_string_lossy();
            if matches!(nome.as_ref(), "tests.rs" | "testes.rs" | "trava_sessao.rs")
                || nome.starts_with("tests_")
                || nome.starts_with("testes_")
            {
                continue;
            }
            let rel = caminho.strip_prefix(raiz_anti_ies()).unwrap();
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            if rel_s.contains("/tests/") {
                continue;
            }
            saida.push(rel.to_path_buf());
        }
    }
}

fn coletar_constantes(arquivos: &[PathBuf]) -> BTreeMap<String, String> {
    let mut mapa = BTreeMap::new();
    let mut fontes_limpas = Vec::with_capacity(arquivos.len());
    for rel in arquivos {
        let modulo = modulo_por_arquivo(rel);
        let limpo = remover_comentarios_e_testes(&ler_fonte(&rel.to_string_lossy()));
        for linha in limpo.lines() {
            let l = linha.trim();
            if (l.starts_with("const ") || l.starts_with("pub"))
                && let Some(pos) = l.find("const ")
                && (pos == 0 || !eh_identificador_char(l.as_bytes()[pos - 1]))
                && let Some((esq, dir)) = l[pos + 6..].split_once('=')
            {
                let nome = esq.split(':').next().unwrap().trim();
                if let Some(valor) = extrair_unica_string(dir.trim()) {
                    mapa.insert(format!("{modulo}::{nome}"), valor);
                }
            }
        }
        fontes_limpas.push((modulo, limpo));
    }
    for (modulo, limpo) in &fontes_limpas {
        let mut cursor = limpo.as_str();
        while let Some(pos) = cursor.find("use ") {
            let apos = &cursor[pos + 4..];
            if let Some(fim) = apos.find(';') {
                let stmt = apos[..fim].trim();
                if !stmt.contains('"')
                    && let Some((orig, alias)) = stmt.split_once(" as ")
                {
                    let orig = orig.trim();
                    let alias = alias.trim();
                    let resolvido = if orig.starts_with("crate::") {
                        orig.to_owned()
                    } else {
                        format!("{modulo}::{orig}")
                    };
                    if let Some(valor) = mapa.get(&resolvido).cloned() {
                        mapa.insert(format!("{modulo}::{alias}"), valor);
                    }
                }
                cursor = &apos[fim + 1..];
            } else {
                break;
            }
        }
    }
    let avancada = remover_comentarios_e_testes(&ler_fonte("src/pesquisa_documento/avancada.rs"));
    for nome in ["UNIDADE", "ASSUNTO"] {
        let marcador = format!("const {nome}:");
        if let Some(pos) = avancada.find(&marcador) {
            let bloco = bloco_delimitado(&avancada[pos..], '{', '}');
            if let Some(acao_pos) = bloco.find("acao:")
                && let Some(val) = extrair_unica_string(&bloco[acao_pos + 5..])
            {
                mapa.insert(
                    format!("crate::pesquisa_documento::avancada::{nome}.acao"),
                    val,
                );
            }
        }
    }
    mapa
}

fn extrair_unica_string(trecho: &str) -> Option<String> {
    let inicio = trecho.find('"')?;
    let resto = &trecho[inicio + 1..];
    let mut valor = String::new();
    let mut chars = resto.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            valor.push(chars.next()?);
        } else if c == '"' {
            return Some(valor);
        } else {
            valor.push(c);
        }
    }
    None
}

fn extrair_literais_e_caminhos(
    padrao: &str,
    modulo_atual: &str,
    constantes: &BTreeMap<String, String>,
    saida: &mut BTreeSet<String>,
) {
    let bytes = padrao.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"'
            && let Some(s) = extrair_unica_string(&padrao[i..])
        {
            let len = tentar_pular_string(&bytes[i..]).unwrap_or(1);
            if !s.is_empty() {
                saida.insert(s);
            }
            i += len;
            continue;
        }
        if (bytes[i].is_ascii_alphabetic() || bytes[i] == b'_')
            && (i == 0 || !eh_identificador_char(bytes[i - 1]))
        {
            let inicio = i;
            while i < bytes.len()
                && (eh_identificador_char(bytes[i]) || bytes[i] == b':' || bytes[i] == b'.')
            {
                i += 1;
            }
            let token = &padrao[inicio..i];
            if matches!(token, "Some" | "None" | "if" | "eh_controlador_sei") {
                continue;
            }
            if token.starts_with("crate::") {
                let v = constantes.get(token).unwrap_or_else(|| {
                    panic!("constante nao resolvida em {modulo_atual}: {token}")
                });
                saida.insert(v.clone());
            } else if token.contains("::")
                || token.chars().all(|c| c.is_ascii_uppercase() || c == '_')
            {
                let local = format!("{modulo_atual}::{token}");
                let em_rotas = format!("crate::{token}");
                let v = constantes
                    .get(&local)
                    .or_else(|| constantes.get(&em_rotas))
                    .unwrap_or_else(|| {
                        panic!("constante nao resolvida em {modulo_atual}: {token}")
                    });
                saida.insert(v.clone());
            } else if token.contains(".acao") {
                let local = format!("{modulo_atual}::{token}");
                if let Some(v) = constantes.get(&local) {
                    saida.insert(v.clone());
                }
            }
            continue;
        }
        i += 1;
    }
}

fn remover_guarda_if(padrao: &str) -> &str {
    let bytes = padrao.as_bytes();
    let mut i = 0;
    let mut prof_paren = 0usize;
    let mut prof_chaves = 0usize;
    let mut prof_colchetes = 0usize;
    while i < bytes.len() {
        if let Some(s) = tentar_pular_string(&bytes[i..]) {
            i += s;
            continue;
        }
        match bytes[i] {
            b'(' => prof_paren += 1,
            b')' => prof_paren = prof_paren.saturating_sub(1),
            b'{' => prof_chaves += 1,
            b'}' => prof_chaves = prof_chaves.saturating_sub(1),
            b'[' => prof_colchetes += 1,
            b']' => prof_colchetes = prof_colchetes.saturating_sub(1),
            _ if prof_paren == 0
                && prof_chaves == 0
                && prof_colchetes == 0
                && bytes[i..].starts_with(b"if")
                && (i == 0 || !eh_identificador_char(bytes[i - 1]))
                && bytes.get(i + 2).is_none_or(|b| !eh_identificador_char(*b)) =>
            {
                return padrao[..i].trim();
            }
            _ => {}
        }
        i += 1;
    }
    padrao
}

fn extrair_bracos_match(
    corpo_match: &str,
    modulo_atual: &str,
    constantes: &BTreeMap<String, String>,
    acoes: &mut BTreeSet<String>,
    acoes_ajax: &mut BTreeSet<String>,
) {
    let bytes = corpo_match.as_bytes();
    let mut i = 0;
    let mut prof_chaves = 0usize;
    let mut prof_paren = 0usize;
    let mut prof_colchetes = 0usize;
    let mut inicio_braco = 0usize;
    while i < bytes.len() {
        if let Some(s) = tentar_pular_string(&bytes[i..]) {
            i += s;
            continue;
        }
        match bytes[i] {
            b'(' => prof_paren += 1,
            b')' => prof_paren = prof_paren.saturating_sub(1),
            b'[' => prof_colchetes += 1,
            b']' => prof_colchetes = prof_colchetes.saturating_sub(1),
            b'{' => prof_chaves += 1,
            b'}' => {
                prof_chaves = prof_chaves.saturating_sub(1);
                if prof_chaves == 0 && prof_paren == 0 && prof_colchetes == 0 {
                    inicio_braco = i + 1;
                }
            }
            b',' if prof_chaves == 0 && prof_paren == 0 && prof_colchetes == 0 => {
                inicio_braco = i + 1;
            }
            b'=' if prof_chaves == 0
                && prof_paren == 0
                && prof_colchetes == 0
                && i + 1 < bytes.len()
                && bytes[i + 1] == b'>' =>
            {
                let padrao = corpo_match[inicio_braco..i].trim();
                if let Some(pos_ajax) = padrao.find("parametro_unico(alvo, \"acao_ajax\")") {
                    let apos = &padrao[pos_ajax..];
                    if let Some(pos_some) = apos.find("Some(") {
                        let inner = bloco_delimitado(&apos[pos_some..], '(', ')');
                        extrair_literais_e_caminhos(inner, modulo_atual, constantes, acoes_ajax);
                    }
                } else if !padrao.starts_with("None") && padrao != "_" {
                    let cabeca = remover_guarda_if(padrao);
                    if let Some(pos_some) = cabeca.find("Some(") {
                        let inner = bloco_delimitado(&cabeca[pos_some..], '(', ')');
                        extrair_literais_e_caminhos(inner, modulo_atual, constantes, acoes);
                    } else {
                        extrair_literais_e_caminhos(cabeca, modulo_atual, constantes, acoes);
                    }
                }
                i += 2;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
}

pub(crate) fn extrair_rotas_autoritativas() -> RotasExtraidas {
    let mut arquivos = Vec::new();
    coletar_rs_recursivo(&raiz_anti_ies().join("src"), &mut arquivos);
    let constantes = coletar_constantes(&arquivos);

    let mut acoes = BTreeSet::new();
    let mut acoes_ajax = BTreeSet::new();

    let rotas = remover_comentarios_e_testes(&ler_fonte("src/rotas.rs"));
    let responder = corpo_funcao(&rotas, "pub(crate) fn responder(");
    if let Some(pos) = responder.find("parametro_unico(alvo, \"acao\"),") {
        let apos = &responder[pos..];
        if let Some(some_pos) = apos.find("Some(") {
            let inner = bloco_delimitado(&apos[some_pos..], '(', ')');
            extrair_literais_e_caminhos(inner, "crate::rotas", &constantes, &mut acoes);
        }
    }
    let pos_match = responder
        .find("match parametro_unico(alvo, \"acao\")")
        .expect("match principal em rotas.rs");
    let corpo_match = bloco_delimitado(&responder[pos_match..], '{', '}');
    extrair_bracos_match(
        corpo_match,
        "crate::rotas",
        &constantes,
        &mut acoes,
        &mut acoes_ajax,
    );

    let catalogos = remover_comentarios_e_testes(&ler_fonte("src/rotas/catalogos.rs"));
    let pos_cat = catalogos
        .find("match parametro_unico(alvo, \"acao\")?")
        .expect("match em catalogos.rs");
    let corpo_cat = bloco_delimitado(&catalogos[pos_cat..], '{', '}');
    extrair_bracos_match(
        corpo_cat,
        "crate::rotas::catalogos",
        &constantes,
        &mut acoes,
        &mut acoes_ajax,
    );

    let documentais = remover_comentarios_e_testes(&ler_fonte("src/rotas/documentais.rs"));
    let pos_doc = documentais
        .find("parametro_unico(alvo, \"acao\")")
        .expect("matches em documentais.rs");
    let pos_some = documentais[pos_doc..].find("Some(").unwrap() + pos_doc;
    let inner_doc = bloco_delimitado(&documentais[pos_some..], '(', ')');
    extrair_literais_e_caminhos(
        inner_doc,
        "crate::rotas::documentais",
        &constantes,
        &mut acoes,
    );

    let grupo_email = remover_comentarios_e_testes(&ler_fonte("src/grupo_email.rs"));
    let rotear_email = corpo_funcao(&grupo_email, "pub(crate) fn rotear(");
    let pos_m = rotear_email.find("matches!(acao,").unwrap();
    let inner_email = bloco_delimitado(&rotear_email[pos_m..], '(', ')');
    let (_, pats) = inner_email.split_once(',').unwrap();
    extrair_literais_e_caminhos(pats, "crate::grupo_email", &constantes, &mut acoes);

    let assinaturas = remover_comentarios_e_testes(&ler_fonte("src/assinaturas_externas.rs"));
    let rotear_ass = corpo_funcao(&assinaturas, "pub(crate) fn rotear(");
    let pos_ass = rotear_ass
        .find("match parametro_unico(alvo, \"acao\")")
        .unwrap();
    let corpo_ass = bloco_delimitado(&rotear_ass[pos_ass..], '{', '}');
    extrair_bracos_match(
        corpo_ass,
        "crate::assinaturas_externas",
        &constantes,
        &mut acoes,
        &mut acoes_ajax,
    );

    let sessao = remover_comentarios_e_testes(&ler_fonte("src/rotas/sessao.rs"));
    let identificar = corpo_funcao(&sessao, "pub(super) fn identificar(");
    let mut cursor = identificar;
    while let Some(pos) = cursor.find("Some(") {
        let inner = bloco_delimitado(&cursor[pos..], '(', ')');
        if !inner.contains("grupo_unidade_") {
            extrair_literais_e_caminhos(
                inner,
                "crate::rotas::sessao",
                &constantes,
                &mut acoes_ajax,
            );
        }
        cursor = &cursor[pos + 5..];
    }
    let avancada = remover_comentarios_e_testes(&ler_fonte("src/pesquisa_documento/avancada.rs"));
    let eh_auto = corpo_funcao(&avancada, "pub(crate) fn eh_autocomplete(");
    let pos_auto = eh_auto
        .find("match parametro_unico(alvo, \"acao_ajax\")")
        .unwrap();
    let corpo_auto = bloco_delimitado(&eh_auto[pos_auto..], '{', '}');
    let mut cursor_auto = corpo_auto;
    while let Some(pos) = cursor_auto.find("acao == ") {
        let apos = &cursor_auto[pos + "acao == ".len()..];
        let rhs = apos.split("=>").next().unwrap_or(apos);
        extrair_literais_e_caminhos(
            rhs,
            "crate::pesquisa_documento::avancada",
            &constantes,
            &mut acoes_ajax,
        );
        cursor_auto = apos;
    }

    assert!(
        acoes.remove("editor_salvar"),
        "editor_salvar deve estar registrado em rotas.rs"
    );

    let mut todas = acoes.clone();
    todas.insert("editor_salvar".to_owned());
    verificar_cobertura_submodulos(&arquivos, &constantes, &todas, &acoes_ajax);

    RotasExtraidas {
        acoes_controlador: acoes,
        acao_editor: "editor_salvar".to_owned(),
        acoes_ajax,
    }
}

fn verificar_cobertura_submodulos(
    arquivos: &[PathBuf],
    constantes: &BTreeMap<String, String>,
    acoes: &BTreeSet<String>,
    acoes_ajax: &BTreeSet<String>,
) {
    for rel in arquivos {
        let rel_s = rel.to_string_lossy().replace('\\', "/");
        if matches!(
            rel_s.as_str(),
            "src/lib.rs"
                | "src/main.rs"
                | "src/rotas.rs"
                | "src/rotas/catalogos.rs"
                | "src/rotas/documentais.rs"
                | "src/rotas/navegacao.rs"
                | "src/rotas/sessao.rs"
        ) {
            continue;
        }
        let modulo = modulo_por_arquivo(rel);
        let limpo = remover_comentarios_e_testes(&ler_fonte(&rel_s));
        for (chave, conjunto) in [("acao", acoes), ("acao_ajax", acoes_ajax)] {
            for padrao_busca in [
                format!("parametro_unico(alvo, \"{chave}\")"),
                format!("parametro(alvo, \"{chave}\")"),
                format!("unico(alvo, \"{chave}\")"),
            ] {
                let mut cursor = limpo.as_str();
                while let Some(pos) = cursor.find(&padrao_busca) {
                    let apos = &cursor[pos + padrao_busca.len()..];
                    let trim = apos.trim_start();
                    if let Some(rest) = trim
                        .strip_prefix("== Some(")
                        .or_else(|| trim.strip_prefix("!= Some("))
                    {
                        let envolto = format!("({rest}");
                        let inner = bloco_delimitado(&envolto, '(', ')');
                        let mut achados = BTreeSet::new();
                        extrair_literais_e_caminhos(inner, &modulo, constantes, &mut achados);
                        for item in achados {
                            assert!(
                                conjunto.contains(&item),
                                "acao '{item}' ({chave}) em {rel_s} ausente do conjunto autoritativo"
                            );
                        }
                    } else if trim.starts_with(',')
                        && cursor[..pos].trim_end().ends_with("matches!(")
                    {
                        let envolto = format!("({apos}");
                        let inner = bloco_delimitado(&envolto, '(', ')');
                        if let Some((_, rhs)) = inner.split_once(',') {
                            let mut achados = BTreeSet::new();
                            extrair_literais_e_caminhos(rhs, &modulo, constantes, &mut achados);
                            for item in achados {
                                assert!(
                                    conjunto.contains(&item),
                                    "acao '{item}' ({chave}) em {rel_s} ausente do conjunto autoritativo"
                                );
                            }
                        }
                    }
                    cursor = apos;
                }
            }
        }
    }
}
