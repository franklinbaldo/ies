//! Alteração do mesmo grupo lexical e releitura da descrição e do contato.
use super::*;

const ALTERAR: &str = "grupo_contato_alterar";

#[test]
fn altera_membro_e_descricao_preservando_grupos_vizinhos_e_id_lexical() {
    let previa = LISTA.into_iter().chain([
        ("GET", CONSULTAR),
        ("GET", ALTERAR),
        ("POST", AUTOCOMPLETAR),
    ]);
    let roteiro = previa
        .clone()
        .chain(previa)
        .chain([("POST", ALTERAR)])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .collect();
    verificar_bancada(
        vec![grupo("007"), grupo("7")],
        roteiro,
        None,
        |acao, corpo| match acao {
            AUTOCOMPLETAR => assert!(corpo.ends_with("palavras_pesquisa=Entidade+distinta")),
            ALTERAR => {
                assert!(corpo.contains("hdnInfraTipoPagina=1&sbmAlterarGrupoContato=Salvar&"));
                assert!(corpo.contains("&hdnIdContato=&hdnIdGrupoContato=007&"));
                assert!(corpo.ends_with("&hdnContatos=020%C2%B1Entidade+distinta"));
            }
            _ => panic!("POST inesperado"),
        },
        |banco, ativo| {
            let esperado = Grupo {
                id: "007".into(),
                nome: "Grupo fictício".into(),
                descricao: "Descrição editada & validada".into(),
                membros: vec![Membro {
                    id: "020".into(),
                    nome: "Entidade distinta".into(),
                }],
            };
            assert_eq!(
                grupo_contato::obter(banco, ativo, "007").unwrap(),
                Some(esperado)
            );
            assert_eq!(
                grupo_contato::obter(banco, ativo, "7").unwrap(),
                Some(grupo("7"))
            );
            assert_eq!(
                grupo_contato::listar(banco, ativo).unwrap().unwrap().len(),
                2
            );
        },
        |executar| {
            let mut args = vec![
                "grupo-contato",
                "alterar",
                "007",
                "--descricao",
                "Descrição editada & validada",
                "--contato",
                "Entidade distinta",
            ];
            let previa = executar(&args, true);
            assert_eq!(
                previa,
                json!({
                    "unidade": UNIDADE, "id_grupo": "007", "nome": "Grupo fictício",
                    "descricao_anterior": "Descrição", "descricao": "Descrição editada & validada",
                    "contato_anterior": {"id":"09","nome":"Contato fictício"},
                    "contato": {"id":"020","nome":"Entidade distinta"},
                    "confirmado": false, "requisicoes": 5
                })
            );
            args.push("--confirmar");
            let confirmado = executar(&args, true);
            let mut esperado = previa;
            esperado["confirmado"] = true.into();
            esperado["requisicoes"] = 9.into();
            assert_eq!(confirmado, esperado);
        },
    );
}

#[test]
fn cria_altera_consulta_exclui_e_recria_grupo_sem_semear_id() {
    let previa_cadastro = LISTA
        .into_iter()
        .chain([("GET", CADASTRAR), ("POST", AUTOCOMPLETAR)]);
    let cadastro = previa_cadastro
        .clone()
        .chain([("POST", CADASTRAR)])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)]);
    let previa = LISTA.into_iter().chain([
        ("GET", CONSULTAR),
        ("GET", ALTERAR),
        ("POST", AUTOCOMPLETAR),
    ]);
    let roteiro = previa_cadastro
        .chain(cadastro.clone())
        .chain(previa.clone())
        .chain(previa)
        .chain([("POST", ALTERAR)])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .chain(LISTA)
        .chain(LISTA)
        .chain([("POST", EXCLUIR)])
        .chain(LISTA)
        .chain(LISTA)
        .chain(LISTA)
        .chain(cadastro)
        .chain(LISTA)
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .collect();
    verificar_bancada(
        vec![],
        roteiro,
        None,
        |acao, corpo| match acao {
            AUTOCOMPLETAR => assert!(
                corpo.ends_with("palavras_pesquisa=Entidade+distinta")
                    || corpo.ends_with("palavras_pesquisa=Entidade+sentinela")
            ),
            CADASTRAR => assert!(corpo.ends_with("&hdnContatos=020%C2%B1Entidade+distinta")),
            ALTERAR => {
                assert!(corpo.contains("&hdnIdContato=&hdnIdGrupoContato=1&"));
                assert!(corpo.ends_with("&hdnContatos=022%C2%B1Entidade+sentinela"));
            }
            EXCLUIR => assert!(corpo.contains("&hdnInfraItemId=1&")),
            _ => panic!("POST inesperado"),
        },
        |banco, ativo| {
            assert_eq!(grupo_contato::obter(banco, ativo, "1").unwrap(), None);
            let esperado = Grupo {
                id: "2".into(),
                nome: "Grupo composto".into(),
                descricao: "Inicial".into(),
                membros: vec![Membro {
                    id: "020".into(),
                    nome: "Entidade distinta".into(),
                }],
            };
            assert_eq!(
                grupo_contato::obter(banco, ativo, "2").unwrap(),
                Some(esperado)
            );
            assert_eq!(
                grupo_contato::listar(banco, ativo).unwrap().unwrap().len(),
                1
            );
        },
        |executar| {
            let previa_criar = [
                "grupo-contato",
                "criar",
                "--nome",
                "Grupo composto",
                "--descricao",
                "Inicial",
                "--contato",
                "Entidade distinta",
            ];
            assert_eq!(
                executar(&previa_criar, true),
                json!({
                    "unidade": UNIDADE, "id_grupo": null, "nome": "Grupo composto",
                    "descricao": "Inicial", "contato": {"id":"020","nome":"Entidade distinta"},
                    "confirmado": false, "requisicoes": 4
                })
            );
            let mut criar = previa_criar.to_vec();
            criar.push("--confirmar");
            let primeiro = executar(&criar, true);
            let id = primeiro["id_grupo"].as_str().unwrap();
            assert_eq!(id, "1");
            assert_eq!(primeiro["confirmado"], true);
            let mut alterar = vec![
                "grupo-contato",
                "alterar",
                id,
                "--descricao",
                "Alterada",
                "--contato",
                "Entidade sentinela",
            ];
            let previa = executar(&alterar, true);
            assert_eq!(previa["descricao_anterior"], "Inicial");
            assert_eq!(previa["contato_anterior"]["id"], "020");
            assert_eq!(previa["contato"]["id"], "022");
            assert_eq!(previa["confirmado"], false);
            alterar.push("--confirmar");
            let recibo = executar(&alterar, true);
            assert_eq!(recibo["id_grupo"], id);
            assert_eq!(recibo["descricao_anterior"], "Inicial");
            assert_eq!(recibo["contato_anterior"]["id"], "020");
            assert_eq!(recibo["confirmado"], true);
            let detalhe = executar(&["grupo-contato", "obter", id], true);
            assert_eq!(
                detalhe,
                json!({
                    "id": id, "nome": "Grupo composto", "descricao": "Alterada",
                    "contatos": [{"id":"022","nome":"Entidade sentinela"}]
                })
            );
            assert_eq!(
                executar(&["grupo-contato", "excluir", id], true),
                json!({
                    "unidade": UNIDADE, "id_grupo": id, "nome": "Grupo composto",
                    "confirmado": false, "requisicoes": 2
                })
            );
            assert_eq!(
                executar(&["grupo-contato", "excluir", id, "--confirmar"], true),
                json!({
                    "unidade": UNIDADE, "id_grupo": id, "nome": "Grupo composto",
                    "confirmado": true, "requisicoes": 5
                })
            );
            assert_eq!(
                executar(&["unidade", "listar-grupos-contatos"], true),
                json!({
                    "unidade": UNIDADE, "origem": "web", "total_declarado": 0,
                    "total_observado": 0, "faixa_observada": null, "grupos": [],
                    "requisicoes": 2
                })
            );
            assert_eq!(
                executar(&["grupo-contato", "obter", id], false),
                Value::Null
            );
            let segundo = executar(&criar, true);
            let novo_id = segundo["id_grupo"].as_str().unwrap();
            assert_eq!(novo_id, "2");
            assert_ne!(novo_id, id);
            assert_eq!(segundo["confirmado"], true);
            assert_eq!(
                executar(&["grupo-contato", "obter", id], false),
                Value::Null
            );
            assert_eq!(
                executar(&["grupo-contato", "obter", novo_id], true),
                json!({
                    "id": novo_id, "nome": "Grupo composto", "descricao": "Inicial",
                    "contatos": [{"id":"020","nome":"Entidade distinta"}]
                })
            );
        },
    );
}

#[test]
fn alteracao_gravada_sem_releitura_nao_repete_post_e_permite_consulta() {
    let roteiro = LISTA
        .into_iter()
        .chain([
            ("GET", CONSULTAR),
            ("GET", ALTERAR),
            ("POST", AUTOCOMPLETAR),
            ("POST", ALTERAR),
        ])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .chain(LISTA)
        .chain([("GET", CONSULTAR)])
        .collect::<Vec<_>>();
    assert_eq!(roteiro.len(), 12);
    assert_eq!(roteiro[8], ("GET", CONSULTAR));
    verificar_bancada(
        vec![grupo("007"), grupo("7")],
        roteiro,
        Some(8),
        |acao, corpo| match acao {
            AUTOCOMPLETAR => assert!(corpo.ends_with("palavras_pesquisa=Entidade+distinta")),
            ALTERAR => {
                assert!(corpo.contains("&hdnIdContato=&hdnIdGrupoContato=007&"));
                assert!(corpo.ends_with("&hdnContatos=020%C2%B1Entidade+distinta"));
            }
            _ => panic!("POST inesperado"),
        },
        |banco, ativo| {
            assert_eq!(
                grupo_contato::obter(banco, ativo, "007").unwrap(),
                Some(Grupo {
                    id: "007".into(),
                    nome: "Grupo fictício".into(),
                    descricao: "Alterada".into(),
                    membros: vec![Membro {
                        id: "020".into(),
                        nome: "Entidade distinta".into(),
                    }],
                })
            );
            assert_eq!(
                grupo_contato::obter(banco, ativo, "7").unwrap(),
                Some(grupo("7"))
            );
        },
        |executar| {
            assert_eq!(
                executar(
                    &[
                        "grupo-contato",
                        "alterar",
                        "007",
                        "--descricao",
                        "Alterada",
                        "--contato",
                        "Entidade distinta",
                        "--confirmar",
                    ],
                    false,
                ),
                Value::Null
            );
            assert_eq!(
                executar(&["grupo-contato", "obter", "007"], true),
                json!({
                    "id": "007", "nome": "Grupo fictício", "descricao": "Alterada",
                    "contatos": [{"id":"020","nome":"Entidade distinta"}]
                })
            );
        },
    );
}
