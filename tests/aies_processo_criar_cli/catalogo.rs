use super::{TIPO, executar};

#[test]
fn cli_lista_tipos_de_processo_sem_abrir_cadastro() {
    let (saida, pedidos, contagens, tipos) =
        executar(&["--json", "cadastro", "listar-tipos-processo"]);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let resposta: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resposta["unidade"], "TESTE");
    assert_eq!(
        resposta["tipos"],
        serde_json::json!([{"id": "12", "nome": TIPO}])
    );
    assert_eq!(resposta["total"], 1);
    assert_eq!(resposta["requisicoes"], 2);
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar 200",
            "GET procedimento_escolher_tipo 200"
        ]
    );
    assert_eq!(contagens, (0, 0));
    assert_eq!(tipos, 1);
}
