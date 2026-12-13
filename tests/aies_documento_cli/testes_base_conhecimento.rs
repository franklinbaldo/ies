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
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(
        aberta.status.success(),
        "{}",
        String::from_utf8_lossy(&aberta.stderr)
    );
    let fria = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(fria.lines().count(), 4, "{fria}");
    assert_eq!(fria.lines().next(), Some("GET procedimento_controlar"));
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
        &[
            "base-conhecimento",
            "buscar",
            "sem-artigo",
            "--json",
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(
        vazia.status.success(),
        "{}",
        String::from_utf8_lossy(&vazia.stderr)
    );
    assert_eq!(json(&vazia)["resultados"], json!([]));
    let quente = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        quente.lines().collect::<Vec<_>>(),
        [
            "GET base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar"
        ]
    );
    let novamente = executar(
        &pasta,
        &[
            "base-conhecimento",
            "buscar",
            "licitação",
            "--abrir",
            "5",
            "--json",
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(
        novamente.status.success(),
        "{}",
        String::from_utf8_lossy(&novamente.stderr)
    );
    assert_eq!(json(&novamente), aberta);
    let quente = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        quente.lines().collect::<Vec<_>>(),
        [
            "GET base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
            "GET base_conhecimento_visualizar",
        ]
    );
}

#[test]
fn controle_anterior_a_busca_pesquisa_base_conhecimento() {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, false, 0, false);
    guardar(
        &banco,
        &instalacao,
        CENARIO,
        &BaseConhecimento {
            unidade: "TESTE".into(),
            consultas: vec![Consulta {
                termo: "licitação".into(),
                total: 1,
                resultados: vec![Artigo {
                    id: 5,
                    titulo: "Licitação & compras".into(),
                    texto: None,
                }],
            }],
        },
    )
    .unwrap();
    drop(banco);

    let controle = executar(
        &pasta,
        &[
            "--json",
            "status",
            "--verificar-controle-web",
            "__indice",
            "__eventos",
            "__medir",
        ],
        1,
    );
    assert!(
        controle.status.success(),
        "{}",
        String::from_utf8_lossy(&controle.stderr)
    );
    assert_eq!(json(&controle)["controle_web"], "observado");
    let eventos_controle = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(eventos_controle, "GET procedimento_controlar");

    let busca = executar(
        &pasta,
        &[
            "--json",
            "base-conhecimento",
            "buscar",
            "licitação",
            "__indice",
            "__eventos",
            "__medir",
        ],
        3,
    );
    assert!(
        busca.status.success(),
        "{}",
        String::from_utf8_lossy(&busca.stderr)
    );
    assert_eq!(json(&busca)["total"], 1);
    let eventos_busca = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        eventos_busca,
        [
            "GET base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
        ]
        .join("\n")
    );
    assert_eq!(
        eventos_controle.lines().count() + eventos_busca.lines().count(),
        3,
        "trilha com o link colhido na primeira leitura do Controle"
    );
}

#[test]
fn cli_pagina_e_percorre_todas_as_paginas_da_base_conhecimento() {
    let pasta = Pasta::nova();
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), false, 0, false);
    let artigos: Vec<_> = (1..=15)
        .map(|i| Artigo {
            id: 100 + i,
            titulo: format!("Artigo {i}"),
            texto: Some(format!("Conteúdo completo do artigo {i}.")),
        })
        .collect();
    guardar(
        &banco,
        &instalacao,
        CENARIO,
        &BaseConhecimento {
            unidade: "TESTE".into(),
            consultas: vec![Consulta {
                termo: "manual".into(),
                total: 15,
                resultados: artigos,
            }],
        },
    )
    .unwrap();
    drop(banco);

    let p2 = executar(
        &pasta,
        &[
            "--json",
            "base-conhecimento",
            "buscar",
            "manual",
            "--pagina",
            "2",
            "--abrir",
            "112",
            "__indice",
            "__eventos",
        ],
        5,
    );
    assert!(
        p2.status.success(),
        "{}",
        String::from_utf8_lossy(&p2.stderr)
    );
    let j2 = json(&p2);
    assert_eq!(j2["total"], 15);
    assert_eq!(j2["pagina"], 2);
    assert_eq!(j2["resultados"].as_array().unwrap().len(), 5);
    assert_eq!(j2["resultados"][0]["id"], 111);
    assert_eq!(j2["artigo"]["id"], 112);
    assert_eq!(j2["artigo"]["texto"], "Conteúdo completo do artigo 12.");
    let ev_p2 = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        ev_p2.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_controlar",
            "GET base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
            "GET base_conhecimento_visualizar",
        ]
    );

    let todas = executar(
        &pasta,
        &[
            "--json",
            "base-conhecimento",
            "buscar",
            "manual",
            "--todas",
            "__indice",
            "__eventos",
        ],
        3,
    );
    assert!(
        todas.status.success(),
        "{}",
        String::from_utf8_lossy(&todas.stderr)
    );
    let jtodas = json(&todas);
    assert_eq!(jtodas["total"], 15);
    assert_eq!(jtodas["paginas_lidas"], 2);
    assert_eq!(jtodas["resultados"].as_array().unwrap().len(), 15);
    let ev_todas = std::fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        ev_todas.lines().collect::<Vec<_>>(),
        [
            "GET base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
            "POST base_conhecimento_pesquisar",
        ]
    );

    let fora = executar(
        &pasta,
        &[
            "--json",
            "base-conhecimento",
            "buscar",
            "manual",
            "--pagina",
            "3",
            "__indice",
        ],
        2,
    );
    assert!(!fora.status.success());
    let err = String::from_utf8_lossy(&fora.stderr);
    assert!(err.contains("A página 3 está fora do intervalo"), "{err}");
}
