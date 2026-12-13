//! E2E CLI <-> anti-IES <-> SQLite para `cadastro listar-tipos-documento`.
use super::*;

#[test]
fn cli_lista_tipos_de_documento_expandindo_filtro_todos_e_reusa_indice() {
    let pasta = Pasta::nova();
    let args = [
        "--json",
        "cadastro",
        "listar-tipos-documento",
        "--processo",
        NUP,
    ];
    let (saidas, trilha, _) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::Nenhuma,
        false,
        true,
        |banco, origem| {
            documentos::registrar_tipo(
                banco,
                origem,
                CENARIO,
                "10",
                &Tipo {
                    id: "295".into(),
                    nome: "Ofício".into(),
                },
            )
            .unwrap();
        },
        |comando, _| [comando(&args), comando(&args)],
    );
    assert!(
        saidas[0].status.success(),
        "frio: {}",
        String::from_utf8_lossy(&saidas[0].stderr)
    );
    assert!(
        saidas[1].status.success(),
        "quente: {}",
        String::from_utf8_lossy(&saidas[1].stderr)
    );
    let frio: Value = serde_json::from_slice(&saidas[0].stdout).unwrap();
    let quente: Value = serde_json::from_slice(&saidas[1].stdout).unwrap();
    let esperado = serde_json::json!([
        {"id": "291", "nome": "Despacho"},
        {"id": "295", "nome": "Ofício"},
    ]);
    assert_eq!(frio["processo"], NUP);
    assert_eq!(frio["unidade"], "TESTE");
    assert_eq!(frio["tipos"], esperado);
    assert_eq!(frio["total"], 2);
    assert_eq!(quente["tipos"], esperado);
    assert_eq!(quente["total"], 2);
    let req_frio = frio["requisicoes"].as_u64().unwrap();
    let req_quente = quente["requisicoes"].as_u64().unwrap();
    assert!(
        req_quente < req_frio,
        "índice deve economizar abertura: frio={req_frio} quente={req_quente} trilha={trilha:?}"
    );
    assert_eq!(
        trilha
            .iter()
            .filter(|passo| passo.starts_with("POST documento_escolher_tipo:"))
            .count(),
        2
    );
    assert!(
        !trilha
            .iter()
            .any(|passo| passo.starts_with("POST documento_gerar:")),
        "listagem não pode postar criação: {trilha:?}"
    );
}
