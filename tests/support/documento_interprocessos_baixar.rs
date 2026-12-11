use super::*;

pub(super) fn executar_com_falha_de_releitura(
    com_segundo: bool,
    modo: EstadoExtra,
    falhar_destino: bool,
    com_indice: bool,
    args: &[&str],
) -> (Output, Vec<String>) {
    let (saida, trilha, _) = super::mover_baixar::executar_com_falha_de_releitura_com_aquecimento(
        com_segundo,
        modo,
        falhar_destino,
        com_indice,
        args,
    );
    (saida, trilha)
}

pub(crate) fn executar_incluir_multiplo_com_falha_na_releitura(
    args: &[&str],
) -> (Output, Vec<String>) {
    let (saida, trilha, _) = super::mover_baixar::executar_com_falha_de_releitura_com_aquecimento(
        false,
        EstadoExtra::InclusaoMultipla(true),
        true,
        false,
        args,
    );
    (saida, trilha)
}

pub fn executar_email_indice_frio(confirmar: bool, args: &[&str]) -> (Output, Vec<String>) {
    let args = [args, &["__indice_frio"]].concat();
    executar_com_falha_de_releitura(false, EstadoExtra::Email(confirmar), false, false, &args)
}

pub fn executar_email_indice_quente(confirmar: bool, args: &[&str]) -> (Output, Vec<String>) {
    executar_com_falha_de_releitura(false, EstadoExtra::Email(confirmar), false, true, args)
}

pub fn executar_baixar_indice_frio(args: &[&str]) -> (Output, Vec<String>, Vec<String>) {
    let args = [args, &["__indice_desligado"]].concat();
    super::mover_baixar::executar_com_falha_de_releitura_com_aquecimento(
        false,
        EstadoExtra::BaixarPdf,
        false,
        false,
        &args,
    )
}

pub fn executar_baixar_indice_quente(args: &[&str]) -> (Output, Vec<String>, Vec<String>) {
    super::mover_baixar::executar_com_falha_de_releitura_com_aquecimento(
        false,
        EstadoExtra::BaixarPdf,
        false,
        true,
        args,
    )
}
