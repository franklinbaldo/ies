//! Negativos da exclusão, CLI real e anti-IES sintético.
use super::{args_criar, bancada, executar_com, json};

#[test]
fn previa_obsoleta_por_alteracao_do_alvo_nao_exclui() {
    let (resultado, pedidos, estado) = bancada::executar_alteracao(|cli, trilha| {
        let mut excluir = vec!["--json", "grupo-envio", "excluir", "1"];
        let previa = cli.executar(&excluir);
        if !previa.status.success() {
            return Err(format!("prévia: {previa:?}"));
        }
        let aprovada = String::from_utf8_lossy(&previa.stdout).into_owned();
        let mut alterar = vec!["--json", "grupo-envio", "alterar", "1", "--nome", "Novo"];
        let previa_alterar = cli.executar(&alterar);
        if !previa_alterar.status.success() {
            return Err(format!("prévia alteração: {previa_alterar:?}"));
        }
        let arquivo = cli.guardar_previa(&String::from_utf8_lossy(&previa_alterar.stdout));
        alterar.extend(["--confirmar-previa", arquivo.to_str().ok_or("caminho")?]);
        let alterado = cli.executar(&alterar);
        if !alterado.status.success() {
            return Err(format!("alteração: {alterado:?}"));
        }
        let arquivo = cli.guardar_previa(&aprovada);
        excluir.extend(["--confirmar-previa", arquivo.to_str().ok_or("caminho")?]);
        let corte = trilha.lock().unwrap().len();
        Ok((cli.executar(&excluir), corte))
    });
    let (saida, corte) = resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("Prévia obsoleta"));
    assert!(
        pedidos[corte..]
            .iter()
            .any(|p| p == "GET grupo_unidade_excluir")
    );
    assert!(!pedidos[corte..].iter().any(|p| p.starts_with("POST ")));
    assert_eq!(estado.catalogo.0[0].1, "Novo");
    assert_eq!(estado.catalogo.0[1].1, "Sentinela");
    assert_eq!(estado.catalogo.2, 3);
}

#[test]
fn resposta_incerta_apos_exclusao_persistida_nao_repete_post() {
    let (resultado, pedidos, estado) =
        executar_com(Some("resposta_exclusao"), None, |cli, _| {
            for _ in 0..2 {
                let criado = cli.executar(&args_criar(true));
                if !criado.status.success() {
                    return Err(format!("criação: {criado:?}"));
                }
            }
            let mut args = vec!["--json", "grupo-envio", "excluir", "1"];
            let previa = cli.executar(&args);
            if !previa.status.success() {
                return Err(format!("prévia: {previa:?}"));
            }
            let arquivo = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
            args.extend(["--confirmar-previa", arquivo.to_str().ok_or("caminho")?]);
            Ok((previa, cli.executar(&args)))
        });
    let (previa, saida) = resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
    assert_eq!(json(&previa)["estado"], "previa");
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("Exclusão não confirmada"));
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_excluir")
            .count(),
        1
    );
    assert_eq!(
        estado.catalogo,
        (
            vec![("2".into(), "Grupo teste".into(), "Descrição".into())],
            vec![
                ("2".into(), "001".into(), "X - Unidade".into()),
                ("2".into(), "1".into(), "Y - Outra".into()),
            ],
            3,
        )
    );
}
