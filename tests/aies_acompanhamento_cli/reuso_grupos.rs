use super::*;

const LISTAR: &str = "GET grupo_acompanhamento_listar";
const DESCOBRIR: [&str; 3] = [
    "GET procedimento_controlar",
    "GET acompanhamento_listar",
    LISTAR,
];
const AQUECER: Comando = Comando {
    args: &["__indice_grupos", "unidade", "listar-grupos-acompanhamento"],
    post: "",
};

fn chamar(pasta: &Pasta, comando: Comando) -> (serde_json::Value, Vec<String>) {
    let (saida, eventos, processo, _) = executar_comando_na_pasta(
        pasta,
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
    assert_eq!(processo.unwrap().itens.len(), 1);
    (serde_json::from_slice(&saida.stdout).unwrap(), eventos)
}

#[test]
fn criar_alterar_e_excluir_grupos_reusam_catalogo_da_mesma_unidade() {
    for (args, formulario, post) in [
        (
            &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "criar",
                "--nome",
                "Triagem",
            ][..],
            Some("GET grupo_acompanhamento_cadastrar"),
            "POST grupo_acompanhamento_cadastrar",
        ),
        (
            &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "alterar",
                "20",
                "--nome",
                "Triagem",
            ][..],
            Some("GET grupo_acompanhamento_alterar"),
            "POST grupo_acompanhamento_alterar",
        ),
        (
            &["__indice_grupos", "grupo-acompanhamento", "excluir", "20"][..],
            None,
            "POST grupo_acompanhamento_excluir",
        ),
    ] {
        let pasta = Pasta::nova();
        let (grupos, eventos) = chamar(&pasta, AQUECER);
        assert_eq!(eventos, DESCOBRIR);
        assert_eq!(grupos["total_declarado"], 2);
        let (previa, eventos) = chamar(&pasta, Comando { args, post });
        assert_eq!(previa["unidade"], "TESTE");
        assert_eq!(
            eventos,
            std::iter::once(LISTAR)
                .chain(formulario)
                .collect::<Vec<_>>()
        );

        let confirmar: &'static [&'static str] = match formulario {
            Some("GET grupo_acompanhamento_cadastrar") => &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "criar",
                "--nome",
                "Triagem",
                "--confirmar",
            ],
            Some(_) => &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "alterar",
                "20",
                "--nome",
                "Triagem",
                "--confirmar",
            ],
            None => &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "excluir",
                "20",
                "--confirmar",
            ],
        };
        let (saida, eventos) = chamar(
            &pasta,
            Comando {
                args: confirmar,
                post,
            },
        );
        let esperado = std::iter::once(LISTAR)
            .chain(formulario)
            .chain([post, LISTAR])
            .collect::<Vec<_>>();
        assert_eq!(eventos, esperado);
        assert_eq!(saida["unidade"], "TESTE");
        if formulario.is_some() {
            assert_eq!(saida["nome"], "Triagem");
            assert_eq!(saida["confirmado"], true);
        } else {
            assert_eq!(saida["excluido"], true);
            assert_eq!(saida["id"], "20");
        }
    }
}

#[test]
fn releitura_indexada_recusada_reabre_catalogo_sem_repetir_cadastro() {
    let pasta = Pasta::nova();
    chamar(&pasta, AQUECER);
    const POST: &str = "POST grupo_acompanhamento_cadastrar";
    let (saida, eventos, _, _) = executar_comando_na_pasta(
        &pasta,
        Comando {
            args: &[
                "__indice_grupos",
                "grupo-acompanhamento",
                "criar",
                "--nome",
                "Triagem",
                "--confirmar",
            ],
            post: POST,
        },
        EstadoInicial::SomenteG,
        false,
        RespostaDeReleitura::SemTabela,
        false,
    );
    assert!(
        saida.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(
        eventos,
        [
            LISTAR,
            "GET grupo_acompanhamento_cadastrar",
            POST,
            LISTAR,
            DESCOBRIR[0],
            DESCOBRIR[1],
            DESCOBRIR[2],
        ]
    );
    let recibo: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(recibo["confirmado"], true);
    assert_eq!(recibo["unidade"], "TESTE");
}
