//! Gravação e publicação do descritor parcial.
use super::{
    FalhaDaGravacao, Modo, Politica, conferir_destino, criar_temporario, diretorio_real,
    prefixo_do_parcial, sincronizar_pasta, varrer_orfaos,
};
use std::fmt;
use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Component, Path, PathBuf};

/// Temporário `0600` no diretório do destino, ainda não publicado.
/// Removido no `Drop` se não for confirmado.
pub(crate) struct Parcial {
    temporario: PathBuf,
    destino: PathBuf,
    arquivo: Option<File>,
    politica: Politica,
    escritos: u64,
    confirmado: bool,
}

impl Parcial {
    /// Confere nome, diretório real e destino; varre órfãos antigos do
    /// mesmo nome e cria o temporário no diretório real.
    pub(crate) fn abrir(destino: &Path, politica: Politica) -> Result<Self, FalhaDaGravacao> {
        let nome = destino
            .file_name()
            .filter(|_| {
                !matches!(
                    destino.components().next_back(),
                    Some(Component::ParentDir | Component::CurDir | Component::RootDir)
                )
            })
            .ok_or(FalhaDaGravacao::SemNomeDeArquivo)?
            .to_owned();
        let pasta = diretorio_real(destino, politica)?;
        let destino = pasta.join(&nome);
        conferir_destino(&destino, politica.modo)?;
        let prefixo = prefixo_do_parcial(&nome);
        varrer_orfaos(&pasta, &prefixo);
        let (temporario, arquivo) = criar_temporario(&pasta, &prefixo)?;
        Ok(Self {
            temporario,
            destino,
            arquivo: Some(arquivo),
            politica,
            escritos: 0,
            confirmado: false,
        })
    }

    pub(crate) fn escrever(&mut self, bytes: &[u8]) -> Result<(), FalhaDaGravacao> {
        let total = u64::try_from(bytes.len())
            .map_or(u64::MAX, |novos| self.escritos.saturating_add(novos));
        if self.politica.limite.is_some_and(|limite| total > limite) {
            return Err(FalhaDaGravacao::AcimaDoLimite);
        }
        let arquivo = self
            .arquivo
            .as_mut()
            .ok_or(FalhaDaGravacao::EscritaFalhou)?;
        arquivo
            .write_all(bytes)
            .map_err(|erro| FalhaDaGravacao::ErroDeIoNaEscrita(erro.kind()))?;
        self.escritos = total;
        Ok(())
    }

    /// Releitura pelo descritor original, sem reabrir o caminho.
    pub(crate) fn leitor(&mut self) -> Result<&mut File, FalhaDaGravacao> {
        self.arquivo
            .as_mut()
            .ok_or(FalhaDaGravacao::EscritaFalhou)
    }

    /// `sync_all` e fecha o temporário; depois disso não há escrita.
    pub(crate) fn sincronizar(&mut self) -> Result<(), FalhaDaGravacao> {
        if let Some(arquivo) = self.arquivo.take() {
            arquivo
                .sync_all()
                .map_err(|erro| FalhaDaGravacao::ErroDeIoNaEscrita(erro.kind()))?;
        }
        Ok(())
    }

    pub(crate) fn temporario(&self) -> &Path {
        &self.temporario
    }

    /// Publica no nome final: `hard_link` (exclusivo, nunca sobrescreve)
    /// ou `rename` (substituição). O temporário some em qualquer caso.
    pub(crate) fn confirmar(mut self) -> Result<(), FalhaDaGravacao> {
        self.sincronizar()?;
        match self.politica.modo {
            Modo::Exclusivo => {
                fs::hard_link(&self.temporario, &self.destino).map_err(|erro| {
                    if erro.kind() == ErrorKind::AlreadyExists {
                        FalhaDaGravacao::DestinoJaExiste
                    } else {
                        FalhaDaGravacao::ConfirmacaoFalhou(erro.kind())
                    }
                })?;
            }
            Modo::Substituir => {
                conferir_destino(&self.destino, Modo::Substituir)?;
                fs::rename(&self.temporario, &self.destino)
                    .map_err(|erro| FalhaDaGravacao::ConfirmacaoFalhou(erro.kind()))?;
                self.confirmado = true;
            }
        }
        sincronizar_pasta(&self.destino);
        Ok(())
    }
}

impl Drop for Parcial {
    fn drop(&mut self) {
        drop(self.arquivo.take());
        if !self.confirmado {
            let _ = fs::remove_file(&self.temporario);
        }
    }
}

impl fmt::Debug for Parcial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Parcial")
            .field("temporario", &self.temporario)
            .field("destino", &self.destino)
            .finish_non_exhaustive()
    }
}

/// Dois parciais são o mesmo pelo caminho (o conteúdo não é comparado).
impl PartialEq for Parcial {
    fn eq(&self, outro: &Self) -> bool {
        self.temporario == outro.temporario && self.destino == outro.destino
    }
}

impl Eq for Parcial {}
