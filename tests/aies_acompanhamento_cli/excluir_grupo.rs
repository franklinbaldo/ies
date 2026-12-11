use super::*;

const POST: &str = "POST grupo_acompanhamento_excluir";
const PREVIA: Comando = Comando {
    args: &["grupo-acompanhamento", "excluir", "20"],
    post: POST,
};
const EXCLUIR: Comando = Comando {
    args: &["grupo-acompanhamento", "excluir", " h ", "--confirmar"],
    post: POST,
};
const GETS: [&str; 3] = [
    "GET procedimento_controlar",
    "GET acompanhamento_listar",
    "GET grupo_acompanhamento_listar",
];

#[test]
fn cli_exclui_grupo_sem_vinculo_e_preserva_outro_grupo() {
    for (comando, confirmado) in [(PREVIA, false), (EXCLUIR, true)] {
        let (saida, eventos, estado, _) = executar_comando(
            comando,
            EstadoInicial::SomenteG,
            false,
            RespostaDeReleitura::Normal,
            false,
        );
        assert!(
            saida.status.success(),
            "{}; {eventos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let lido: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(
            lido,
            serde_json::json!({"unidade": "TESTE", "id": "20", "nome": "H", "excluido": confirmado})
        );
        let mut esperados = GETS.to_vec();
        if confirmado {
            esperados.extend([POST, "GET grupo_acompanhamento_listar"]);
        }
        assert_eq!(eventos, esperados);
        assert_eq!(
            estado.unwrap().itens,
            vec![Acompanhamento {
                id: "831".into(),
                grupo: "G".into(),
                observacao: "Alvo único".into()
            },]
        );
    }
}

#[test]
fn bancada_recusa_exclusao_de_grupo_vinculado_sem_remover_clientes() {
    let (saida, eventos, estado, previa) = executar_comando(
        PREVIA,
        EstadoInicial::GrupoG,
        true,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    assert_eq!(
        eventos,
        [
            GETS[0], GETS[1], GETS[2], POST, GETS[2], GETS[0], GETS[1], GETS[2]
        ]
    );
    let previa = previa.unwrap();
    assert!(
        previa.status.success(),
        "{}",
        String::from_utf8_lossy(&previa.stderr)
    );
    let lido: serde_json::Value = serde_json::from_slice(&previa.stdout).unwrap();
    assert_eq!(
        lido,
        serde_json::json!({"unidade": "TESTE", "id": "20", "nome": "H", "excluido": false})
    );
    assert_eq!(
        estado.unwrap().itens,
        vec![
            Acompanhamento {
                id: "831".into(),
                grupo: "G".into(),
                observacao: "Alvo".into()
            },
            Acompanhamento {
                id: "832".into(),
                grupo: "H".into(),
                observacao: "Preservar".into()
            },
        ]
    );
}

#[test]
fn cli_exclui_ultimo_grupo_e_rele_catalogo_vazio_explicito() {
    let (saida, eventos, estado, _) = executar_comando(
        EXCLUIR,
        EstadoInicial::GrupoUnicoSemVinculo,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let lido: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(
        lido,
        serde_json::json!({"unidade": "TESTE", "id": "20", "nome": "H", "excluido": true})
    );
    assert_eq!(eventos, [GETS[0], GETS[1], GETS[2], POST, GETS[2]]);
    assert!(estado.unwrap().itens.is_empty());
}

#[test]
fn cli_exclusao_com_post_incerto_preserva_a_releitura_do_catalogo() {
    let (saida, eventos, estado, _) = executar_comando(
        EXCLUIR,
        EstadoInicial::SomenteG,
        false,
        RespostaDeReleitura::Post503DepoisDoEfeito,
        false,
    );
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(stderr.contains("503"), "{stderr}");
    assert!(
        stderr.contains("Releitura: estado solicitado observado"),
        "{stderr}"
    );
    assert_eq!(eventos, [GETS[0], GETS[1], GETS[2], POST, GETS[2]]);
    assert_eq!(estado.unwrap().itens[0].grupo, "G");
}
