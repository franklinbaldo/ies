//! Montagem dos argumentos da CLI para os casos E2E, sem rede própria.
use super::*;

fn pedido(caso: Caso) -> (&'static str, &'static str) {
    match caso {
        Caso::AtribuirExistente
        | Caso::AtribuirAusente
        | Caso::AtribuirSemCatalogo
        | Caso::AtribuirConfirmado
        | Caso::AtribuirNaoConfirmado => ("--marcador", "501#Revisão"),
        Caso::RetirarAusente | Caso::RetirarSemMarcadores => ("--retirar", "502#Pendente"),
        Caso::RetirarPresente | Caso::RetirarConfirmado | Caso::RetirarNaoConfirmado => {
            ("--retirar", "501#Revisão")
        }
    }
}

pub(super) fn executar_caso_cli(
    pasta: &Pasta,
    arquivos: [&std::path::Path; 4],
    porta_proxy: u16,
    caso: Caso,
    sem_indice: bool,
    unidade: Option<&str>,
) -> Output {
    let (operacao, marcador) = pedido(caso);
    let mut argumentos = vec!["--json", "processo", "marcar", NUP, operacao, marcador];
    if matches!(
        caso,
        Caso::RetirarConfirmado
            | Caso::RetirarNaoConfirmado
            | Caso::AtribuirConfirmado
            | Caso::AtribuirNaoConfirmado
    ) {
        argumentos.push("--confirmar");
    }
    if matches!(
        caso,
        Caso::AtribuirAusente
            | Caso::AtribuirSemCatalogo
            | Caso::AtribuirConfirmado
            | Caso::AtribuirNaoConfirmado
    ) {
        argumentos.extend(["--texto", "Nova revisão"]);
    }
    if let Some(unidade) = unidade {
        argumentos.extend(["--unidade", unidade]);
    }
    if sem_indice {
        argumentos.push("__sem_indice");
    }
    executar_cli(pasta, arquivos, porta_proxy, &argumentos)
}
