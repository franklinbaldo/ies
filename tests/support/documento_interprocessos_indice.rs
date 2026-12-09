use super::{NUP_A, NUP_B, json};
use std::process::Command;

pub(super) fn aquecer(comando: impl Fn() -> Command) {
    for nup in [NUP_A, NUP_B] {
        aquecer_nup(&comando, nup);
    }
}

pub(super) fn aquecer_nup(comando: impl Fn() -> Command, nup: &str) {
    let saida = comando()
        .args([
            "--json",
            "processo",
            nup,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ])
        .output()
        .expect("leitura anterior para aquecer o índice");
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["numero"], nup);
}

pub(super) fn conferir_consulta_informativa(mut comando: Command) {
    let primeira = comando
        .args([
            "--json",
            "processo",
            NUP_A,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
        ])
        .output()
        .expect("consulta informativa anterior");
    assert_eq!(
        primeira.status.code(),
        Some(0),
        "processo com pasta pendente: {}",
        String::from_utf8_lossy(&primeira.stderr)
    );
    let observado: serde_json::Value = serde_json::from_slice(&primeira.stdout).unwrap();
    assert_eq!(observado["numero"], NUP_A);
    assert_eq!(observado["documentos_incluidos"], false);
    assert_eq!(observado["documentos"], serde_json::json!([]));
    assert!(
        observado["aviso_leitura_parcial"]
            .as_str()
            .is_some_and(|aviso| aviso.contains("leitura parcial")),
        "lista vazia não significa ausência: {observado}"
    );
}
