use super::{bancada, json};
use std::process::Output;
use std::sync::Mutex;

struct Etapa {
    saida: Output,
    requisicoes: usize,
    autocomplete: usize,
}

fn eventos(trilha: &Mutex<Vec<String>>) -> Vec<String> {
    trilha.lock().unwrap().clone()
}

fn etapa(saida: Output, eventos: &[String]) -> Etapa {
    Etapa {
        saida,
        requisicoes: eventos
            .iter()
            .filter(|e| e.starts_with("GET ") || e.starts_with("POST "))
            .count(),
        autocomplete: eventos
            .iter()
            .filter(|e| e.as_str() == "POST unidade_auto_completar_envio_processo")
            .count(),
    }
}

struct Medicao {
    previa: Etapa,
    confirmacao: Etapa,
}

#[test]
fn alterar_membro_repetido_mede_autocomplete_nas_duas_etapas() {
    let (medicao, pedidos, estado) = bancada::executar_alteracao(|cli, trilha| {
        let mut args = vec![
            "--json",
            "grupo-envio",
            "alterar",
            "1",
            "--nome",
            "Novo",
            "--adicionar",
            "X",
            "--adicionar",
            "X",
        ];
        let antes_previa = eventos(trilha).len();
        let previa = cli.executar_lupa(&args);
        let apos_previa = eventos(trilha);
        let caminho = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
        let caminho = caminho.to_str().unwrap().to_owned();
        args.extend(["--confirmar-previa", &caminho]);
        let confirmado = cli.executar_lupa(&args);
        let apos_confirmacao = eventos(trilha);
        Medicao {
            previa: etapa(previa, &apos_previa[antes_previa..]),
            confirmacao: etapa(confirmado, &apos_confirmacao[apos_previa.len()..]),
        }
    });
    assert!(
        medicao.previa.saida.status.success(),
        "{:?} {pedidos:?}",
        medicao.previa.saida
    );
    assert!(
        medicao.confirmacao.saida.status.success(),
        "{:?} {pedidos:?}",
        medicao.confirmacao.saida
    );
    assert_eq!(json(&medicao.previa.saida)["estado"], "previa");
    assert_eq!(json(&medicao.confirmacao.saida)["estado"], "alterado");
    assert_eq!(json(&medicao.confirmacao.saida)["grupo"]["id"], "1");
    assert_eq!(json(&medicao.confirmacao.saida)["grupo"]["nome"], "Novo");
    assert_eq!(
        json(&medicao.confirmacao.saida)["grupo"]["unidades"],
        json(&medicao.previa.saida)["plano"]["depois"]["unidades"]
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_alterar")
            .count(),
        1,
        "{pedidos:?}"
    );
    assert_eq!(estado.catalogo.0[0].0, "1");
    assert_eq!(estado.catalogo.0[0].1, "Novo");
    eprintln!(
        "alterar com termo repetido: previa {} req / {} autocomplete POST; confirmacao {} req / {} autocomplete POST; mutadores {}",
        medicao.previa.requisicoes,
        medicao.previa.autocomplete,
        medicao.confirmacao.requisicoes,
        medicao.confirmacao.autocomplete,
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_alterar")
            .count(),
    );
}
