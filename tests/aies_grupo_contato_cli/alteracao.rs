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
        .chain([("GET", LISTAR)])
        .chain([("GET", CONSULTAR)])
        .collect();
    verificar_bancada(
        vec![grupo("007"), grupo("7")],
        roteiro,
        false,
        vec![],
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
                    "unidade": UNIDADE, "id_grupo": "007",
                    "nome_anterior": "Grupo fictício", "nome": "Grupo fictício",
                    "descricao_anterior": "Descrição", "descricao": "Descrição editada & validada",
                    "contato_anterior": {"id":"09","nome":"Contato fictício"},
                    "contato": {"id":"020","nome":"Entidade distinta"},
                    "contatos_anteriores": [{"id":"09","nome":"Contato fictício"}],
                    "contatos": [{"id":"020","nome":"Entidade distinta"}],
                    "confirmado": false, "requisicoes": 5
                })
            );
            args.push("--confirmar");
            let confirmado = executar(&args, true);
            let mut esperado = previa;
            esperado["confirmado"] = true.into();
            esperado["requisicoes"] = 8.into();
            assert_eq!(confirmado, esperado);
        },
    );
}

#[test]
fn resposta_incerta_da_alteracao_preserva_resultado_da_releitura() {
    let recusa = "<html><textarea id='txaInfraValidacao'>Edicao recusada.</textarea></html>";
    for (status, corpo, falha_detalhe) in
        [(200, recusa, false), (200, recusa, true), (503, "", false)]
    {
        let roteiro = LISTA
            .into_iter()
            .chain([
                ("GET", CONSULTAR),
                ("GET", ALTERAR),
                ("POST", AUTOCOMPLETAR),
                ("POST", ALTERAR),
                ("GET", LISTAR),
                ("GET", CONSULTAR),
            ])
            .collect();
        let mut respostas = vec![(5, status, corpo)];
        if falha_detalhe {
            respostas.push((7, 503, ""));
        }
        verificar_bancada(
            vec![grupo("007")],
            roteiro,
            false,
            respostas,
            |_, _| {},
            |banco, ativo| {
                let relido = grupo_contato::obter(banco, ativo, "007").unwrap().unwrap();
                assert_eq!(relido.descricao, "Descrição editada");
                assert_eq!(relido.membros[0].id, "020");
            },
            |executar| {
                let resultado = executar(
                    &[
                        "grupo-contato",
                        "alterar",
                        "007",
                        "--descricao",
                        "Descrição editada",
                        "--contato",
                        "Entidade distinta",
                        "--confirmar",
                    ],
                    false,
                );
                let erro = resultado.as_str().unwrap();
                assert!(
                    erro.contains("Alteração do grupo de contatos não confirmada"),
                    "{erro}"
                );
                let causa = if status == 200 {
                    "ValidacaoRecusadaPeloSei"
                } else {
                    "503"
                };
                assert!(erro.contains(causa), "{erro}");
                if falha_detalhe {
                    assert!(
                        erro.contains("Releitura: inconclusiva (") && erro.contains("503"),
                        "{erro}"
                    );
                } else {
                    assert!(erro.contains("descrição confere"), "{erro}");
                    assert!(erro.contains("contato confere"), "{erro}");
                }
            },
        );
    }
}

#[test]
fn cria_altera_consulta_exclui_e_recria_grupo_sem_semear_id() {
    conferir_mutacoes(false);
}

#[test]
fn criacao_alteracao_e_exclusao_reusam_o_catalogo_da_sessao() {
    conferir_mutacoes(true);
}

fn conferir_mutacoes(reusar: bool) {
    let economia = usize::from(reusar);
    let catalogo = || LISTA[economia..].iter().copied();
    let detalhe = || {
        (!reusar)
            .then_some(LISTA)
            .into_iter()
            .flatten()
            .chain([("GET", CONSULTAR)])
    };
    let previa_cadastro = catalogo().chain([("GET", CADASTRAR), ("POST", AUTOCOMPLETAR)]);
    let cadastro = previa_cadastro
        .clone()
        .chain([("POST", CADASTRAR)])
        .chain([("GET", LISTAR)])
        .chain([("GET", CONSULTAR)]);
    let previa = catalogo().chain([
        ("GET", CONSULTAR),
        ("GET", ALTERAR),
        ("POST", AUTOCOMPLETAR),
    ]);
    let roteiro = reusar
        .then_some(LISTA)
        .into_iter()
        .flatten()
        .chain(previa_cadastro)
        .chain(cadastro.clone())
        .chain(previa.clone())
        .chain(previa)
        .chain([("POST", ALTERAR)])
        .chain([("GET", LISTAR)])
        .chain([("GET", CONSULTAR)])
        .chain(detalhe())
        .chain(catalogo())
        .chain(catalogo())
        .chain([("POST", EXCLUIR)])
        .chain([("GET", LISTAR)])
        .chain(catalogo())
        .chain(cadastro)
        .chain(detalhe())
        .collect();
    verificar_bancada(
        vec![],
        roteiro,
        reusar,
        vec![],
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
            if reusar {
                let aquecimento = executar(&["unidade", "listar-grupos-contatos"], true);
                assert_eq!(aquecimento["requisicoes"], 2);
            }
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
                    "descricao": "Inicial",
                    "contato": {"id":"020","nome":"Entidade distinta"},
                    "contatos": [{"id":"020","nome":"Entidade distinta"}],
                    "confirmado": false, "requisicoes": 4 - economia
                })
            );
            let mut criar = previa_criar.to_vec();
            criar.push("--confirmar");
            let primeiro = executar(&criar, true);
            let id = primeiro["id_grupo"].as_str().unwrap();
            assert_eq!(id, "1");
            assert_eq!(primeiro["confirmado"], true);
            assert_eq!(primeiro["requisicoes"], 7 - economia);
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
            assert_eq!(previa["requisicoes"], 5 - economia);
            alterar.push("--confirmar");
            let recibo = executar(&alterar, true);
            assert_eq!(recibo["id_grupo"], id);
            assert_eq!(recibo["descricao_anterior"], "Inicial");
            assert_eq!(recibo["contato_anterior"]["id"], "020");
            assert_eq!(recibo["confirmado"], true);
            assert_eq!(recibo["requisicoes"], 8 - economia);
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
                    "confirmado": false, "requisicoes": 2 - economia
                })
            );
            assert_eq!(
                executar(&["grupo-contato", "excluir", id, "--confirmar"], true),
                json!({
                    "unidade": UNIDADE, "id_grupo": id, "nome": "Grupo composto",
                    "confirmado": true, "requisicoes": 4 - economia
                })
            );
            assert_eq!(
                executar(&["unidade", "listar-grupos-contatos"], true),
                json!({
                    "unidade": UNIDADE, "origem": "web", "total_declarado": 0,
                    "total_observado": 0, "faixa_observada": null, "grupos": [],
                    "requisicoes": 2 - economia
                })
            );
            let segundo = executar(&criar, true);
            assert_eq!(segundo["id_grupo"], "2");
            assert_eq!(segundo["confirmado"], true);
            assert_eq!(
                executar(&["grupo-contato", "obter", "2"], true),
                json!({
                    "id": "2", "nome": "Grupo composto", "descricao": "Inicial",
                    "contatos": [{"id":"020","nome":"Entidade distinta"}]
                })
            );
        },
    );
}

#[test]
fn cria_e_edita_grupo_com_multiplos_contatos_e_edicao_parcial() {
    let criar = LISTA.into_iter().chain([
        ("GET", CADASTRAR),
        ("POST", AUTOCOMPLETAR),
        ("POST", AUTOCOMPLETAR),
        ("POST", CADASTRAR),
        ("GET", LISTAR),
        ("GET", CONSULTAR),
    ]);
    let renomear = LISTA.into_iter().chain([
        ("GET", CONSULTAR),
        ("GET", ALTERAR),
        ("POST", ALTERAR),
        ("GET", LISTAR),
        ("GET", CONSULTAR),
    ]);
    let adicionar_e_remover = LISTA.into_iter().chain([
        ("GET", CONSULTAR),
        ("GET", ALTERAR),
        ("POST", AUTOCOMPLETAR),
        ("POST", ALTERAR),
        ("GET", LISTAR),
        ("GET", CONSULTAR),
    ]);
    let remover_um = LISTA
        .into_iter()
        .chain([("GET", CONSULTAR), ("GET", ALTERAR)]);
    let roteiro = criar
        .chain(renomear)
        .chain(remover_um.clone())
        .chain(remover_um)
        .chain([("POST", ALTERAR), ("GET", LISTAR), ("GET", CONSULTAR)])
        .chain(adicionar_e_remover)
        .collect();
    verificar_bancada(
        vec![],
        roteiro,
        false,
        vec![],
        |acao, corpo| match acao {
            AUTOCOMPLETAR => assert!(
                corpo.ends_with("palavras_pesquisa=Entidade+distinta")
                    || corpo.ends_with("palavras_pesquisa=Entidade+sentinela")
            ),
            CADASTRAR => assert!(corpo.ends_with(
                "&hdnContatos=020%C2%B1Entidade+distinta%C2%A5022%C2%B1Entidade+sentinela"
            )),
            ALTERAR => assert!(corpo.contains("&hdnIdGrupoContato=1&")),
            _ => panic!("POST inesperado: {acao}"),
        },
        |banco, ativo| {
            let esperado = Grupo {
                id: "1".into(),
                nome: "Grupo multi renomeado".into(),
                descricao: "Inicial".into(),
                membros: vec![Membro {
                    id: "020".into(),
                    nome: "Entidade distinta".into(),
                }],
            };
            assert_eq!(
                grupo_contato::obter(banco, ativo, "1").unwrap(),
                Some(esperado)
            );
        },
        |executar| {
            let criado = executar(
                &[
                    "grupo-contato",
                    "criar",
                    "--nome",
                    "Grupo multi",
                    "--descricao",
                    "Inicial",
                    "--contato",
                    "Entidade distinta",
                    "--contato",
                    "Entidade sentinela",
                    "--confirmar",
                ],
                true,
            );
            assert_eq!(criado["id_grupo"], "1");
            assert!(criado.get("contato").is_none());
            assert_eq!(
                criado["contatos"],
                json!([
                    {"id":"020","nome":"Entidade distinta"},
                    {"id":"022","nome":"Entidade sentinela"}
                ])
            );

            let renomeado = executar(
                &[
                    "grupo-contato",
                    "alterar",
                    "1",
                    "--nome",
                    "Grupo multi renomeado",
                    "--confirmar",
                ],
                true,
            );
            assert_eq!(renomeado["nome_anterior"], "Grupo multi");
            assert_eq!(renomeado["nome"], "Grupo multi renomeado");
            assert_eq!(renomeado["descricao"], "Inicial");
            assert_eq!(renomeado["requisicoes"], 7);

            // Prévia parcial removendo um dos contatos (sem autocomplete POST)
            let previa_remover = executar(
                &[
                    "grupo-contato",
                    "alterar",
                    "1",
                    "--remover",
                    "Entidade distinta",
                ],
                true,
            );
            assert_eq!(
                previa_remover["contatos"],
                json!([{"id":"022","nome":"Entidade sentinela"}])
            );
            assert_eq!(previa_remover["requisicoes"], 4);

            // Confirma a remoção deixando apenas Entidade sentinela
            let removido = executar(
                &[
                    "grupo-contato",
                    "alterar",
                    "1",
                    "--remover",
                    "Entidade distinta",
                    "--confirmar",
                ],
                true,
            );
            assert_eq!(
                removido["contatos"],
                json!([{"id":"022","nome":"Entidade sentinela"}])
            );
            assert_eq!(removido["confirmado"], true);

            // Remover um contato e adicionar de volta o outro
            let editado = executar(
                &[
                    "grupo-contato",
                    "alterar",
                    "1",
                    "--remover",
                    "Entidade sentinela",
                    "--adicionar",
                    "Entidade distinta",
                    "--confirmar",
                ],
                true,
            );
            assert_eq!(
                editado["contatos"],
                json!([{"id":"020","nome":"Entidade distinta"}])
            );
            assert_eq!(editado["confirmado"], true);
        },
    );
}
