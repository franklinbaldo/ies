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
const STATUS: Comando = Comando {
    args: &["__indice_grupos", "status", "--verificar-controle-web"],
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
fn controle_publica_lista_intermediaria_para_descobrir_grupos() {
    let pasta = Pasta::nova();
    let (status, controle) = chamar(&pasta, STATUS);
    let (grupos, catalogo) = chamar(&pasta, AQUECER);

    assert_eq!(status["unidade_exibida"], "TESTE");
    assert_eq!(grupos["unidade"], "TESTE");
    assert_eq!(grupos["total_declarado"], 2);
    let ids: Vec<_> = grupos["itens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|grupo| grupo["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["19", "20"]);
    assert_eq!(controle, ["GET procedimento_controlar"]);
    assert_eq!(catalogo, ["GET acompanhamento_listar", LISTAR]);
}

#[test]
fn controle_aquece_previa_e_confirmacao_do_cadastro_de_grupo() {
    const POST: &str = "POST grupo_acompanhamento_cadastrar";
    const FORMULARIO: &str = "GET grupo_acompanhamento_cadastrar";
    const CADASTRO: Comando = Comando {
        args: &[
            "__indice_grupos",
            "grupo-acompanhamento",
            "criar",
            "--nome",
            "Triagem",
        ],
        post: POST,
    };
    let pasta = Pasta::nova();
    let (status, trilha_controle) = chamar(&pasta, STATUS);
    let (previa, trilha_previa) = chamar(&pasta, CADASTRO);
    let (saida, eventos, _, verificacao) = executar_comando_na_pasta_com_indice(
        &pasta,
        CADASTRO,
        EstadoInicial::SomenteG,
        true,
        RespostaDeReleitura::Normal,
        false,
        true,
    );
    assert!(saida.status.success(), "{saida:?}; {eventos:?}");
    let verificacao = verificacao.unwrap();
    assert!(!verificacao.status.success(), "{verificacao:?}");
    assert!(
        String::from_utf8_lossy(&verificacao.stderr)
            .contains("A unidade já tem um grupo com esse nome"),
        "{verificacao:?}"
    );
    let recibo: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(status["unidade_exibida"], "TESTE");
    assert_eq!(previa["confirmado"], false);
    assert_eq!(previa["nome"], "Triagem");
    assert_eq!(recibo["confirmado"], true);
    assert_eq!(recibo["id"], "21");
    assert_eq!(recibo["unidade"], "TESTE");
    assert_eq!(recibo["nome"], "Triagem");
    assert_eq!(trilha_controle, ["GET procedimento_controlar"]);
    assert_eq!(
        trilha_previa,
        ["GET acompanhamento_listar", LISTAR, FORMULARIO]
    );
    let confirmacao = [LISTAR, FORMULARIO, POST, LISTAR];
    assert_eq!(&eventos[..confirmacao.len()], confirmacao, "{eventos:?}");
    assert_eq!(
        eventos.iter().filter(|item| item.as_str() == POST).count(),
        1
    );
    eprintln!(
        "Controle + prévia + confirmação: {} requisições ({:?}, {:?}, {:?})",
        trilha_controle.len() + trilha_previa.len() + confirmacao.len(),
        trilha_controle,
        trilha_previa,
        confirmacao
    );
}

#[test]
fn listar_acompanhamentos_publica_grupos_para_o_comando_seguinte() {
    const LISTA: &[&str] = &["unidade", "listar-acompanhamentos"];
    const GRUPOS: &[&str] = &["__indice_grupos", "unidade", "listar-grupos-acompanhamento"];
    let mut medidas = Vec::new();
    for indice_ligado in [false, true] {
        let pasta = Pasta::nova();
        let db = pasta.0.join("perfil-indice").join("ies.sqlite3");
        assert!(!db.exists(), "a comparação começa sem banco de índice");
        let (lista, eventos_lista, _, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            Comando {
                args: LISTA,
                post: "",
            },
            EstadoInicial::SomenteG,
            false,
            RespostaDeReleitura::Normal,
            false,
            indice_ligado,
        );
        assert!(
            lista.status.success(),
            "{}; {eventos_lista:?}",
            String::from_utf8_lossy(&lista.stderr)
        );
        assert_eq!(
            eventos_lista,
            ["GET procedimento_controlar", "GET acompanhamento_listar"]
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&lista.stdout).unwrap()["unidade"],
            "TESTE"
        );
        let (grupos, eventos_grupos, _, _) = executar_comando_na_pasta_com_indice(
            &pasta,
            Comando {
                args: GRUPOS,
                post: "",
            },
            EstadoInicial::SomenteG,
            false,
            RespostaDeReleitura::Normal,
            false,
            indice_ligado,
        );
        assert!(
            grupos.status.success(),
            "{}; {eventos_grupos:?}",
            String::from_utf8_lossy(&grupos.stderr)
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&grupos.stdout).unwrap()["unidade"],
            "TESTE"
        );
        medidas.push((eventos_lista, eventos_grupos));
    }
    assert_eq!(medidas[0].0.len(), 2);
    assert_eq!(medidas[0].1, DESCOBRIR);
    assert_eq!(medidas[1].0.len(), 2);
    assert_eq!(medidas[1].1, [LISTAR]);
    eprintln!(
        "Jornada listar-acompanhamentos → listar-grupos: sem índice 2+3 GETs={:?}; índice inicialmente vazio 2+1 GETs={:?}",
        medidas[0], medidas[1]
    );
}

fn jornada_criar_com_indice(indice_ligado: bool) -> (serde_json::Value, Vec<String>, Vec<String>) {
    let pasta = Pasta::nova();
    let previa = Comando {
        args: &[
            "__indice_grupos",
            "grupo-acompanhamento",
            "criar",
            "--nome",
            "Triagem",
        ],
        post: "POST grupo_acompanhamento_cadastrar",
    };
    let (saida_previa, trilha_previa, _, _) = executar_comando_na_pasta_com_indice(
        &pasta,
        previa,
        EstadoInicial::SomenteG,
        false,
        RespostaDeReleitura::Normal,
        false,
        indice_ligado,
    );
    assert!(
        saida_previa.status.success(),
        "{}; {trilha_previa:?}",
        String::from_utf8_lossy(&saida_previa.stderr)
    );
    let previa_json: serde_json::Value = serde_json::from_slice(&saida_previa.stdout).unwrap();
    assert_eq!(previa_json["unidade"], "TESTE");
    assert_eq!(
        trilha_previa,
        [
            "GET procedimento_controlar",
            "GET acompanhamento_listar",
            LISTAR,
            "GET grupo_acompanhamento_cadastrar",
        ]
    );

    let (saida, eventos, _, _) = executar_comando_na_pasta_com_indice(
        &pasta,
        previa,
        EstadoInicial::SomenteG,
        true,
        RespostaDeReleitura::Normal,
        false,
        indice_ligado,
    );
    assert!(
        saida.status.success(),
        "{}; {eventos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let recibo = serde_json::from_slice(&saida.stdout).unwrap();
    (recibo, trilha_previa, eventos)
}

#[test]
fn jornada_criar_grupo_conta_previa_com_indice_frio_e_desligado() {
    const CONFIRMACAO_FRIA: [&str; 6] = [
        "GET procedimento_controlar",
        "GET acompanhamento_listar",
        LISTAR,
        "GET grupo_acompanhamento_cadastrar",
        "POST grupo_acompanhamento_cadastrar",
        LISTAR,
    ];
    const CONFIRMACAO_AQUECIDA: [&str; 4] = [
        LISTAR,
        "GET grupo_acompanhamento_cadastrar",
        "POST grupo_acompanhamento_cadastrar",
        LISTAR,
    ];
    let (frio, previa_fria, eventos_frios) = jornada_criar_com_indice(false);
    let (indexado, previa_indexada, eventos_indexados) = jornada_criar_com_indice(true);
    assert_eq!(frio["confirmado"], true);
    assert_eq!(indexado["confirmado"], true);
    assert_eq!(frio, indexado);
    assert_eq!(previa_fria, previa_indexada);
    assert_eq!(previa_fria.len(), 4);
    assert_eq!(&eventos_frios[..6], CONFIRMACAO_FRIA);
    assert_eq!(&eventos_indexados[..4], CONFIRMACAO_AQUECIDA);
    for (eventos, total) in [(&eventos_frios[..6], 10), (&eventos_indexados[..4], 8)] {
        let post = eventos
            .iter()
            .position(|evento| *evento == "POST grupo_acompanhamento_cadastrar")
            .unwrap();
        assert_eq!(eventos[post + 1], LISTAR);
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| **evento == "POST grupo_acompanhamento_cadastrar")
                .count(),
            1
        );
        assert_eq!(previa_fria.len() + eventos.len(), total);
    }
    eprintln!(
        "Jornada grupo-acompanhamento criar: índice desligado total=10 (prévia={previa_fria:?}, confirmação={:?}); índice inicialmente vazio total=8 (prévia={previa_indexada:?}, confirmação={:?}); confirmação mantém POST único e GET fresco do catálogo",
        &eventos_frios[..6],
        &eventos_indexados[..4]
    );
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
