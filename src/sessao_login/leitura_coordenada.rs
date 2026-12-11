//! Coordena as jornadas do Controle na mesma sessão local.
use super::gravacao::caminho_ao_lado;
use crate::arquivo_privado::ErroArquivoPrivado;
use crate::transporte::FalhaTransporte;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AcessoAoControle {
    Compartilhado,
    Exclusivo,
}

/// Mantém o GET e a colheita protegidos quando a sessão tem arquivo de trava.
pub(crate) fn proteger_leitura_do_controle(
    url_controle: &Path,
) -> Result<Option<File>, FalhaTransporte> {
    travar_controle(url_controle, AcessoAoControle::Compartilhado)
}

/// Preserva a visão, a página ou o filtro entre as etapas da operação.
pub(crate) fn proteger_mudanca_do_controle(
    url_controle: &Path,
) -> Result<Option<File>, FalhaTransporte> {
    travar_controle(url_controle, AcessoAoControle::Exclusivo)
}

/// Sessões sem arquivo de trava continuam utilizáveis sem criar um arquivo.
fn travar_controle(
    url_controle: &Path,
    acesso: AcessoAoControle,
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
    opcoes
        .read(true)
        .write(acesso == AcessoAoControle::Exclusivo);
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
    let obtida = match acesso {
        AcessoAoControle::Compartilhado => arquivo.try_lock_shared(),
        AcessoAoControle::Exclusivo => arquivo.try_lock(),
    };
    match obtida {
        Ok(()) => Ok(Some(arquivo)),
        Err(TryLockError::WouldBlock) => Err(match acesso {
            AcessoAoControle::Compartilhado => FalhaTransporte::AtualizacaoDaSessaoEmAndamento,
            AcessoAoControle::Exclusivo => FalhaTransporte::ControleEmUsoPorOutroComando,
        }),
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

    #[test]
    fn mudanca_do_controle_exclui_outra_mudanca_e_a_leitura_direta() {
        let ambiente = super::super::tests_apoio::Ambiente::novo();
        let url = &ambiente.arquivos.url_controle;
        assert!(proteger_mudanca_do_controle(url).unwrap().is_none());
        assert!(!caminho_ao_lado(url, ".lock").exists());

        drop(travar_o_login(url, Duration::ZERO).unwrap());
        let leitor = proteger_leitura_do_controle(url).unwrap().unwrap();
        assert!(matches!(
            proteger_mudanca_do_controle(url),
            Err(FalhaTransporte::ControleEmUsoPorOutroComando)
        ));
        drop(leitor);
        let em_mudanca = proteger_mudanca_do_controle(url).unwrap().unwrap();
        assert!(matches!(
            proteger_mudanca_do_controle(url),
            Err(FalhaTransporte::ControleEmUsoPorOutroComando)
        ));
        assert!(matches!(
            proteger_leitura_do_controle(url),
            Err(FalhaTransporte::AtualizacaoDaSessaoEmAndamento)
        ));
        drop(em_mudanca);
        assert!(proteger_mudanca_do_controle(url).unwrap().is_some());
    }
}
