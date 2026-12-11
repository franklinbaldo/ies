use super::*;

const NOME: &str = "Triagem & balcão";
const POST: &str = "POST grupo_acompanhamento_alterar";

#[test]
fn cli_renomeia_grupo_por_nome_e_preserva_id_e_referencias() {
    for (args, confirmado) in [
        (
            &["grupo-acompanhamento", "alterar", "19", "--nome", NOME][..],
            false,
        ),
        (
            &[
                "grupo-acompanhamento",
                "alterar",
                " g ",
                "--nome",
                NOME,
                "--confirmar",
            ][..],
            true,
        ),
    ] {
        let (saida, eventos, estado, _) = executar_comando(
            Comando { args, post: POST },
            EstadoInicial::GrupoG,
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
        assert_eq!(lido["unidade"], "TESTE");
        assert_eq!(lido["nome"], NOME);
        assert_eq!(lido["nome_anterior"], "G");
        assert_eq!(lido["confirmado"], confirmado);
        let mut esperados = vec![
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar",
            "GET grupo_acompanhamento_alterar",
        ];
        if confirmado {
            esperados.extend([POST, "GET grupo_acompanhamento_listar"]);
            assert_eq!(lido["id"], "19");
        } else {
            assert!(lido.get("id").is_none());
        }
        assert_eq!(eventos, esperados);
        let itens = estado.unwrap().itens;
        assert_eq!(
            itens,
            vec![
                Acompanhamento {
                    id: "831".into(),
                    grupo: if confirmado { NOME } else { "G" }.into(),
                    observacao: "Alvo".into(),
                },
                Acompanhamento {
                    id: "832".into(),
                    grupo: "H".into(),
                    observacao: "Preservar".into()
                },
            ]
        );
    }
}

#[test]
fn cli_recusa_nome_de_outro_grupo_antes_do_post() {
    let (saida, eventos, _, _) = executar_comando(
        Comando {
            args: &[
                "grupo-acompanhamento",
                "alterar",
                "19",
                "--nome",
                " H ",
                "--confirmar",
            ],
            post: POST,
        },
        EstadoInicial::GrupoG,
        false,
        RespostaDeReleitura::Normal,
        false,
    );
    assert!(!saida.status.success());
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("já tem um grupo com esse nome"));
    assert_eq!(
        eventos,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar"
        ]
    );
}

#[test]
fn falha_do_post_rele_grupo_por_id_sem_anunciar_sucesso_ou_repetir() {
    let (saida, eventos, estado, _) = executar_comando(
        Comando {
            args: &[
                "grupo-acompanhamento",
                "alterar",
                "19",
                "--nome",
                NOME,
                "--confirmar",
            ],
            post: POST,
        },
        EstadoInicial::GrupoG,
        false,
        RespostaDeReleitura::Post503DepoisDoEfeito,
        false,
    );
    let stderr = String::from_utf8_lossy(&saida.stderr);
    assert!(!saida.status.success(), "stderr={stderr}");
    assert!(saida.stdout.is_empty());
    assert!(stderr.contains("503"), "causa original ausente: {stderr}");
    assert!(
        stderr.contains("Releitura: estado solicitado observado"),
        "{stderr}"
    );
    assert!(!stderr.contains(NOME), "não expor o nome enviado: {stderr}");
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == POST)
            .count(),
        1,
        "a tentativa não pode ser repetida: {eventos:?}"
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "GET grupo_acompanhamento_listar")
            .count(),
        2,
        "reler o catálogo uma vez após o POST: {eventos:?}"
    );
    let itens = estado.unwrap().itens;
    assert_eq!(itens[0].id, "831");
    assert_eq!(itens[0].grupo, NOME);
    assert_eq!(itens[1].grupo, "H");
}
