use super::*;

pub(super) fn executar(
    indice_vazio: bool,
    args_mover: &[&str],
    args_baixar: &[&str],
) -> (Output, Output, Vec<String>, Vec<String>) {
    let marcador = if indice_vazio {
        "__indice_frio"
    } else {
        "__indice_desligado"
    };
    let args_mover = [args_mover, &[marcador]].concat();
    let (mover, baixar, trilha_mover, trilha_baixar, _) = super::executar_com_etapa_seguinte(
        true,
        EstadoExtra::Movimento(true),
        false,
        false,
        &args_mover,
        Some(args_baixar),
    );
    (
        mover,
        baixar.expect("segunda etapa executada"),
        trilha_mover,
        trilha_baixar,
    )
}
