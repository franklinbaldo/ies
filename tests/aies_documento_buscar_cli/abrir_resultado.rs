use super::*;

#[test]
fn abre_documento_da_segunda_pagina_com_a_oferta_da_busca() {
    for (indice, requisicoes) in [(false, 5), (true, 3)] {
        conferir_abertura(indice, requisicoes);
    }
}

fn conferir_abertura(indice: bool, requisicoes: u64) {
    let pasta = Pasta::nova_com_indice();
    let modo = Abertura::OfertaDocumental { indice };
    let busca = executar_requisicoes(
        &pasta,
        &[
            "--json",
            "documento",
            "buscar",
            TERMO_PAGINADO,
            "--pagina",
            "2",
        ],
        EstadoDeBusca::Paginas,
        4,
        modo,
    );
    assert!(
        busca.status.success(),
        "{}",
        String::from_utf8_lossy(&busca.stderr)
    );
    let pagina: Value = serde_json::from_slice(&busca.stdout).unwrap();
    let numero = pagina["documentos"][0]["numero_sei"].as_str().unwrap();
    assert_eq!(numero, "0005011");
    assert_eq!(pagina["requisicoes"], 4);
    assert!(!String::from_utf8_lossy(&busca.stdout).contains("infra_hash"));

    let abertura = executar_requisicoes(
        &pasta,
        &["--json", "documento", numero, "--sem-cache"],
        EstadoDeBusca::Paginas,
        requisicoes.try_into().unwrap(),
        modo,
    );
    assert!(
        abertura.status.success(),
        "{}",
        String::from_utf8_lossy(&abertura.stderr)
    );
    let lido: Value = serde_json::from_slice(&abertura.stdout).unwrap();
    assert_eq!(lido["requisicoes"], requisicoes);
    assert_eq!(lido["documentos"][0]["numero"], numero);
    assert_eq!(lido["documentos"][0]["id_documento"], "3011");
    assert_eq!(
        lido["documentos"][0]["processo"]["nup"],
        "00002.000011/2026-00"
    );
    assert!(
        lido["documentos"][0]["texto"]
            .as_str()
            .unwrap()
            .contains("Registro sintético")
    );
}
