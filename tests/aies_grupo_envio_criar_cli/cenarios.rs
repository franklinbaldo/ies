use super::{BancadaCli, EstadoFinal, executar_com_semente};
use iesei::lupa_unidades::Forma;
use std::sync::Mutex;

pub(crate) fn executar_com<T>(
    falhar_releitura: Option<&str>,
    divergencia: Option<bool>,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_fase(falhar_releitura, divergencia, false, rodar)
}

pub(crate) fn executar_com_fase<T>(
    falhar_releitura: Option<&str>,
    divergencia: Option<bool>,
    confirmar_envio: bool,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(
        falhar_releitura,
        divergencia,
        confirmar_envio,
        None,
        None,
        Forma::UnB,
        rodar,
    )
}

pub(crate) fn executar_noop<T>(
    descricao_bruta: &'static str,
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(
        None,
        None,
        false,
        Some(descricao_bruta),
        None,
        Forma::UnB,
        rodar,
    )
}

pub(crate) fn executar_alteracao<T>(
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(
        None,
        None,
        false,
        Some("\nA  B\n"),
        Some(true),
        Forma::UnB,
        rodar,
    )
}

pub(crate) fn executar_substituicao_membros<T>(
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(
        None,
        None,
        false,
        Some("\nA  B\n"),
        Some(false),
        Forma::UnB,
        rodar,
    )
}

pub(crate) fn executar_lupa_go<T>(
    rodar: impl FnOnce(&BancadaCli<'_>, &Mutex<Vec<String>>) -> T,
) -> (T, Vec<String>, EstadoFinal) {
    executar_com_semente(None, None, false, None, None, Forma::Go, rodar)
}
