//! Resolução do perfil padrão em `~/.ies/` quando nenhuma variável de
//! ambiente de caminho (`IES_CONFIG_FILE`, `IES_URL_CONTROLE_FILE`,
//! `IES_COOKIE_FILE`, `IES_ORIGEM_FILE`, `IES_CREDENCIAIS_FILE`) está ativa.
use crate::arquivo_privado::{self, Politica};
use std::path::{Component, Path, PathBuf};

const ARQUIVO_PERFIL_ATIVO: &str = "perfil-ativo";

fn nome_de_perfil_seguro(nome: &str) -> bool {
    let mut partes = Path::new(nome).components();
    matches!(
        (partes.next(), partes.next()),
        (Some(Component::Normal(parte)), None)
            if parte == nome && !nome.contains(['/', '\\']) && !nome.starts_with('.')
    )
}

/// Pasta do perfil padrão em `<pasta_pessoal>/.ies/<perfil>`:
/// 1. Lê `~/.ies/perfil-ativo` (arquivo regular, nome seguro) se apontar para
///    uma pasta contendo `ies-config.json`.
/// 2. Caso contrário, se houver exatamente uma subpasta com `ies-config.json`
///    em `~/.ies/`, usa-a automaticamente (sem adivinhar quando há 2+).
pub(crate) fn perfil_padrao_em(pasta_pessoal: &Path) -> Option<PathBuf> {
    let raiz = pasta_pessoal.join(".ies");
    if let Some(nome) = ler_perfil_ativo(&raiz) {
        let pasta = raiz.join(nome);
        if pasta.join("ies-config.json").is_file() {
            return Some(pasta);
        }
    }
    let entradas = std::fs::read_dir(&raiz).ok()?;
    let mut candidatos = Vec::new();
    for entrada in entradas.flatten() {
        let Ok(tipo) = entrada.file_type() else {
            continue;
        };
        if !tipo.is_dir() || tipo.is_symlink() {
            continue;
        }
        let nome = entrada.file_name();
        let Some(nome_str) = nome.to_str() else {
            continue;
        };
        if !nome_de_perfil_seguro(nome_str) {
            continue;
        }
        let pasta = entrada.path();
        if pasta.join("ies-config.json").is_file() {
            candidatos.push(pasta);
            if candidatos.len() > 1 {
                return None;
            }
        }
    }
    candidatos.pop()
}

fn ler_perfil_ativo(raiz: &Path) -> Option<String> {
    let caminho = raiz.join(ARQUIVO_PERFIL_ATIVO);
    let texto = arquivo_privado::ler(&caminho, 256).ok()?;
    let nome = texto.trim();
    if nome.is_empty() || !nome_de_perfil_seguro(nome) {
        return None;
    }
    Some(nome.to_owned())
}

/// Registra `<perfil>` como padrão em `~/.ies/perfil-ativo` caso ainda não
/// exista um perfil ativo gravado. Retorna `true` se `<perfil>` ficou ativo
/// por padrão; nunca sobrescreve outro perfil já definido como ativo.
pub(crate) fn registrar_perfil_ativo_se_ausente(pasta_pessoal: &Path, perfil: &str) -> bool {
    if !nome_de_perfil_seguro(perfil) {
        return false;
    }
    let raiz = pasta_pessoal.join(".ies");
    if let Some(atual) = ler_perfil_ativo(&raiz) {
        return atual == perfil;
    }
    let destino = raiz.join(ARQUIVO_PERFIL_ATIVO);
    let conteudo = format!("{perfil}\n");
    arquivo_privado::gravar(
        &destino,
        conteudo.as_bytes(),
        Politica::exclusiva().diretorio_do_ies(),
    )
    .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pasta_temp(sufixo: &str) -> PathBuf {
        let pasta =
            std::env::temp_dir().join(format!("ies-perfil-padrao-{}-{sufixo}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        pasta
    }

    #[test]
    fn resolve_perfil_unico_mesmo_sem_arquivo_perfil_ativo() {
        let home = pasta_temp("unico");
        let perfil = home.join(".ies/sei.ro.test");
        std::fs::create_dir_all(&perfil).unwrap();
        std::fs::write(perfil.join("ies-config.json"), b"{}").unwrap();
        assert_eq!(perfil_padrao_em(&home), Some(perfil));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn dois_perfis_sem_perfil_ativo_nao_adivinha() {
        let home = pasta_temp("ambiguo");
        for nome in ["a", "b"] {
            let p = home.join(".ies").join(nome);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join("ies-config.json"), b"{}").unwrap();
        }
        assert_eq!(perfil_padrao_em(&home), None);
        assert!(registrar_perfil_ativo_se_ausente(&home, "b"));
        // Não sobrescreve o perfil ativo já definido.
        assert!(!registrar_perfil_ativo_se_ausente(&home, "a"));
        assert_eq!(perfil_padrao_em(&home), Some(home.join(".ies/b")));
        let _ = std::fs::remove_dir_all(&home);
    }
}
