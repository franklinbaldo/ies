//! Coordena o GET do Controle com os escritores da mesma sessão local.
use super::gravacao::caminho_ao_lado;
use crate::arquivo_privado::ErroArquivoPrivado;
use crate::transporte::FalhaTransporte;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::Path;

/// A trava de leitura vive até o fim da tentativa de GET e da colheita.
/// Sessões sem arquivo de trava continuam legíveis sem criar um arquivo.
pub(crate) fn proteger_leitura_do_controle(
    url_controle: &Path,
) -> Result<Option<File>, FalhaTransporte> {
    let caminho = caminho_ao_lado(url_controle, ".lock");
    let ilegivel = FalhaTransporte::TravaDaSessaoIlegivel;
    let observado = match fs::symlink_metadata(&caminho) {
        Ok(observado) => observado,
        Err(erro) if erro.kind() == ErrorKind::NotFound => return Ok(None),
        Err(erro) => {
            return Err(ilegivel(ErroArquivoPrivado::MetadadosIlegiveis(
                erro.kind(),
            )));
        }
    };
    if observado.file_type().is_symlink() {
        return Err(ilegivel(ErroArquivoPrivado::LinkSimbolico));
    }
    if !observado.is_file() {
        return Err(ilegivel(ErroArquivoPrivado::NaoRegular));
    }
    let mut opcoes = OpenOptions::new();
    opcoes.read(true);
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NOFOLLOW e O_NONBLOCK também cobrem substituição após os metadados.
        opcoes.custom_flags(0o400_000 | 0o4_000);
    }
    let arquivo = opcoes
        .open(&caminho)
        .map_err(|erro| ilegivel(ErroArquivoPrivado::AberturaRecusada(erro.kind())))?;
    if !arquivo
        .metadata()
        .map_err(|erro| ilegivel(ErroArquivoPrivado::MetadadosIlegiveis(erro.kind())))?
        .is_file()
    {
        return Err(ilegivel(ErroArquivoPrivado::NaoRegular));
    }
    match arquivo.try_lock_shared() {
        Ok(()) => Ok(Some(arquivo)),
        Err(TryLockError::WouldBlock) => Err(FalhaTransporte::AtualizacaoDaSessaoEmAndamento),
        Err(TryLockError::Error(erro)) => {
            Err(ilegivel(ErroArquivoPrivado::AberturaRecusada(erro.kind())))
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::sessao_login::{ErroLogin, travar_o_login};
    use std::time::Duration;

    #[test]
    fn leitor_nao_cria_trava_e_compartilha_trava_existente() {
        let ambiente = super::super::tests_apoio::Ambiente::novo();
        let url = &ambiente.arquivos.url_controle;
        assert!(proteger_leitura_do_controle(url).unwrap().is_none());
        assert!(!caminho_ao_lado(url, ".lock").exists());

        let escritor = travar_o_login(url, Duration::ZERO).unwrap();
        assert!(matches!(
            proteger_leitura_do_controle(url),
            Err(FalhaTransporte::AtualizacaoDaSessaoEmAndamento)
        ));
        drop(escritor);

        let leitor = proteger_leitura_do_controle(url).unwrap().unwrap();
        let outro_leitor = proteger_leitura_do_controle(url).unwrap().unwrap();
        assert!(matches!(
            travar_o_login(url, Duration::ZERO),
            Err(ErroLogin::LoginEmAndamentoEmOutroProcesso)
        ));
        drop(leitor);
        drop(outro_leitor);
        assert!(travar_o_login(url, Duration::ZERO).is_ok());
    }
}
