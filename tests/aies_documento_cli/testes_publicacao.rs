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

#[test]
fn agendar_publicacao_cli_confere_nova_linha_e_preserva_sequencia_apos_cancelar() {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 1, false);
    publicacao_documento::registrar(
        &banco,
        &instalacao,
        CENARIO,
        "7",
        "42",
        &Publicacao {
            numero: DOC.into(),
            agendamento: None,
            tipo: "Despacho".into(),
            veiculo: "Boletim sintético".into(),
            data: "31/12/2026".into(),
            motivo: "Publicação".into(),
            resumo: String::new(),
        },
    )
    .unwrap();
    let ler = || {
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", "42")
            .unwrap()
            .unwrap()
    };
    let mut args = vec![
        "--json",
        "documento",
        "agendar-publicacao",
        DOC,
        "--data",
        "2027-01-02",
        "--resumo",
        "Resumo & publicação",
    ];
    let previa = executar(&pasta, &args, 5);
    let proposta = json(&previa);
    assert_eq!(proposta["agendado"], false);
    assert_eq!(proposta["resumo"], "Resumo & publicação");
    assert!(ler().agendamento.is_none());
    args.push("--confirmar");
    let confirmado = executar(&pasta, &args, 11);
    let efeito = json(&confirmado);
    assert_eq!(efeito["agendado"], true);
    assert_eq!(efeito["data"], "02/01/2027");
    assert_eq!(efeito["veiculo"], "Boletim sintético");
    let item = ler();
    assert_eq!(item.resumo, "Resumo & publicação");
    let id = item.agendamento.unwrap();
    let cancelado = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "cancelar-publicacao",
            DOC,
            "--publicacao",
            &id,
            "--confirmar",
        ],
        10,
    );
    assert_eq!(json(&cancelado)["cancelado"], true);
    assert!(ler().agendamento.is_none());
    let novamente = executar(&pasta, &args, 11);
    assert_eq!(json(&novamente)["agendado"], true);
    assert!(ler().agendamento.is_some_and(|novo| novo != id));
}
