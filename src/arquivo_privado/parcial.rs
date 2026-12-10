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
    estado: Estado,
    politica: Politica,
    escritos: u64,
}

enum Estado {
    Aberto(File),
    Sincronizado,
    FalhouNaSincronizacao(ErrorKind),
    SubstituiuDestino,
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
            estado: Estado::Aberto(arquivo),
            politica,
            escritos: 0,
        })
    }

    pub(crate) fn escrever(&mut self, bytes: &[u8]) -> Result<(), FalhaDaGravacao> {
        let total = u64::try_from(bytes.len())
            .map_or(u64::MAX, |novos| self.escritos.saturating_add(novos));
        if self.politica.limite.is_some_and(|limite| total > limite) {
            return Err(FalhaDaGravacao::AcimaDoLimite);
        }
        self.leitor()?
            .write_all(bytes)
            .map_err(|erro| FalhaDaGravacao::ErroDeIoNaEscrita(erro.kind()))?;
        self.escritos = total;
        Ok(())
    }

    /// Releitura pelo descritor original, sem reabrir o caminho.
    pub(crate) fn leitor(&mut self) -> Result<&mut File, FalhaDaGravacao> {
        match &mut self.estado {
            Estado::Aberto(arquivo) => Ok(arquivo),
            _ => Err(FalhaDaGravacao::EscritaFalhou),
        }
    }

    /// Sincroniza e fecha o temporário. Uma falha impede a publicação.
    pub(crate) fn sincronizar(&mut self) -> Result<(), FalhaDaGravacao> {
        self.sincronizar_com(File::sync_all)
    }

    pub(super) fn sincronizar_com(
        &mut self,
        sincronizar: impl FnOnce(&File) -> std::io::Result<()>,
    ) -> Result<(), FalhaDaGravacao> {
        let resultado = match &self.estado {
            Estado::Aberto(arquivo) => sincronizar(arquivo),
            Estado::Sincronizado | Estado::SubstituiuDestino => return Ok(()),
            Estado::FalhouNaSincronizacao(motivo) => {
                return Err(FalhaDaGravacao::ErroDeIoNaEscrita(*motivo));
            }
        };
        match resultado {
            Ok(()) => {
                self.estado = Estado::Sincronizado;
                Ok(())
            }
            Err(erro) => {
                let motivo = erro.kind();
                self.estado = Estado::FalhouNaSincronizacao(motivo);
                Err(FalhaDaGravacao::ErroDeIoNaEscrita(motivo))
            }
        }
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
                self.estado = Estado::SubstituiuDestino;
            }
        }
        sincronizar_pasta(&self.destino);
        Ok(())
    }
}

impl Drop for Parcial {
    fn drop(&mut self) {
        let estado = std::mem::replace(&mut self.estado, Estado::Sincronizado);
        if !matches!(estado, Estado::SubstituiuDestino) {
            drop(estado);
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
