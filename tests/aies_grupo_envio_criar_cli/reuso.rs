use super::*;

fn requisicoes(trilha: &std::sync::Mutex<Vec<String>>) -> usize {
    trilha
        .lock()
        .unwrap()
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .count()
}

#[test]
fn cli_reusa_oferta_publicada_com_indice_isolado_e_caminho_frio_sem_indice() {
    let ((fria, aquecimento, quente, confirmada, contagens), pedidos, estado) =
        executar_com(None, None, |cli, trilha| {
            let inicio_frio = requisicoes(trilha);
            let fria = cli.executar(&args_criar(false));
            let fim_frio = requisicoes(trilha);
            let contagem_fria = fim_frio - inicio_frio;

            let inicio_aquecimento = fim_frio;
            let aquecimento = cli.executar_lupa(&["--json", "grupo-envio", "listar"]);
            let fim_aquecimento = requisicoes(trilha);
            let contagem_aquecimento = fim_aquecimento - inicio_aquecimento;

            let quente = cli.executar_lupa(&args_criar(false));
            let fim_previa_quente = requisicoes(trilha);
            let confirmada = cli.executar_lupa(&args_criar(true));
            let fim_confirmacao_quente = requisicoes(trilha);
            (
                fria,
                aquecimento,
                quente,
                confirmada,
                (
                    contagem_fria,
                    contagem_aquecimento,
                    fim_previa_quente - fim_aquecimento,
                    fim_confirmacao_quente - fim_previa_quente,
                ),
            )
        });
    assert!(fria.status.success(), "{fria:?} {pedidos:?}");
    assert!(aquecimento.status.success(), "{aquecimento:?} {pedidos:?}");
    assert!(quente.status.success(), "{quente:?} {pedidos:?}");
    assert!(confirmada.status.success(), "{confirmada:?} {pedidos:?}");
    assert_eq!(json(&fria)["estado"], "previa");
    assert_eq!(json(&quente)["estado"], "previa");
    assert_eq!(json(&confirmada)["estado"], "criado");
    assert_eq!(contagens, (5, 2, 4, 7), "{pedidos:?}");
    assert_eq!(post_mutador(&pedidos), 1);
    let post = pedidos
        .iter()
        .position(|pedido| pedido == "POST grupo_unidade_cadastrar")
        .unwrap();
    assert_eq!(
        &pedidos[post + 1..],
        ["GET grupo_unidade_listar", "GET grupo_unidade_consultar"]
    );
    conferir_persistencia(&estado.catalogo);
}

#[test]
fn cli_alteracao_reusa_catalogo_na_previa_e_releitura() {
    let ((previa, confirmada, contagens), pedidos, estado) =
        super::bancada::executar_alteracao(|cli, trilha| {
            let inicio = requisicoes(trilha);
            let aquecimento = cli.executar_lupa(&["--json", "grupo-envio", "listar"]);
            let fim_aquecimento = requisicoes(trilha);
            let mut args = vec!["--json", "grupo-envio", "alterar", "1", "--nome", "Novo"];
            let previa = cli.executar_lupa(&args);
            let fim_previa = requisicoes(trilha);
            let arquivo = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
            let arquivo = arquivo.to_str().unwrap();
            args.extend(["--confirmar-previa", arquivo]);
            let confirmada = cli.executar_lupa(&args);
            let fim_confirmacao = requisicoes(trilha);
            assert!(aquecimento.status.success(), "{aquecimento:?}");
            (
                previa,
                confirmada,
                (
                    fim_aquecimento - inicio,
                    fim_previa - fim_aquecimento,
                    fim_confirmacao - fim_previa,
                ),
            )
        });
    assert!(previa.status.success(), "{previa:?} {pedidos:?}");
    assert!(confirmada.status.success(), "{confirmada:?} {pedidos:?}");
    assert_eq!(json(&previa)["estado"], "previa");
    assert_eq!(json(&confirmada)["estado"], "alterado");
    assert_eq!(contagens, (2, 2, 5), "{pedidos:?}");
    let eventos_http: Vec<_> = pedidos
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .collect();
    let post = eventos_http
        .iter()
        .position(|pedido| *pedido == "POST grupo_unidade_alterar")
        .unwrap();
    assert_eq!(
        &eventos_http[post + 1..],
        ["GET grupo_unidade_listar", "GET grupo_unidade_alterar"]
    );
    assert_eq!(
        estado.catalogo.0[0],
        ("1".to_owned(), "Novo".to_owned(), "\nA  B\n".to_owned())
    );
}

#[test]
fn cli_exclusao_reusa_catalogo_na_previa_e_releitura() {
    let ((previa, confirmada, contagens), pedidos, estado) =
        executar_com(None, None, |cli, trilha| {
            for _ in 0..2 {
                let criado = cli.executar(&args_criar(true));
                assert!(criado.status.success(), "{criado:?}");
            }
            let inicio = requisicoes(trilha);
            let aquecimento = cli.executar_lupa(&["--json", "grupo-envio", "listar"]);
            let fim_aquecimento = requisicoes(trilha);
            let mut args = vec!["--json", "grupo-envio", "excluir", "1"];
            let previa = cli.executar_lupa(&args);
            let fim_previa = requisicoes(trilha);
            let arquivo = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
            let arquivo = arquivo.to_str().unwrap();
            args.extend(["--confirmar-previa", arquivo]);
            let confirmada = cli.executar_lupa(&args);
            let fim_confirmacao = requisicoes(trilha);
            assert!(aquecimento.status.success(), "{aquecimento:?}");
            (
                previa,
                confirmada,
                (
                    fim_aquecimento - inicio,
                    fim_previa - fim_aquecimento,
                    fim_confirmacao - fim_previa,
                ),
            )
        });
    assert!(previa.status.success(), "{previa:?} {pedidos:?}");
    assert!(confirmada.status.success(), "{confirmada:?} {pedidos:?}");
    assert_eq!(json(&previa)["estado"], "previa");
    assert_eq!(json(&confirmada)["estado"], "excluido");
    assert_eq!(contagens, (2, 2, 4), "{pedidos:?}");
    let post = pedidos
        .iter()
        .position(|pedido| pedido == "POST grupo_unidade_excluir")
        .unwrap();
    assert_eq!(pedidos[post + 1..], ["GET grupo_unidade_listar"]);
    assert_eq!(estado.catalogo.0.len(), 1);
    assert_eq!(estado.catalogo.0[0].0, "2");
    assert_eq!(estado.catalogo.0[0].1, "Grupo teste");
}
