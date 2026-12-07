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
