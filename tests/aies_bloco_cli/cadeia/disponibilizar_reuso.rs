//! Reuse the validated signature-block offer after the confirmed POST.
use super::*;

const ESCOPO: &str = "&infra_sistema=100000100&infra_unidade_atual=110000001&";

#[test]
fn disponibilizar_reusa_lista_com_escopo_publicado_apos_post() {
    let (db, instalacao) = preparar();
    let (db, saida, pedidos) = executar_cli_com_escopo(
        db,
        &instalacao,
        CENARIO,
        &[
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "disponibilizar",
            ALVO,
            "--confirmar",
        ],
        9,
        Some(ESCOPO),
    );
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(pedidos.len(), 9);
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert_eq!(
        lista(&db, &instalacao, CENARIO).linhas[0].estado,
        "Disponibilizado"
    );
    for unidade in ["a", "b"] {
        assert_eq!(
            lista(&db, &instalacao, unidade).linhas[0].estado,
            "Recebido"
        );
    }
}
