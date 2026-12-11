use crate::arquivo_privado::{
    ErroDaTrava, Politica, TravaDeArquivo, conferir_diretorios, travar_com_espera,
};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;

const ESPERA: Duration = Duration::from_secs(10);
const PASSO: Duration = Duration::from_millis(50);

#[derive(Debug, thiserror::Error)]
#[error("{self:?}")]
pub(crate) enum ErroEdicaoDoCofre {
    Pasta(#[from] crate::arquivo_privado::FalhaDaGravacao),
    Arquivo(#[source] io::Error),
    Trava(#[from] ErroDaTrava),
}

/// A trava abrange consulta, escrita e eventual compensação no cofre.
pub(crate) fn travar_edicao(pasta_pessoal: &Path) -> Result<TravaDeArquivo, ErroEdicaoDoCofre> {
    travar(pasta_pessoal, ESPERA)
}

pub(crate) fn travar(
    pasta_pessoal: &Path,
    espera: Duration,
) -> Result<TravaDeArquivo, ErroEdicaoDoCofre> {
    let caminho = pasta_pessoal.join(".ies").join(".cofre.lock");
    conferir_diretorios(
        &caminho,
        Politica::exclusiva()
            .diretorio_do_ies()
            .criando_diretorios(),
    )?;
    let arquivo = abrir(&caminho).map_err(ErroEdicaoDoCofre::Arquivo)?;
    Ok(travar_com_espera(arquivo, espera, PASSO)?)
}

fn abrir(caminho: &Path) -> io::Result<File> {
    match fs::symlink_metadata(caminho) {
        Ok(info) if !info.is_file() => return Err(ErrorKind::InvalidInput.into()),
        Ok(_) => {}
        Err(erro) if erro.kind() == ErrorKind::NotFound => {}
        Err(erro) => return Err(erro),
    }
    let mut opcoes = OpenOptions::new();
    opcoes.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opcoes.mode(0o600);
        #[cfg(target_os = "linux")]
        opcoes.custom_flags(0o400_000 | 0o4_000);
    }
    let arquivo = opcoes.open(caminho)?;
    let info = arquivo.metadata()?;
    if !info.is_file() {
        return Err(ErrorKind::InvalidInput.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if info.permissions().mode() & 0o077 != 0 {
            return Err(ErrorKind::PermissionDenied.into());
        }
    }
    Ok(arquivo)
}
