use super::*;

const NOME: &str = "Triagem & balcão";
const POST: &str = "POST grupo_acompanhamento_cadastrar";

#[test]
fn cli_cria_grupo_de_acompanhamento_com_um_post_e_releitura() {
    for (args, confirmado) in [
        (
            &["grupo-acompanhamento", "criar", "--nome", NOME][..],
            false,
        ),
        (
            &[
                "grupo-acompanhamento",
                "criar",
                "--nome",
                NOME,
                "--confirmar",
            ][..],
            true,
        ),
    ] {
        let (saida, eventos, estado_processo, _) = executar_comando(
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
        assert_eq!(lido["confirmado"], confirmado);
        let mut esperados = vec![
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            "GET grupo_acompanhamento_listar",
            "GET grupo_acompanhamento_cadastrar",
        ];
        if confirmado {
            esperados.extend([
                POST,
                "GET acompanhamento_listar",
                "GET grupo_acompanhamento_listar",
            ]);
            assert_eq!(lido["id"], "21");
        } else {
            assert!(lido.get("id").is_none());
        }
        assert_eq!(eventos, esperados);
        assert_eq!(estado_processo.unwrap().itens.len(), 2);
    }
}

#[test]
fn cli_recusa_grupo_de_acompanhamento_duplicado_antes_do_post() {
    for args in [
        &[
            "grupo-acompanhamento",
            "criar",
            "--nome",
            "G",
            "--confirmar",
        ][..],
        &[
            "grupo-acompanhamento",
            "criar",
            "--nome",
            " g ",
            "--confirmar",
        ][..],
    ] {
        let (saida, eventos, estado_processo, _) = executar_comando(
            Comando { args, post: POST },
            EstadoInicial::GrupoG,
            false,
            RespostaDeReleitura::Normal,
            false,
        );
        assert!(!saida.status.success(), "{eventos:?}");
        assert!(saida.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&saida.stderr).contains("já tem um grupo com esse nome"),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(
            eventos,
            [
                "GET procedimento_controlar",
                "GET acompanhamento_listar",
                "GET grupo_acompanhamento_listar",
            ]
        );
        assert_eq!(
            estado_processo.unwrap().itens,
            vec![
                Acompanhamento {
                    id: "831".into(),
                    grupo: "G".into(),
                    observacao: "Alvo".into(),
                },
                Acompanhamento {
                    id: "832".into(),
                    grupo: "H".into(),
                    observacao: "Preservar".into(),
                },
            ]
        );
    }
}
