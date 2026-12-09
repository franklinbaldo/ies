//! Outro operador publica entre a leitura da base e o GET do editor.
use super::*;

#[test]
fn cli_preserva_versao_concorrente_sem_post_da_base_antiga() {
    let pasta = Pasta::nova();
    let (doc, trilha, estado) = executar_jornada(
        &pasta,
        false,
        FalhaEdicao::BaseConcorrente,
        false,
        false,
        preparar_jornada,
        |comando, registro| {
            let criado = conferir(comando(&criar(true)));
            let doc = criado["numero_sei"].as_str().unwrap();
            assert_eq!(doc, "1000002");
            let antes = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
            assert_eq!(antes["versao_atual"], 2);
            let fotos = pasta.0.join("corrida-antes");
            fs::create_dir(&fotos).unwrap();
            let antiga = ler_revisao(comando, doc, 1, 2, &fotos);
            let base = ler_revisao(comando, doc, 2, 2, &fotos);
            assert_eq!(base.matches(CORPO_A).count(), 1);
            let base_nome = format!("{doc}.v2.html");
            let nome = format!("{doc}.v3.html");
            assert_eq!(fs::read_to_string(pasta.0.join(&base_nome)).unwrap(), base);
            let editada = base.replace(CORPO_A, CORPO_B);
            pasta.privado(&nome, &editada);

            let inicio = registro.lock().unwrap().len();
            let falha = comando(&[
                "--json",
                "documento",
                "salvar",
                doc,
                "--versao",
                "2",
                "--confirmar",
            ]);
            falha_cli::falha(&falha, "EditorForaDaForma");
            assert!(!String::from_utf8_lossy(&falha.stderr).contains("efeito incerto"));
            {
                let registro = registro.lock().unwrap();
                let janela = &registro[inicio..];
                let editor = janela
                    .iter()
                    .position(|p| p.starts_with("GET editor_montar: 200"))
                    .unwrap();
                assert!(
                    janela[..editor]
                        .iter()
                        .any(|p| p.starts_with("GET documento_visualizar: 200"))
                );
                assert!(!janela.iter().any(|p| p.starts_with("POST editor_salvar:")));
            }
            let depois = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
            assert_eq!(depois["versao_atual"], 3);
            let posteriores = depois["versoes"].as_array().unwrap();
            let anteriores = antes["versoes"].as_array().unwrap();
            assert_eq!(posteriores.len(), anteriores.len() + 1);
            assert_eq!(
                posteriores
                    .iter()
                    .filter(|r| r["versao"] != 3)
                    .collect::<Vec<_>>(),
                anteriores.iter().collect::<Vec<_>>()
            );
            let releitura = pasta.0.join("corrida-depois");
            fs::create_dir(&releitura).unwrap();
            assert_eq!(ler_revisao(comando, doc, 1, 3, &releitura), antiga);
            assert_eq!(ler_revisao(comando, doc, 2, 3, &releitura), base);
            let atual = conferir(comando(&[
                "--json",
                "documento",
                doc,
                "--sem-cache",
                "--saida",
                releitura.to_str().unwrap(),
            ]));
            assert_eq!(atual["documentos"][0]["numero"], doc);
            assert_eq!(atual["documentos"][0]["versao"], 3);
            let publicada = fs::read_to_string(releitura.join(&nome)).unwrap();
            let (_, resto) = publicada.split_once("<main id='corpoEditavel'>").unwrap();
            assert_eq!(
                resto.split_once("</main>").unwrap().0,
                falha_edicao::CORPO_CONCORRENTE
            );
            assert_eq!(fs::read_to_string(pasta.0.join(&nome)).unwrap(), editada);
            assert_eq!(fs::read_to_string(pasta.0.join(&base_nome)).unwrap(), base);
            doc.to_owned()
        },
    );
    assert!(!trilha.iter().any(|p| p.starts_with("POST editor_salvar:")));
    assert_eq!(estado.documentos.len(), 2);
    let ids = documento_versoes::ids_por_numero(&estado.banco, &estado.instalacao, CENARIO, &doc)
        .unwrap();
    assert_eq!(ids, vec!["2".to_owned()]);
    let persistido = documento_versoes::ler(&estado.banco, &estado.instalacao, CENARIO, &ids[0])
        .unwrap()
        .unwrap();
    assert_eq!(persistido.numero_processo, NUP);
    assert_eq!(
        persistido
            .revisoes
            .iter()
            .map(|r| r.versao.get())
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    assert_eq!(persistido.revisoes[0].html_corpo, CORPO_ANTIGO);
    assert_eq!(persistido.revisoes[1].html_corpo, CORPO_A);
    assert_eq!(
        persistido.revisoes[2].html_corpo,
        falha_edicao::CORPO_CONCORRENTE
    );
    let vizinho = documento_versoes::ler(&estado.banco, &estado.instalacao, CENARIO, "1")
        .unwrap()
        .unwrap();
    assert_eq!(vizinho.revisoes.len(), 1);
    assert_eq!(vizinho.revisoes[0].html_corpo, CORPO_ANTIGO);
}
