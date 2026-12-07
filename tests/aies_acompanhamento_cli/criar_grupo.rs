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
