use super::{Modo, NUP, com_bancada, estado};
#[test]
fn reloga_e_refaz_a_leitura_com_comentarios_na_sessao_nova() {
    let (saida, eventos) = com_bancada(
        Modo::Completa,
        || estado(Modo::Completa),
        |chamar| {
            chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "comentarios",
                NUP,
                "__sem_indice",
                "__expirar",
            ])
        },
    );
    let saida = saida;
    assert_eq!(
        saida.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["nup"], NUP);
    assert_eq!(json["id_procedimento"], "10");
    assert_eq!(json["total"], 1);
    assert_eq!(json["comentarios"][0]["id"], "42");
    assert_eq!(json["relogin"], true);
    assert_eq!(json["requisicoes"], 9);
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET sem_acao",
            "POST sem_acao",
            "GET sem_acao",
            "GET procedimento_controlar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ],
        "a leitura deve recomeçar no Controle com a sessão B, sem reutilizar URL/cookie A"
    );
}
