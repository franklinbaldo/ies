use super::{bancada, json};
use std::process::Output;

struct Medicao {
    previa: Output,
    confirmada: Output,
    obtido: Output,
    contagens: [usize; 3],
}

fn requisicoes(eventos: &std::sync::Mutex<Vec<String>>) -> usize {
    let eventos = eventos.lock().unwrap().clone();
    eventos
        .iter()
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .count()
}

/// Alteração confirmada publica na sessão o detalhe que a releitura fresca validou.
#[test]
fn cli_alterar_previa_confirmacao_e_obter_sem_aquecimento_explicito() {
    let (medicao, pedidos, estado) = bancada::executar_alteracao(|cli, trilha| {
        let antes_previa = requisicoes(trilha);
        let mut args = vec!["--json", "grupo-envio", "alterar", "1", "--nome", "Novo"];
        let previa = cli.executar_lupa(&args);
        let apos_previa = requisicoes(trilha);
        let arquivo = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
        let arquivo = arquivo.to_str().unwrap().to_owned();
        args.extend(["--confirmar-previa", &arquivo]);
        let confirmada = cli.executar_lupa(&args);
        let apos_confirmacao = requisicoes(trilha);
        let obtido = cli.executar_lupa(&["--json", "grupo-envio", "obter", "1"]);
        let apos_obter = requisicoes(trilha);
        Medicao {
            previa,
            confirmada,
            obtido,
            contagens: [
                apos_previa - antes_previa,
                apos_confirmacao - apos_previa,
                apos_obter - apos_confirmacao,
            ],
        }
    });
    assert!(
        medicao.previa.status.success(),
        "{:?} {pedidos:?}",
        medicao.previa
    );
    assert!(
        medicao.confirmada.status.success(),
        "{:?} {pedidos:?}",
        medicao.confirmada
    );
    assert!(
        medicao.obtido.status.success(),
        "{:?} {pedidos:?}",
        medicao.obtido
    );
    assert_eq!(json(&medicao.previa)["estado"], "previa");
    assert_eq!(json(&medicao.confirmada)["estado"], "alterado");
    assert_eq!(json(&medicao.obtido)["grupo"]["id"], "1");
    assert_eq!(json(&medicao.obtido)["grupo"]["nome"], "Novo");
    assert_eq!(medicao.contagens, [3, 5, 1], "{pedidos:?}");
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_alterar")
            .count(),
        1,
        "{pedidos:?}"
    );
    assert_eq!(
        estado.catalogo.0[0],
        ("1".into(), "Novo".into(), "\nA  B\n".into())
    );
}

#[test]
fn cli_alterar_membro_substitui_lista_e_reconhece_noop() {
    let ((noop, substituido, obtido), pedidos, estado) =
        bancada::executar_substituicao_membros(|cli, _| {
            let noop = cli.executar_lupa(&[
                "--json",
                "grupo-envio",
                "alterar",
                "1",
                "--membro",
                "X",
                "--membro",
                "Y",
                "--confirmar",
            ]);
            let substituido = cli.executar_lupa(&[
                "--json",
                "grupo-envio",
                "alterar",
                "1",
                "--membro",
                "Y",
                "--confirmar",
            ]);
            let obtido = cli.executar_lupa(&["--json", "grupo-envio", "obter", "1"]);
            (noop, substituido, obtido)
        });
    assert!(noop.status.success(), "{noop:?}");
    assert_eq!(json(&noop)["estado"], "nada_a_fazer");
    assert!(substituido.status.success(), "{substituido:?}");
    assert_eq!(json(&substituido)["estado"], "alterado");
    assert_eq!(
        json(&substituido)["grupo"]["unidades"],
        serde_json::json!([{"id": "1", "nome": "Y - Outra"}])
    );
    assert!(obtido.status.success(), "{obtido:?}");
    assert_eq!(
        json(&obtido)["grupo"]["unidades"],
        serde_json::json!([{"id": "1", "nome": "Y - Outra"}])
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_alterar")
            .count(),
        1,
        "{pedidos:?}"
    );
    assert_eq!(
        estado.catalogo.1,
        [("1".into(), "1".into(), "Y - Outra".into())]
    );
}
