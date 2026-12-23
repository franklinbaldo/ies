//! Interface de linha de comando de `ies repo`.
use super::{clonar_repo, criar_repo, listar_repos, publicar_repo, receber_repo, ver_repo};
use crate::Cli;
use clap::{Args, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Args)]
pub(crate) struct RepoArgs {
    #[command(subcommand)]
    acao: RepoAcao,
}

#[derive(Debug, Subcommand)]
enum RepoAcao {
    /// Lista os textos padrão da unidade que guardam um repositório Git
    Listar,
    /// Mostra os metadados do repositório Git guardado em um texto padrão
    Ver {
        /// Nome exato do texto padrão
        nome: String,
    },
    /// Cria um texto padrão com um repositório Git vazio (prévia sem --confirmar)
    Criar {
        /// Nome do texto padrão
        nome: String,
        #[arg(long)]
        confirmar: bool,
    },
    /// Empacota e publica o repositório local no texto padrão (prévia sem --confirmar)
    Publicar {
        /// Nome do texto padrão
        nome: String,
        /// Pasta do repositório local (padrão: diretório atual)
        #[arg(default_value = ".")]
        pasta: PathBuf,
        /// Recusa publicar se o SHA-256 atual do texto padrão divergir
        #[arg(long)]
        esperado: Option<String>,
        #[arg(long)]
        confirmar: bool,
    },
    /// Clona o repositório Git de um texto padrão para uma pasta nova ou vazia
    Clonar {
        /// Nome do texto padrão
        nome: String,
        /// Pasta de destino do clone
        destino: PathBuf,
    },
    /// Importa os objetos do bundle do texto padrão para o repositório local
    Receber {
        /// Nome do texto padrão
        nome: String,
        /// Pasta do repositório local (padrão: diretório atual)
        #[arg(default_value = ".")]
        pasta: PathBuf,
    },
}

pub(crate) fn executar(cli: &Cli, args: &RepoArgs) -> anyhow::Result<()> {
    let unidade = cli.unidade.as_deref();
    match &args.acao {
        RepoAcao::Listar => {
            let repos = listar_repos(unidade)?;
            if cli.json {
                println!("{}", serde_json::to_string(&repos)?);
            } else if repos.is_empty() {
                println!("Nenhum repositório Git encontrado nos textos padrão da unidade.");
            } else {
                for r in repos {
                    let sha_curto = r.sha256.get(..12).unwrap_or(&r.sha256);
                    println!(
                        "{} | id={} | head={} | refs={} | {} bytes | sha256={sha_curto}",
                        r.nome,
                        r.id,
                        if r.head.is_empty() { "-" } else { &r.head },
                        r.refs.len(),
                        r.bytes
                    );
                }
            }
        }
        RepoAcao::Ver { nome } => {
            let info = ver_repo(unidade, nome)?;
            if cli.json {
                println!("{}", serde_json::to_string(&info)?);
            } else {
                println!(
                    "Repositório '{}' (id={}) na unidade {}",
                    info.nome, info.id, info.unidade
                );
                println!("Remoto: {}", info.remoto);
                println!(
                    "HEAD: {}",
                    if info.head.is_empty() {
                        "(vazio)"
                    } else {
                        &info.head
                    }
                );
                println!("Tamanho: {} bytes | SHA-256: {}", info.bytes, info.sha256);
                for (r, sha) in info.refs {
                    println!("  {sha} {r}");
                }
            }
        }
        RepoAcao::Criar { nome, confirmar } => {
            let criado = criar_repo(unidade, nome, *confirmar)?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::json!({ "nome": nome, "confirmado": confirmar, "criado": criado })
                );
            } else if criado {
                println!("Repositório '{nome}' criado em texto padrão.");
            } else {
                println!("Prévia: criaria texto padrão '{nome}' com repositório Git vazio.");
            }
        }
        RepoAcao::Publicar {
            nome,
            pasta,
            esperado,
            confirmar,
        } => {
            let res = publicar_repo(unidade, nome, pasta, esperado.as_deref(), *confirmar)?;
            if cli.json {
                println!("{}", serde_json::to_string(&res)?);
            } else if res.confirmado {
                println!(
                    "Repositório '{}' publicado ({} bytes, {} refs, sha256={}).",
                    res.nome,
                    res.bytes,
                    res.refs,
                    res.sha256.get(..12).unwrap_or(&res.sha256)
                );
            } else {
                println!(
                    "Prévia: publicaria '{}' ({} bytes, {} refs, sha256={}).",
                    res.nome,
                    res.bytes,
                    res.refs,
                    res.sha256.get(..12).unwrap_or(&res.sha256)
                );
            }
        }
        RepoAcao::Clonar { nome, destino } => {
            let info = clonar_repo(unidade, nome, destino)?;
            if cli.json {
                println!("{}", serde_json::to_string(&info)?);
            } else {
                println!(
                    "Repositório '{}' clonado em '{}' (origin={}).",
                    info.nome,
                    destino.display(),
                    info.remoto
                );
            }
        }
        RepoAcao::Receber { nome, pasta } => {
            let info = receber_repo(unidade, nome, pasta)?;
            let _ = info;
            if cli.json {
                println!("{}", serde_json::json!({ "nome": nome, "pasta": pasta }));
            } else {
                println!(
                    "Objetos do repositório '{nome}' importados em '{}'.",
                    pasta.display()
                );
            }
        }
    }
    Ok(())
}
