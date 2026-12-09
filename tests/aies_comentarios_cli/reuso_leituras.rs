use super::{Modo, NUP, com_bancada, estado};
use std::process::Output;

#[test]
fn trabalho_guardado_reduz_a_segunda_leitura_de_comentarios_com_unidade_conferida() {
    let (primeiras, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            let comando = [
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "comentarios",
                NUP,
            ];
            let sem_indice = [&comando[..], &["__sem_indice"][..]].concat();
            (chamar(&comando), chamar(&comando), chamar(&sem_indice))
        },
    );
    let json = |saida: &Output| -> serde_json::Value {
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stdout={} stderr={}",
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        );
        serde_json::from_slice(&saida.stdout).unwrap()
    };
    let primeira = json(&primeiras.0);
    let segunda = json(&primeiras.1);
    let sem_indice = json(&primeiras.2);
    assert_eq!(primeira["comentarios"], segunda["comentarios"]);
    assert_eq!(primeira["total"], segunda["total"]);
    assert_eq!(primeira["id_procedimento"], segunda["id_procedimento"]);
    assert_eq!(primeira["comentarios"], sem_indice["comentarios"]);
    assert_eq!(primeira["total"], sem_indice["total"]);
    assert_eq!(primeira["id_procedimento"], sem_indice["id_procedimento"]);
    assert_eq!(primeira["requisicoes"], 4);
    assert_eq!(segunda["requisicoes"], 3);
    assert_eq!(sem_indice["requisicoes"], 4);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ]
    );
}
