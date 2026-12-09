//! Falhas antes e depois do POST de edição, com conferência independente.
use super::*;

#[test]
fn cli_preserva_documentos_apos_rollback_ou_formulario_trocado() {
    for (instrucao, falha_edicao) in [
        (Some("RAISE(ABORT, 'falha final')"), FalhaEdicao::Nenhuma),
        (Some("RAISE(IGNORE)"), FalhaEdicao::Nenhuma),
        (None, FalhaEdicao::DestinoTrocado),
        (None, FalhaEdicao::BaseTrocada),
    ] {
        let pasta = Pasta::nova();
        let (doc, trilha, estado) = executar_jornada(
            &pasta,
            false,
            falha_edicao,
            false,
            false,
            move |banco, origem| {
                preparar_jornada(banco, origem);
                if let Some(instrucao) = instrucao {
                    banco
                        .execute_batch(&format!(
                            "CREATE TEMP TRIGGER jornada_falha_final
                     BEFORE UPDATE OF assinaturas ON documento_editor
                     WHEN OLD.cenario='bdd-246-cli'
                     BEGIN SELECT {instrucao}; END;"
                        ))
                        .unwrap();
                }
            },
            |comando, registro| {
                let criado = conferir(comando(&criar(true)));
                let doc = criado["numero_sei"].as_str().unwrap();
                let antes = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
                let inicial = antes["versao_atual"].as_u64().unwrap();
                if falha_edicao == FalhaEdicao::BaseTrocada {
                    assert_eq!(inicial, 2, "versão da fixture usada no proxy");
                }
                let proxima = inicial.checked_add(1).unwrap();
                let fotos = pasta.0.join("antes-da-falha");
                fs::create_dir(&fotos).unwrap();
                let revisoes: Vec<_> = antes["versoes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        let v = r["versao"].as_u64().unwrap();
                        (v, ler_revisao(comando, doc, v, inicial, &fotos))
                    })
                    .collect();
                assert_eq!(revisoes.len(), 2);
                let base_nome = format!("{doc}.v{inicial}.html");
                let base = fs::read_to_string(pasta.0.join(&base_nome)).unwrap();
                assert_eq!(base.matches(CORPO_A).count(), 1);
                let nome = format!("{doc}.v{proxima}.html");
                let editada = base.replace(CORPO_A, CORPO_B);
                pasta.privado(&nome, &editada);
                let v = inicial.to_string();
                let n = registro.lock().unwrap().len();
                let previa = conferir(comando(&[
                    "--json",
                    "documento",
                    "salvar",
                    doc,
                    "--versao",
                    &v,
                ]));
                assert_eq!(previa["confirmado"], false);
                assert_eq!(registro.lock().unwrap().len(), n);
                let falha = comando(&[
                    "--json",
                    "documento",
                    "salvar",
                    doc,
                    "--versao",
                    &v,
                    "--confirmar",
                ]);
                let stderr = String::from_utf8_lossy(&falha.stderr);
                if matches!(
                    falha_edicao,
                    FalhaEdicao::DestinoTrocado | FalhaEdicao::BaseTrocada
                ) {
                    falha_cli::falha(&falha, "EditorForaDaForma");
                    assert!(!stderr.contains("efeito incerto"));
                } else {
                    let erro = if stderr.starts_with("Error: ReleituraFalhou") {
                        "ReleituraFalhou"
                    } else {
                        "EdicaoNaoComprovada"
                    };
                    falha_cli::falha(&falha, erro);
                    assert!(stderr.contains("não repita --confirmar"));
                    assert!(stderr.contains("ies documento listar-versoes DOC"));
                    assert!(stderr.contains("ies documento DOC --sem-cache --saida DIR"));
                }
                let depois = conferir(comando(&["--json", "documento", "listar-versoes", doc]));
                for campo in ["numero", "processo", "versao_atual", "total", "versoes"] {
                    assert_eq!(depois[campo], antes[campo]);
                }
                let releitura = pasta.0.join("depois-da-falha");
                fs::create_dir(&releitura).unwrap();
                for (versao, html) in revisoes {
                    assert_eq!(ler_revisao(comando, doc, versao, inicial, &releitura), html);
                }
                let atual = conferir(comando(&[
                    "--json",
                    "documento",
                    doc,
                    "--saida",
                    releitura.to_str().unwrap(),
                    "--sem-cache",
                ]));
                assert_eq!(atual["documentos"][0]["versao"], inicial);
                assert_eq!(
                    fs::read_to_string(releitura.join(&base_nome)).unwrap(),
                    base
                );
                assert_eq!(fs::read_to_string(pasta.0.join(&nome)).unwrap(), editada);
                assert_eq!(fs::read_to_string(pasta.0.join(&base_nome)).unwrap(), base);
                doc.to_owned()
            },
        );
        let posts: Vec<_> = trilha
            .iter()
            .filter(|p| p.starts_with("POST editor_salvar:"))
            .collect();
        if matches!(
            falha_edicao,
            FalhaEdicao::DestinoTrocado | FalhaEdicao::BaseTrocada
        ) {
            assert!(
                posts.is_empty(),
                "não enviar POST com formulário divergente"
            );
            assert!(
                trilha
                    .iter()
                    .any(|p| p.starts_with("GET editor_montar: 200"))
            );
        } else {
            assert_eq!(posts.len(), 1);
            assert!(!posts[0].starts_with("POST editor_salvar: 200"));
        }
        assert_eq!(estado.documentos.len(), 2);
        let ids =
            documento_versoes::ids_por_numero(&estado.banco, &estado.instalacao, CENARIO, &doc)
                .unwrap();
        assert_eq!(ids.len(), 1);
        let persistido =
            documento_versoes::ler(&estado.banco, &estado.instalacao, CENARIO, &ids[0])
                .unwrap()
                .unwrap();
        assert_eq!(persistido.numero_processo, NUP);
        assert_eq!(persistido.id_procedimento, "10");
        if falha_edicao == FalhaEdicao::DestinoTrocado {
            assert_eq!(persistido.id_documento, "2");
        }
        assert_eq!(persistido.revisoes.len(), 2);
        assert_eq!(persistido.revisoes[0].html_corpo, CORPO_ANTIGO);
        assert_eq!(persistido.revisoes[1].html_corpo, CORPO_A);
        assert_eq!(persistido.revisoes[1].modificacao, "17/11/2026 10:00:01");
        let vizinho = estado
            .documentos
            .iter()
            .find(|d| d.numero_sei != doc)
            .unwrap();
        if falha_edicao == FalhaEdicao::DestinoTrocado {
            assert_eq!(vizinho.id, 1);
        }
        let preservado = documento_versoes::ler(
            &estado.banco,
            &estado.instalacao,
            CENARIO,
            &vizinho.id.to_string(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(preservado.revisoes.len(), 1);
        assert_eq!(preservado.revisoes[0].html_corpo, CORPO_ANTIGO);
        let oferta: (i64, i64) = estado
            .banco
            .query_row(
                "SELECT editavel, assinaturas FROM documento_editor
             WHERE origem=?1 AND cenario=?2 AND id_documento=?3",
                rusqlite::params![estado.instalacao.url_base(), CENARIO, ids[0]],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(oferta, (1, 0));
    }
}
