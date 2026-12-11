use super::*;

const NOME_NOVO: &str = "Grupo de ensaio";

fn args_criar() -> [&'static str; 8] {
    [
        "grupo-contato",
        "criar",
        "--nome",
        NOME_NOVO,
        "--descricao",
        "Descrição de ensaio",
        "--contato",
        "Entidade distinta",
    ]
}

fn executar_criacao_incerta(falha_releitura: bool) {
    let roteiro = LISTA
        .into_iter()
        .chain([
            ("GET", CADASTRAR),
            ("POST", AUTOCOMPLETAR),
            ("POST", CADASTRAR),
            ("GET", LISTAR),
        ])
        .chain(
            (!falha_releitura)
                .then_some([("GET", CONSULTAR)])
                .into_iter()
                .flatten(),
        )
        .collect();
    let mut respostas = vec![(4, 503, "POST recusado após encaminhamento")];
    if falha_releitura {
        respostas.push((5, 502, "catálogo indisponível"));
    }
    verificar_bancada(
        vec![],
        roteiro,
        false,
        respostas,
        |acao, corpo| match acao {
            AUTOCOMPLETAR => assert!(corpo.ends_with("palavras_pesquisa=Entidade+distinta")),
            CADASTRAR => assert!(corpo.contains("hdnContatos=020%")),
            _ => panic!("POST inesperado: {acao}"),
        },
        |banco, ativo| {
            let criado = Grupo {
                id: "1".into(),
                nome: NOME_NOVO.into(),
                descricao: "Descrição de ensaio".into(),
                membros: vec![Membro {
                    id: "020".into(),
                    nome: "Entidade distinta".into(),
                }],
            };
            assert_eq!(
                grupo_contato::obter(banco, ativo, "1").unwrap(),
                Some(criado)
            );
            assert_eq!(
                grupo_contato::listar(banco, ativo).unwrap().unwrap().len(),
                1
            );
        },
        |executar| {
            let mut args = args_criar().to_vec();
            args.push("--confirmar");
            let erro = executar(&args, false).as_str().unwrap().to_owned();
            assert!(erro.contains("503"), "erro original do POST: {erro}");
            if falha_releitura {
                assert!(erro.contains("Releitura: inconclusiva ("), "{erro}");
                assert!(erro.contains("502"), "falha da releitura: {erro}");
                assert!(
                    !erro.contains("candidato"),
                    "sem candidato sem catálogo: {erro}"
                );
            } else {
                assert!(erro.contains("Releitura: candidato 1"), "{erro}");
                assert!(
                    !erro.contains("\"confirmado\":true"),
                    "sem sucesso sem aceite: {erro}"
                );
            }
        },
    );
}

#[test]
fn post_com_erro_e_novo_candidato_lido_nao_anuncia_sucesso() {
    executar_criacao_incerta(false);
}

#[test]
fn post_e_catalogo_com_erros_distintos_preservam_as_duas_causas() {
    executar_criacao_incerta(true);
}
