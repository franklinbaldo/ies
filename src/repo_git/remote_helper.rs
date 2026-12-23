//! Implementação do protocolo padrão `gitremote-helpers` para o remoto
//! `ies::<host>/<unidade>/<nome>`, invocada pelo executável `git-remote-ies`.
use super::git;
use super::{publicar_repo, receber_repo, ver_repo};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

pub(super) struct ListaRemota {
    pub(super) sha256: String,
    pub(super) refs: Vec<(String, String)>,
    pub(super) head: String,
}

/// Contrato de operações de rede usadas pelo loop do helper (injetável em testes).
pub(super) trait BackendRemoto {
    fn listar(&mut self) -> anyhow::Result<ListaRemota>;
    fn receber(&mut self) -> anyhow::Result<()>;
    fn publicar(&mut self, esperado_sha256: Option<&str>) -> anyhow::Result<()>;
}

struct BackendSei {
    unidade: String,
    nome: String,
    git_dir: PathBuf,
}

impl BackendRemoto for BackendSei {
    fn listar(&mut self) -> anyhow::Result<ListaRemota> {
        let info = ver_repo(Some(&self.unidade), &self.nome)?;
        Ok(ListaRemota {
            sha256: info.sha256,
            refs: info.refs.into_iter().collect(),
            head: info.head,
        })
    }

    fn receber(&mut self) -> anyhow::Result<()> {
        receber_repo(Some(&self.unidade), &self.nome, &self.git_dir)
    }

    fn publicar(&mut self, esperado_sha256: Option<&str>) -> anyhow::Result<()> {
        publicar_repo(
            Some(&self.unidade),
            &self.nome,
            &self.git_dir,
            esperado_sha256,
            true,
        )?;
        Ok(())
    }
}

fn escrever(saida: &mut impl Write, linhas: &[&str]) -> io::Result<()> {
    for linha in linhas {
        writeln!(saida, "{linha}")?;
    }
    saida.flush()
}

fn ler_lote(primeira: &str, entrada: &mut impl BufRead, prefixo: &str) -> io::Result<Vec<String>> {
    let mut itens = vec![
        primeira
            .strip_prefix(prefixo)
            .unwrap_or(primeira)
            .to_owned(),
    ];
    let mut buf = String::new();
    loop {
        buf.clear();
        if entrada.read_line(&mut buf)? == 0 {
            break;
        }
        let linha = buf.trim_end_matches(['\r', '\n']);
        if linha.is_empty() {
            break;
        }
        itens.push(linha.strip_prefix(prefixo).unwrap_or(linha).to_owned());
    }
    Ok(itens)
}

pub(super) fn conversar(
    backend: &mut impl BackendRemoto,
    entrada: &mut impl BufRead,
    saida: &mut impl Write,
) -> anyhow::Result<()> {
    let mut visto_sha256: Option<String> = None;
    let mut buf = String::new();
    loop {
        buf.clear();
        if entrada.read_line(&mut buf)? == 0 {
            return Ok(());
        }
        let comando = buf.trim_end_matches(['\r', '\n']);
        if comando.is_empty() {
            return Ok(());
        }
        if comando == "capabilities" {
            escrever(saida, &["fetch", "push", ""])?;
        } else if comando == "list" || comando == "list for-push" {
            let lista = backend.listar()?;
            visto_sha256 = Some(lista.sha256);
            for (nome_ref, sha) in lista.refs {
                writeln!(saida, "{sha} {nome_ref}")?;
            }
            if !lista.head.is_empty() {
                writeln!(saida, "@{} HEAD", lista.head)?;
            }
            writeln!(saida)?;
            saida.flush()?;
        } else if comando.starts_with("fetch ") {
            let _ = ler_lote(comando, entrada, "fetch ")?;
            backend.receber()?;
            writeln!(saida)?;
            saida.flush()?;
        } else if comando.starts_with("push ") {
            let refs = ler_lote(comando, entrada, "push ")?;
            let destinos: Vec<String> = refs
                .iter()
                .map(|r| {
                    r.rsplit_once(':')
                        .map_or(r.as_str(), |(_, dst)| dst)
                        .to_owned()
                })
                .collect();
            match backend.publicar(visto_sha256.as_deref()) {
                Ok(()) => {
                    for dst in destinos {
                        writeln!(saida, "ok {dst}")?;
                    }
                }
                Err(erro) => {
                    let motivo = erro
                        .to_string()
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    for dst in destinos {
                        writeln!(saida, "error {dst} {motivo}")?;
                    }
                }
            }
            writeln!(saida)?;
            saida.flush()?;
        } else {
            anyhow::bail!("comando do git não suportado pelo git-remote-ies: {comando}");
        }
    }
}

/// Ponto de entrada do binário `git-remote-ies <remoto> ies::<host>/<unidade>/<nome>`.
pub fn executar_git_remote() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        anyhow::bail!("uso: git-remote-ies REMOTO ies::<host>/<unidade>/<nome>");
    }
    let bruto = &args[2];
    let url = if bruto.starts_with(git::ESQUEMA_REMOTO) {
        bruto.clone()
    } else {
        format!("{}{bruto}", git::ESQUEMA_REMOTO)
    };
    let Some(endereco) = git::interpretar_remoto(&url) else {
        anyhow::bail!("endereço remoto inválido (esperado ies::<host>/<unidade>/<nome>): {bruto}");
    };
    let git_dir = std::env::var_os("GIT_DIR")
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from(".git"), PathBuf::from);
    let _ = Path::new(&git_dir);
    let mut backend = BackendSei {
        unidade: endereco.unidade,
        nome: endereco.nome,
        git_dir,
    };
    conversar(
        &mut backend,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct BackendFalso {
        sha: String,
        recebeu: bool,
        publicado_com: Option<Option<String>>,
    }

    impl BackendRemoto for BackendFalso {
        fn listar(&mut self) -> anyhow::Result<ListaRemota> {
            Ok(ListaRemota {
                sha256: self.sha.clone(),
                refs: vec![("refs/heads/main".to_owned(), "a".repeat(40))],
                head: "refs/heads/main".to_owned(),
            })
        }

        fn receber(&mut self) -> anyhow::Result<()> {
            self.recebeu = true;
            Ok(())
        }

        fn publicar(&mut self, esperado_sha256: Option<&str>) -> anyhow::Result<()> {
            self.publicado_com = Some(esperado_sha256.map(str::to_owned));
            Ok(())
        }
    }

    #[test]
    fn conversa_capabilities_list_fetch_e_push() {
        let entrada = concat!(
            "capabilities\n",
            "list for-push\n",
            "fetch abc refs/heads/main\n\n",
            "push refs/heads/main:refs/heads/main\n\n",
            "\n"
        );
        let mut backend = BackendFalso {
            sha: "deadbeef".to_owned(),
            recebeu: false,
            publicado_com: None,
        };
        let mut saida = Vec::new();
        conversar(
            &mut backend,
            &mut Cursor::new(entrada.as_bytes()),
            &mut saida,
        )
        .unwrap();
        let texto = String::from_utf8(saida).unwrap();
        assert!(texto.contains("fetch\npush\n\n"));
        assert!(texto.contains("@refs/heads/main HEAD\n"));
        assert!(texto.contains("ok refs/heads/main\n"));
        assert!(backend.recebeu);
        assert_eq!(backend.publicado_com, Some(Some("deadbeef".to_owned())));
    }
}
