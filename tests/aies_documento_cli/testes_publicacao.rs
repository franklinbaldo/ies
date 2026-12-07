//! O último agendamento é cancelado sem remover a oferta do documento vizinho.
use super::*;
use iesei::publicacao_documento::{self, Publicacao};

#[test]
fn cancelar_publicacao_cli_preserva_documento_e_agendamento_vizinho() {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 1, false);
    let mut vizinho = documento_versoes::ler(&banco, &instalacao, CENARIO, "42")
        .unwrap()
        .unwrap();
    vizinho.id_documento = "43".into();
    vizinho.numero = "0011520".into();
    documento_versoes::guardar(&mut banco, CENARIO, &vizinho).unwrap();
    for (documento, numero, id) in [("42", DOC, "007"), ("43", "0011520", "7")] {
        publicacao_documento::registrar(
            &banco,
            &instalacao,
            CENARIO,
            "7",
            documento,
            &Publicacao {
                numero: numero.into(),
                agendamento: Some(id.into()),
                tipo: "Despacho".into(),
                veiculo: "Boletim sintético".into(),
                data: "31/12/2026".into(),
                motivo: "Publicação".into(),
                resumo: "Ensaio sintético".into(),
            },
        )
        .unwrap();
    }

    let ler = |documento| {
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", documento)
            .unwrap()
            .unwrap()
            .agendamento
    };
    let mut args = vec![
        "--json",
        "documento",
        "cancelar-publicacao",
        DOC,
        "--publicacao",
        "007",
    ];
    let previa = executar(&pasta, &args, 5);
    assert!(!json(&previa)["cancelado"].as_bool().unwrap());
    assert_eq!(ler("42").as_deref(), Some("007"));
    assert_eq!(ler("43").as_deref(), Some("7"));
    args.push("--confirmar");
    let confirmado = executar(&pasta, &args, 10);
    let efeito = json(&confirmado);
    assert_eq!(efeito["cancelado"], true);
    assert_eq!(efeito["publicacao"], "007");
    assert_eq!(efeito["numero"], DOC);
    assert_eq!(ler("42"), None);
    assert_eq!(ler("43").as_deref(), Some("7"));
    assert!(
        documento_versoes::ler(&banco, &instalacao, CENARIO, "42")
            .unwrap()
            .is_some()
    );
}
