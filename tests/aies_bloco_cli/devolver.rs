use super::{Cenario, executar_fluxo, json};

#[test]
fn devolver_previa_recebido_na_unidade_sem_escrita() {
    let (saida, pedidos) = executar_fluxo(Cenario::DevolverPrevia);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let valor = json(&saida);
    assert_eq!(valor["unidade"], "TESTE");
    assert_eq!(valor["bloco"]["numero"], "2195");
    assert_eq!(valor["bloco"]["estado"], "Recebido");
    assert_eq!(valor["alterado"], false);
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}

#[test]
fn devolver_previa_recusa_bloco_gerado() {
    let (saida, pedidos) = executar_fluxo(Cenario::DevolverGerado);
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("EstadoNaoRecebido"));
    assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
}
