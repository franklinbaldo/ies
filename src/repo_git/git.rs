//! Operações Git usando o executável `git` do sistema e arquivos temporários
//! removidos automaticamente ao sair de escopo.
use super::ErroRepo;
use super::envelope::{CabecalhoDoRepo, Pacote};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

pub(crate) const ESQUEMA_REMOTO: &str = "ies::";

/// Endereço de um repositório guardado em Texto Padrão:
/// `ies::<host>/<unidade>/<nome>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Endereco {
    pub(crate) host: String,
    pub(crate) unidade: String,
    pub(crate) nome: String,
}

pub(crate) fn formatar_remoto(host: &str, unidade: &str, nome: &str) -> String {
    format!("{ESQUEMA_REMOTO}{host}/{unidade}/{nome}")
}

pub(crate) fn interpretar_remoto(url: &str) -> Option<Endereco> {
    let resto = url.strip_prefix(ESQUEMA_REMOTO)?;
    let (host, caminho) = resto.split_once('/')?;
    let (unidade, nome) = caminho.rsplit_once('/')?;
    if host.is_empty() || unidade.is_empty() || nome.is_empty() {
        return None;
    }
    Some(Endereco {
        host: host.to_owned(),
        unidade: unidade.to_owned(),
        nome: nome.to_owned(),
    })
}

struct ArquivoTemporario(PathBuf);

impl ArquivoTemporario {
    fn novo(prefixo: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let caminho =
            std::env::temp_dir().join(format!("{prefixo}-{}-{n}.bundle", std::process::id()));
        Self(caminho)
    }
}

impl Drop for ArquivoTemporario {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn rodar_git(pasta: &Path, args: &[&str]) -> Result<String, ErroRepo> {
    let saida = Command::new("git")
        .current_dir(pasta)
        .args(args)
        .output()
        .map_err(|erro| ErroRepo::Git(format!("não foi possível executar git: {erro}")))?;
    if !saida.status.success() {
        let err = String::from_utf8_lossy(&saida.stderr).trim().to_owned();
        return Err(ErroRepo::Git(if err.is_empty() {
            format!("git {:?} falhou com status {}", args, saida.status)
        } else {
            err
        }));
    }
    Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
}

fn descobrir_raiz(pasta: &Path) -> Result<PathBuf, ErroRepo> {
    if !pasta.is_dir() {
        return Err(ErroRepo::PastaSemRepositorio(pasta.display().to_string()));
    }
    let saida = Command::new("git")
        .current_dir(pasta)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .map_err(|erro| ErroRepo::Git(format!("não foi possível executar git: {erro}")))?;
    if !saida.status.success() {
        return Err(ErroRepo::PastaSemRepositorio(pasta.display().to_string()));
    }
    let raiz = String::from_utf8_lossy(&saida.stdout).trim().to_owned();
    Ok(PathBuf::from(raiz))
}

/// Empacota todos os ramos (`refs/heads/*`) e etiquetas (`refs/tags/*`) do
/// repositório Git em `pasta` num bundle v2 em memória.
pub(crate) fn empacotar(pasta: &Path) -> Result<Pacote, ErroRepo> {
    let raiz = descobrir_raiz(pasta)?;
    let saida_refs = rodar_git(
        &raiz,
        &[
            "for-each-ref",
            "--format=%(objectname) %(refname)",
            "refs/heads",
            "refs/tags",
        ],
    )?;
    let mut refs = BTreeMap::new();
    for linha in saida_refs.lines() {
        let Some((sha, nome)) = linha.split_once(' ') else {
            continue;
        };
        if !sha.is_empty() && !nome.is_empty() {
            refs.insert(nome.to_owned(), sha.to_owned());
        }
    }
    if refs.is_empty() {
        return Err(ErroRepo::RepositorioSemCommits(raiz.display().to_string()));
    }
    let head = rodar_git(&raiz, &["symbolic-ref", "-q", "HEAD"])
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|h| refs.contains_key(h))
        .unwrap_or_default();
    let temp = ArquivoTemporario::novo("ies-repo-push");
    let mut args = vec!["bundle", "create", temp.0.to_str().unwrap_or_default()];
    let nomes: Vec<&str> = refs.keys().map(String::as_str).collect();
    args.extend(&nomes);
    rodar_git(&raiz, &args)?;
    let dados = std::fs::read(&temp.0)
        .map_err(|erro| ErroRepo::Git(format!("não foi possível ler o bundle gerado: {erro}")))?;
    Ok(Pacote { dados, refs, head })
}

/// Exige que `destino` não exista ou seja um diretório vazio (sem symlink).
fn exigir_destino_livre(destino: &Path) -> Result<(), ErroRepo> {
    match std::fs::symlink_metadata(destino) {
        Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(erro) => Err(ErroRepo::Git(format!(
            "não foi possível inspecionar destino '{}': {erro}",
            destino.display()
        ))),
        Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => {
            Err(ErroRepo::DestinoOcupado(destino.display().to_string()))
        }
        Ok(_) => {
            let ocupado = std::fs::read_dir(destino)
                .map_err(|erro| ErroRepo::Git(erro.to_string()))?
                .next()
                .is_some();
            if ocupado {
                Err(ErroRepo::DestinoOcupado(destino.display().to_string()))
            } else {
                Ok(())
            }
        }
    }
}

/// Importa os objetos de um bundle em um repositório Git existente sem
/// alterar refs locais.
pub(crate) fn receber(pasta: &Path, dados: &[u8]) -> Result<(), ErroRepo> {
    if dados.is_empty() {
        return Ok(());
    }
    let temp = ArquivoTemporario::novo("ies-repo-fetch");
    std::fs::write(&temp.0, dados).map_err(|erro| {
        ErroRepo::Git(format!("não foi possível gravar bundle temporário: {erro}"))
    })?;
    let caminho = temp.0.to_str().unwrap_or_default();
    rodar_git(pasta, &["bundle", "unbundle", caminho])?;
    Ok(())
}

/// Clona um bundle para `destino`, configurando `origin` como
/// `ies::<host>/<unidade>/<nome>` e checkout no branch de `HEAD`.
pub(crate) fn clonar(
    cabecalho: &CabecalhoDoRepo,
    dados: &[u8],
    destino: &Path,
    url_remoto: &str,
) -> Result<(), ErroRepo> {
    exigir_destino_livre(destino)?;
    std::fs::create_dir_all(destino)
        .map_err(|erro| ErroRepo::Git(format!("não foi possível criar destino: {erro}")))?;
    rodar_git(destino, &["init"])?;
    let mut head = cabecalho.head.clone();
    if !dados.is_empty() {
        let temp = ArquivoTemporario::novo("ies-repo-clone");
        std::fs::write(&temp.0, dados)
            .map_err(|erro| ErroRepo::Git(format!("não foi possível gravar bundle: {erro}")))?;
        let saida = rodar_git(
            destino,
            &["bundle", "unbundle", temp.0.to_str().unwrap_or_default()],
        )?;
        let mut ramos = Vec::new();
        for linha in saida.lines() {
            let Some((sha, nome_ref)) = linha.split_once(' ') else {
                continue;
            };
            if let Some(ramo) = nome_ref.strip_prefix("refs/heads/") {
                ramos.push(nome_ref.to_owned());
                let remoto_ref = format!("refs/remotes/origin/{ramo}");
                rodar_git(destino, &["update-ref", &remoto_ref, sha])?;
                if head.is_empty() {
                    head = nome_ref.to_owned();
                }
                if nome_ref == head {
                    rodar_git(destino, &["update-ref", nome_ref, sha])?;
                }
            } else if nome_ref.starts_with("refs/tags/") {
                rodar_git(destino, &["update-ref", nome_ref, sha])?;
            }
        }
        if head.is_empty() {
            if let Some(primeiro) = ramos.into_iter().next() {
                head = primeiro;
            }
        }
        if !head.is_empty() {
            rodar_git(destino, &["symbolic-ref", "HEAD", &head])?;
            rodar_git(destino, &["reset", "--hard", "HEAD"])?;
        }
    }
    rodar_git(destino, &["remote", "add", "origin", url_remoto])?;
    rodar_git(
        destino,
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/*:refs/remotes/origin/*",
        ],
    )?;
    if let Some(ramo) = head.strip_prefix("refs/heads/") {
        let chave_remote = format!("branch.{ramo}.remote");
        let chave_merge = format!("branch.{ramo}.merge");
        rodar_git(destino, &["config", &chave_remote, "origin"])?;
        rodar_git(destino, &["config", &chave_merge, &head])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo_git::envelope::{gerar_envelope, ler_envelope};

    fn pasta_temp(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("ies-repo-git-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn interpreta_e_formata_endereco_remoto() {
        let url = formatar_remoto("sei.exemplo.gov.br", "PGE-RO", "modelos");
        assert_eq!(url, "ies::sei.exemplo.gov.br/PGE-RO/modelos");
        assert_eq!(
            interpretar_remoto(&url),
            Some(Endereco {
                host: "sei.exemplo.gov.br".to_owned(),
                unidade: "PGE-RO".to_owned(),
                nome: "modelos".to_owned(),
            })
        );
        assert_eq!(interpretar_remoto("https://github.com/a/b"), None);
    }

    #[test]
    fn ciclo_completo_empacotar_envelope_clonar_e_receber() {
        let origem = pasta_temp("origem");
        let destino = pasta_temp("clone");
        rodar_git(&origem, &["init", "-b", "main"]).unwrap();
        rodar_git(&origem, &["config", "user.email", "teste@exemplo.gov.br"]).unwrap();
        rodar_git(&origem, &["config", "user.name", "Teste"]).unwrap();
        std::fs::write(origem.join("a.txt"), "versao 1").unwrap();
        rodar_git(&origem, &["add", "a.txt"]).unwrap();
        rodar_git(&origem, &["commit", "-m", "inicial"]).unwrap();

        let pacote = empacotar(&origem).unwrap();
        let html = gerar_envelope(Some(&pacote));
        let (cab, dados) = ler_envelope(&html, "demo").unwrap();
        let url = formatar_remoto("sei.teste", "UN", "demo");
        clonar(&cab, &dados, &destino, &url).unwrap();
        assert_eq!(
            std::fs::read_to_string(destino.join("a.txt")).unwrap(),
            "versao 1"
        );
        let remoto = rodar_git(&destino, &["remote", "get-url", "origin"]).unwrap();
        assert_eq!(remoto.trim(), url);

        std::fs::write(origem.join("b.txt"), "versao 2").unwrap();
        rodar_git(&origem, &["add", "b.txt"]).unwrap();
        rodar_git(&origem, &["commit", "-m", "segundo"]).unwrap();
        let pacote2 = empacotar(&origem).unwrap();
        receber(&destino, &pacote2.dados).unwrap();

        let _ = std::fs::remove_dir_all(&origem);
        let _ = std::fs::remove_dir_all(&destino);
    }
}
