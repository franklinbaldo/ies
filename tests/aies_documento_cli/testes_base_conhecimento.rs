use super::{CENARIO, Pasta, estado, executar, json};
use iesei::base_conhecimento::{Artigo, BaseConhecimento, Consulta, guardar};
use serde_json::json;

#[test]
fn cli_pesquisa_artigo_abre_conteudo_e_distingue_busca_vazia() {
    let pasta = Pasta::nova();
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), false, 0, false);
    guardar(
        &banco,
        &instalacao,
        CENARIO,
        &BaseConhecimento {
            unidade: "TESTE".into(),
            consultas: vec![
                Consulta {
                    termo: "licitação".into(),
                    total: 1,
                    resultados: vec![Artigo {
                        id: 5,
                        titulo: "Licitação & compras".into(),
                        texto: Some("Confira a documentação da unidade.".into()),
                    }],
                },
                Consulta {
                    termo: "sem-artigo".into(),
                    total: 0,
                    resultados: vec![],
                },
            ],
        },
    )
    .unwrap();
    drop(banco);

    let aberta = executar(
        &pasta,
        &[
            "base-conhecimento",
            "buscar",
            "licitação",
            "--abrir",
            "5",
            "--json",
        ],
        4,
    );
    assert!(
        aberta.status.success(),
        "{}",
        String::from_utf8_lossy(&aberta.stderr)
    );
    let aberta = json(&aberta);
    assert_eq!(aberta["total"], 1);
    assert_eq!(
        aberta["resultados"],
        json!([{"id":5, "titulo":"Licitação & compras"}])
    );
    assert_eq!(
        aberta["artigo"]["texto"],
        "Confira a documentação da unidade."
    );

    let vazia = executar(
        &pasta,
        &["base-conhecimento", "buscar", "sem-artigo", "--json"],
        3,
    );
    assert!(
        vazia.status.success(),
        "{}",
        String::from_utf8_lossy(&vazia.stderr)
    );
    assert_eq!(json(&vazia)["resultados"], json!([]));
}
