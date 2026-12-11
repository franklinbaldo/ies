//! Prova da sessão observada por uma tentativa de leitura com relogin.
use super::{FalhaTransporte, ReferenciasDaSessao};
use crate::configuracao::ArquivosDeAcesso;
use std::cell::RefCell;
use std::path::Path;

pub(crate) struct ProvaDaSessao {
    pub(crate) geracao: String,
    origem: String,
    continuidade: Option<String>,
}

impl ProvaDaSessao {
    pub(crate) fn conferir(&self, outra: Option<&Self>) -> Result<(), FalhaTransporte> {
        match outra {
            Some(outra) => {
                if self.origem != outra.origem {
                    return Err(FalhaTransporte::ContinuidadeDaContaNaoConfirmada);
                }
                if self.continuidade.is_some() && self.continuidade != outra.continuidade {
                    return Err(FalhaTransporte::ContinuidadeDaContaNaoConfirmada);
                }
            }
            None => {
                if self.continuidade.is_some() {
                    return Err(FalhaTransporte::ContinuidadeDaContaNaoConfirmada);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conferir_exige_mesma_origem_mesmo_sem_continuidade_da_conta() {
        let a = ProvaDaSessao {
            geracao: "1".into(),
            origem: "https://sei-a.example/sei".into(),
            continuidade: None,
        };
        let b = ProvaDaSessao {
            geracao: "1".into(),
            origem: "https://sei-b.example/sei".into(),
            continuidade: None,
        };
        let mesmo = ProvaDaSessao {
            geracao: "2".into(),
            origem: "https://sei-a.example/sei".into(),
            continuidade: None,
        };
        assert_eq!(a.conferir(Some(&mesmo)), Ok(()));
        assert_eq!(
            a.conferir(Some(&b)),
            Err(FalhaTransporte::ContinuidadeDaContaNaoConfirmada)
        );
    }
}

enum Regra {
    Registrar(Option<ProvaDaSessao>),
    Conferir(ProvaDaSessao),
}

struct Escopo {
    arquivos: ArquivosDeAcesso,
    regra: Regra,
}

thread_local! {
    static ESCOPO: RefCell<Option<Escopo>> = const { RefCell::new(None) };
}

struct Restaurar(Option<Escopo>);

impl Drop for Restaurar {
    fn drop(&mut self) {
        ESCOPO.with(|escopo| *escopo.borrow_mut() = self.0.take());
    }
}

fn em_escopo<T>(
    arquivos: &ArquivosDeAcesso,
    regra: Regra,
    ler: impl FnOnce() -> T,
) -> (T, Option<ProvaDaSessao>) {
    let anterior = ESCOPO.with(|escopo| {
        escopo.replace(Some(Escopo {
            arquivos: arquivos.clone(),
            regra,
        }))
    });
    let _restaurar = Restaurar(anterior);
    let resultado = ler();
    let prova = ESCOPO.with(|escopo| match escopo.take().map(|escopo| escopo.regra) {
        Some(Regra::Registrar(prova)) => prova,
        _ => None,
    });
    (resultado, prova)
}

pub(crate) fn observar<T>(
    arquivos: &ArquivosDeAcesso,
    ler: impl FnOnce() -> T,
) -> (T, Option<ProvaDaSessao>) {
    em_escopo(arquivos, Regra::Registrar(None), ler)
}

pub(crate) fn ler_prova(
    arquivos: &ArquivosDeAcesso,
) -> Result<Option<ProvaDaSessao>, FalhaTransporte> {
    let (lidas, prova) = observar(arquivos, || {
        ReferenciasDaSessao::ler(&arquivos.url_controle, &arquivos.origem, &arquivos.cookie)
    });
    lidas?;
    Ok(prova)
}

pub(crate) fn com_continuidade<T>(
    arquivos: &ArquivosDeAcesso,
    prova: ProvaDaSessao,
    ler: impl FnOnce() -> T,
) -> T {
    em_escopo(arquivos, Regra::Conferir(prova), ler).0
}

/// O chamador já conferiu que marcador, URL e cookie pertencem ao mesmo retrato.
pub(super) fn registrar(
    caminhos: (&Path, &Path, &Path),
    sessao: &ReferenciasDaSessao,
    marcador: Option<&str>,
) -> Result<(), FalhaTransporte> {
    ESCOPO.with(|escopo| {
        let mut escopo = escopo.borrow_mut();
        let Some(escopo) = escopo.as_mut() else {
            return Ok(());
        };
        let arquivos = &escopo.arquivos;
        if caminhos
            != (
                arquivos.url_controle.as_path(),
                arquivos.origem.as_path(),
                arquivos.cookie.as_path(),
            )
        {
            return Ok(());
        }
        let Ok(cookie) = sessao.cookie().valor() else {
            return Ok(());
        };
        let prova = ProvaDaSessao {
            geracao: crate::sessao_login::geracao_do_par(cookie, sessao.url_do_controle()),
            origem: sessao.origem().to_owned(),
            continuidade: marcador.and_then(crate::sessao_login::continuidade_do_marcador),
        };
        match &mut escopo.regra {
            Regra::Registrar(vazia @ None) => {
                *vazia = Some(prova);
                Ok(())
            }
            Regra::Registrar(Some(primeira)) | Regra::Conferir(primeira) => {
                primeira.conferir(Some(&prova))
            }
        }
    })
}
