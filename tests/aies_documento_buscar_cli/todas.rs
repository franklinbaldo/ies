//! E2E `--todas` em `processo buscar` e `documento buscar` contra anti-IES e SQLite.
use super::*;
use documental_paginada::InstalacaoGravada;
use documental_paginada::periodo_sintetico;

#[test]
fn processo_buscar_todas_percorre_todas_as_paginas_e_omite_continuacao() {
    let pasta = Pasta::nova();
    let saida = executar_com_requisicoes(
        &pasta,
        &[
            "--json",
            "processo",
            "buscar",
            "--tipo",
            "Administrativo",
            "--de",
            "01/01/2026",
            "--ate",
            "31/01/2026",
            "--descricao",
            "  Contrato & revisão  ",
            "--observacao",
            "Nota",
            "--todas",
        ],
        EstadoDeBusca::PaginasProcessuais,
        5,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "lista");
    assert_eq!(json["total_declarado"], 6);
    assert_eq!(
        json["faixa_observada"],
        serde_json::json!({"inicio": 1, "fim": 6})
    );
    assert_eq!(json["linhas_ausentes_da_faixa"], 1);
    assert_eq!(json["requisicoes"], 5);
    assert!(json.get("continuacao").is_none());
    assert!(json.get("proxima_pagina").is_none());
    let numeros: Vec<&str> = json["processos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["numero"].as_str().unwrap())
        .collect();
    assert_eq!(
        numeros,
        [
            "00002.000001/2026-00",
            "00002.000002/2026-00",
            "00002.000003/2026-00",
            "00002.000004/2026-00",
            "00002.000005/2026-00",
        ]
    );
}

#[test]
fn documento_buscar_todas_percorre_paginas_documentais_e_trata_zero() {
    let pasta = Pasta::nova();
    let saida = executar_com_requisicoes(
        &pasta,
        &[
            "--json",
            "documento",
            "buscar",
            "--tipo-documental",
            "gerados",
            "--tipo-data",
            "geracao",
            "--de",
            "01/01/2026",
            "--ate",
            "07/12/2026",
            "--todas",
        ],
        EstadoDeBusca::DocumentalGravada(InstalacaoGravada::PeriodoSintetico(
            periodo_sintetico::Caso::Paginado,
        )),
        4,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["resultado"], "lista");
    assert_eq!(json["total_declarado"], 11);
    assert_eq!(
        json["faixa_observada"],
        serde_json::json!({"inicio": 1, "fim": 11})
    );
    assert_eq!(json["documentos"].as_array().unwrap().len(), 11);
    assert_eq!(json["requisicoes"], 4);
    assert!(json.get("continuacao").is_none());
    assert!(json.get("proxima_pagina").is_none());

    let pasta_zero = Pasta::nova();
    let saida_zero = executar_com_requisicoes(
        &pasta_zero,
        &[
            "--json",
            "documento",
            "buscar",
            "--tipo-documental",
            "gerados",
            "--tipo-data",
            "geracao",
            "--de",
            "01/12/2026",
            "--ate",
            "07/12/2026",
            "--todas",
        ],
        EstadoDeBusca::DocumentalGravada(InstalacaoGravada::PeriodoSintetico(
            periodo_sintetico::Caso::Zero,
        )),
        3,
    );
    assert_eq!(saida_zero.status.code(), Some(0));
    let json_zero: Value = serde_json::from_slice(&saida_zero.stdout).unwrap();
    assert_eq!(json_zero["resultado"], "sem_resultado");
    assert_eq!(json_zero["total_declarado"], 0);
    assert_eq!(json_zero["requisicoes"], 3);
    assert!(json_zero.get("continuacao").is_none());
    assert!(json_zero.get("proxima_pagina").is_none());
}
