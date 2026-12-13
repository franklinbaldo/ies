use super::super::{CENARIO, Modo, NUP, com_bancada, estado};
use super::item;
use iesei::documentos_simulados::{self, Processo, Tipo};
use iesei::processo_acessos_externos::guardar;
use iesei::processo_acessos_externos::liberacao::{Contato, Oferta, guardar as ofertar};
use serde_json::Value;

fn preparar_com_dois_documentos() -> (rusqlite::Connection, iesei::instalacao::Instalacao) {
    let (mut banco, origem) = estado(Modo::Desconhecida);
    guardar(
        &mut banco,
        &origem,
        CENARIO,
        "10",
        "TESTE",
        &[item("007", "")],
    )
    .unwrap();
    documentos_simulados::registrar_processo(
        &banco,
        &origem,
        CENARIO,
        &Processo {
            id: "10".into(),
            nup: NUP.into(),
            unidade: "TESTE".into(),
        },
    )
    .unwrap();
    documentos_simulados::registrar_tipo(
        &banco,
        &origem,
        CENARIO,
        "10",
        &Tipo {
            id: "291".into(),
            nome: "Despacho".into(),
        },
    )
    .unwrap();
    documentos_simulados::criar(&banco, &origem, CENARIO, "10", "291", "Primeiro").unwrap();
    documentos_simulados::criar(&banco, &origem, CENARIO, "10", "291", "Segundo").unwrap();
    let oferta = Oferta {
        remetente: "unidade@example.test".into(),
        contatos: vec![Contato {
            id: "007".into(),
            nome: "Pessoa Nova".into(),
            email: "nova@example.test".into(),
            participante: "032".into(),
            externo: "080".into(),
        }],
    };
    ofertar(&mut banco, &origem, CENARIO, "10", "TESTE", &oferta).unwrap();
    (banco, origem)
}

fn json(saida: &std::process::Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn cli_libera_acesso_externo_parcial_para_um_e_dois_documentos() {
    let ((previa, confirmada_um, confirmada_dois, lista), eventos) =
        com_bancada(Modo::Desconhecida, preparar_com_dois_documentos, |chamar| {
            let previa = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "15",
                "--motivo",
                "Vista parcial",
                "--documento",
                "1000001",
            ]);
            let confirmada_um = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "15",
                "--motivo",
                "Vista parcial",
                "--documento",
                "1000001",
                "--confirmar",
            ]);
            let confirmada_dois = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "30",
                "--motivo",
                "Dois documentos",
                "--documento",
                "1000001",
                "--documento",
                "1000002",
                "--confirmar",
            ]);
            let lista = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "acessos-externos",
                NUP,
            ]);
            (previa, confirmada_um, confirmada_dois, lista)
        });
    let previa = json(&previa);
    assert_eq!(previa["estado"], "previa");
    assert_eq!(previa["tipo"], "parcial");
    assert_eq!(previa["documentos"], serde_json::json!(["1000001"]));
    assert!(previa["id_acesso_externo"].is_null());

    let confirmada_um = json(&confirmada_um);
    assert_eq!(confirmada_um["estado"], "liberado");
    assert_eq!(confirmada_um["tipo"], "parcial");
    assert_eq!(confirmada_um["documentos"], serde_json::json!(["1000001"]));
    assert!(confirmada_um["id_acesso_externo"].as_str().is_some());

    let confirmada_dois = json(&confirmada_dois);
    assert_eq!(confirmada_dois["estado"], "liberado");
    assert_eq!(confirmada_dois["tipo"], "parcial");
    assert_eq!(
        confirmada_dois["documentos"],
        serde_json::json!(["1000001", "1000002"])
    );

    let lista = json(&lista);
    assert_eq!(lista["total"], 3);
    assert_eq!(lista["itens"][1]["id"], confirmada_um["id_acesso_externo"]);
    assert_eq!(
        lista["itens"][2]["id"],
        confirmada_dois["id_acesso_externo"]
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "GET acesso_externo_protocolo_selecionar")
            .count(),
        3
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|e| e.as_str() == "POST acesso_externo_disponibilizar")
            .count(),
        2
    );
}

#[test]
fn cli_recusa_documento_inexistente_ou_duplicado_sem_post_mutador() {
    let ((ausente, duplicado), eventos) =
        com_bancada(Modo::Desconhecida, preparar_com_dois_documentos, |chamar| {
            let ausente = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "15",
                "--motivo",
                "Doc ausente",
                "--documento",
                "9999999",
                "--confirmar",
            ]);
            let duplicado = chamar(&[
                "--json",
                "--unidade",
                "TESTE",
                "processo",
                "liberar-acesso-externo",
                NUP,
                "--destinatario",
                "Pessoa Nova",
                "--dias",
                "15",
                "--motivo",
                "Doc duplicado",
                "--documento",
                "1000001",
                "--documento",
                "1000001",
                "--confirmar",
            ]);
            (ausente, duplicado)
        });
    assert!(!ausente.status.success());
    assert!(
        String::from_utf8_lossy(&ausente.stderr).contains("DocumentoNaoOferecidoParaAcessoExterno")
    );
    assert!(!duplicado.status.success());
    assert!(String::from_utf8_lossy(&duplicado.stderr).contains("DocumentoDuplicadoNaLiberacao"));
    assert!(
        !eventos
            .iter()
            .any(|e| e == "POST acesso_externo_disponibilizar")
    );
}
