//! Repositórios Git guardados em Textos Padrão do SEI (`ies repo` e
//! `git-remote-ies`). Contrato: `contracts/cli/repo.md`.
mod cli;
mod envelope;
mod git;
mod remote_helper;

pub(crate) use cli::{RepoArgs, executar as executar_repo};
pub use remote_helper::executar_git_remote;

use crate::unidade_textos_padrao::{
    alterar_texto_padrao, criar_texto_padrao, listar_textos_padrao, obter_conteudo_por_nome,
};
use anyhow::bail;
use envelope::{gerar_envelope, ler_envelope};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

const DESCRICAO_PADRAO: &str = "Repositório Git guardado pelo IES";

#[derive(Debug, thiserror::Error)]
pub(crate) enum ErroRepo {
    #[error("{0} não é um repositório Git")]
    PastaSemRepositorio(String),
    #[error("{0} não tem commit em ramo nem etiqueta para publicar")]
    RepositorioSemCommits(String),
    #[error("o destino '{0}' já existe e não é uma pasta vazia")]
    DestinoOcupado(String),
    #[error("o texto padrão '{0}' não contém um repositório Git válido do IES")]
    TextoSemRepositorio(String),
    #[error("o pacote do repositório '{0}' está corrompido (tamanho, SHA-256 ou bundle inválido)")]
    RepositorioCorrompido(String),
    #[error("falha ao executar git: {0}")]
    Git(String),
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct InfoRepo {
    pub(crate) unidade: String,
    pub(crate) id: String,
    pub(crate) nome: String,
    pub(crate) remoto: String,
    pub(crate) sha256: String,
    pub(crate) bytes: usize,
    pub(crate) head: String,
    pub(crate) refs: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct ResultadoPublicacao {
    pub(crate) nome: String,
    pub(crate) bytes: usize,
    pub(crate) refs: usize,
    pub(crate) sha256: String,
    pub(crate) confirmado: bool,
    pub(crate) criado: bool,
}

pub(crate) fn listar_repos(unidade: Option<&str>) -> anyhow::Result<Vec<InfoRepo>> {
    let (_host, unidade_resolvida, itens) = listar_textos_padrao(unidade)?;
    let mut repos = Vec::new();
    for item in itens {
        if let Ok(info) = ver_repo(Some(&unidade_resolvida), &item.nome) {
            repos.push(info);
        }
    }
    Ok(repos)
}

pub(crate) fn ver_repo(unidade: Option<&str>, nome: &str) -> anyhow::Result<InfoRepo> {
    let Some((host, unidade_resolvida, id, html)) = obter_conteudo_por_nome(unidade, nome)? else {
        bail!("Texto padrão '{nome}' não encontrado na unidade");
    };
    let (cab, _dados) = ler_envelope(&html, nome)?;
    Ok(InfoRepo {
        remoto: git::formatar_remoto(&host, &unidade_resolvida, nome),
        unidade: unidade_resolvida,
        id,
        nome: nome.to_owned(),
        sha256: cab.sha256,
        bytes: cab.bytes,
        head: cab.head,
        refs: cab.refs,
    })
}

pub(crate) fn criar_repo(
    unidade: Option<&str>,
    nome: &str,
    confirmar: bool,
) -> anyhow::Result<bool> {
    if obter_conteudo_por_nome(unidade, nome)?.is_some() {
        bail!("Já existe um texto padrão com o nome '{nome}' na unidade");
    }
    let html = gerar_envelope(None);
    criar_texto_padrao(unidade, nome, DESCRICAO_PADRAO, &html, confirmar)
}

pub(crate) fn publicar_repo(
    unidade: Option<&str>,
    nome: &str,
    pasta: &Path,
    esperado_sha256: Option<&str>,
    confirmar: bool,
) -> anyhow::Result<ResultadoPublicacao> {
    let pacote = git::empacotar(pasta)?;
    let mut hasher = Sha256::new();
    hasher.update(&pacote.dados);
    let sha256 = hex::encode(hasher.finalize());
    let html = gerar_envelope(Some(&pacote));
    let existente = obter_conteudo_por_nome(unidade, nome)?;
    let criado = if let Some((_host, unidade_resolvida, id, atual_html)) = existente {
        let (cab_atual, _) = ler_envelope(&atual_html, nome)?;
        if let Some(esperado) = esperado_sha256
            && cab_atual.sha256 != esperado
        {
            bail!(
                "O repositório '{nome}' mudou no servidor (esperado={esperado}, atual={}). Faça fetch/pull antes de publicar.",
                cab_atual.sha256
            );
        }
        alterar_texto_padrao(Some(&unidade_resolvida), &id, &html, confirmar)?;
        false
    } else {
        if esperado_sha256.is_some_and(|e| !e.is_empty()) {
            bail!("O repositório '{nome}' não existe na unidade, mas --esperado foi informado");
        }
        criar_texto_padrao(unidade, nome, DESCRICAO_PADRAO, &html, confirmar)?;
        true
    };
    Ok(ResultadoPublicacao {
        nome: nome.to_owned(),
        bytes: pacote.dados.len(),
        refs: pacote.refs.len(),
        sha256,
        confirmado: confirmar,
        criado,
    })
}

pub(crate) fn clonar_repo(
    unidade: Option<&str>,
    nome: &str,
    destino: &Path,
) -> anyhow::Result<InfoRepo> {
    let Some((host, unidade_resolvida, id, html)) = obter_conteudo_por_nome(unidade, nome)? else {
        bail!("Texto padrão '{nome}' não encontrado na unidade");
    };
    let (cab, dados) = ler_envelope(&html, nome)?;
    let remoto = git::formatar_remoto(&host, &unidade_resolvida, nome);
    git::clonar(&cab, &dados, destino, &remoto)?;
    Ok(InfoRepo {
        unidade: unidade_resolvida,
        id,
        nome: nome.to_owned(),
        remoto,
        sha256: cab.sha256,
        bytes: cab.bytes,
        head: cab.head,
        refs: cab.refs,
    })
}

pub(crate) fn receber_repo(unidade: Option<&str>, nome: &str, pasta: &Path) -> anyhow::Result<()> {
    let Some((_host, _unidade_resolvida, _id, html)) = obter_conteudo_por_nome(unidade, nome)?
    else {
        bail!("Texto padrão '{nome}' não encontrado na unidade");
    };
    let (_cab, dados) = ler_envelope(&html, nome)?;
    git::receber(pasta, &dados)?;
    Ok(())
}
