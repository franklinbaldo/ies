use super::{NUP_A, NUP_B, json};
use std::process::Command;

pub(super) fn aquecer(comando: impl Fn() -> Command) {
    for nup in [NUP_A, NUP_B] {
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
            .expect("leitura anterior à movimentação");
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(json(&saida)["numero"], nup);
    }
}
