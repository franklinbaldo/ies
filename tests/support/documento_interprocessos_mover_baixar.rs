use super::*;

pub(super) fn executar_com_falha_de_releitura_com_aquecimento(
    com_segundo: bool,
    modo: EstadoExtra,
    falhar_destino: bool,
    com_indice: bool,
    args: &[&str],
) -> (Output, Vec<String>, Vec<String>) {
    let (saida, _, trilha, _, aquecimento) = super::executar_com_etapa_seguinte(
        com_segundo,
        modo,
        falhar_destino,
        com_indice,
        args,
        None,
    );
    (saida, trilha, aquecimento)
}

pub fn executar(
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

pub fn executar_com_destino_aquecido(
    args_mover: &[&str],
    args_baixar: &[&str],
) -> (Output, Output, Vec<String>, Vec<String>, Vec<String>) {
    let args_mover = [args_mover, &["__destino_aquecido"]].concat();
    let (mover, baixar, trilha_mover, trilha_baixar, aquecimento) =
        super::executar_com_etapa_seguinte(
            true,
            EstadoExtra::Movimento(true),
            false,
            true,
            &args_mover,
            Some(args_baixar),
        );
    (
        mover,
        baixar.expect("segunda etapa executada"),
        trilha_mover,
        trilha_baixar,
        aquecimento,
    )
}

pub fn previa_apos_abrir_processo(
    indice_vazio: bool,
    args_abertura: &[&str],
    args_previa: &[&str],
) -> (Output, Output, Vec<String>, Vec<String>) {
    let marcador = if indice_vazio {
        "__indice_frio"
    } else {
        "__indice_desligado"
    };
    let args_abertura = [args_abertura, &[marcador]].concat();
    let (abertura, previa, trilha_abertura, trilha_previa, _) = super::executar_com_etapa_seguinte(
        true,
        EstadoExtra::Movimento(false),
        false,
        false,
        &args_abertura,
        Some(args_previa),
    );
    (
        abertura,
        previa.expect("prévia executada após abertura"),
        trilha_abertura,
        trilha_previa,
    )
}
