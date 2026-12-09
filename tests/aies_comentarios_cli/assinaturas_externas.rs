//! A CLI lê e confirma a liberação no mesmo documento via HTTP real da bancada.
use super::{CENARIO, Modo, NUP, com_bancada, estado, falha};
use iesei::assinaturas_externas::{self, Escopo, Oferta, Usuario};
use iesei::documentos_simulados::{self, Processo, Tipo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use serde_json::Value;

#[path = "assinaturas_externas/cancelamento.rs"]
mod cancelamento;
#[path = "assinaturas_externas/cancelamento_indexado.rs"]
mod cancelamento_indexado;

#[path = "assinaturas_externas/liberacao_reuso.rs"]
mod liberacao_reuso;

pub(super) const DOCUMENTO: &str = "1000001";
pub(super) const ID_DOCUMENTO: &str = "1";
pub(super) const USUARIO: &str = "assinatura@example.invalid";

pub(super) fn estado_assinatura() -> (Connection, Instalacao) {
    let (banco, origem) = estado(Modo::Desconhecida);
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
            id: "7".into(),
            nome: "Despacho".into(),
        },
    )
    .unwrap();
    for descricao in ["alvo", "vizinho"] {
        let documento =
            documentos_simulados::criar(&banco, &origem, CENARIO, "10", "7", descricao).unwrap();
        if descricao == "alvo" {
            assert_eq!(documento.numero_sei, DOCUMENTO);
            assert_eq!(documento.id.to_string(), ID_DOCUMENTO);
        }
    }
    let escopo = Escopo {
        instalacao: &origem,
        cenario: CENARIO,
        processo: "10",
        documento: ID_DOCUMENTO,
        unidade: "TESTE",
    };
    assinaturas_externas::semear(
        &banco,
        &escopo,
        &Oferta {
            remetente: "Unidade TESTE <unidade@example.invalid>".into(),
            usuarios: vec![Usuario {
                id: "9".into(),
                nome: "Pessoa & Assinatura".into(),
                email: USUARIO.into(),
            }],
        },
    )
    .unwrap();
    (banco, origem)
}

fn json(saida: &std::process::Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(!String::from_utf8_lossy(&saida.stdout).contains("sintetica"));
    serde_json::from_slice(&saida.stdout).unwrap()
}

#[test]
fn cli_libera_assinatura_externa_e_rele_apenas_o_documento_ofertado() {
    let ((), eventos) = com_bancada(Modo::Desconhecida, estado_assinatura, |chamar| {
        let mut args = vec![
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "--processo",
            NUP,
            "liberar-assinatura-externa",
            DOCUMENTO,
            "--usuario",
            USUARIO,
            "--dias",
            "15",
        ];
        let previa = json(&chamar(&args));
        assert_eq!(previa["estado"], "previa");
        assert!(previa["id_liberacao"].is_null());
        let vizinho = chamar(&[
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "--processo",
            NUP,
            "liberar-assinatura-externa",
            "1000002",
            "--usuario",
            USUARIO,
            "--dias",
            "15",
        ]);
        falha(&vizinho, "AssinaturasExternasNaoOferecidas");
        args.push("--confirmar");
        let confirmada = json(&chamar(&args));
        assert_eq!(confirmada["estado"], "liberado");
        assert_eq!(confirmada["id_liberacao"], "1");
        assert_eq!(confirmada["dias"], 15);
        let lista = json(&chamar(&[
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "--processo",
            NUP,
            "assinaturas-externas",
            DOCUMENTO,
        ]));
        assert_eq!(lista["total"], 1);
        assert_eq!(lista["liberacoes"][0]["usuario"], USUARIO);
        assert_eq!(lista["liberacoes"][0]["cancelamento"], "");
    });
    let fluxos: Vec<_> = eventos
        .iter()
        .map(String::as_str)
        .filter(|evento| {
            matches!(
                *evento,
                "GET assinatura_externa_gerenciar"
                    | "POST usuario_externo_auto_completar"
                    | "POST assinatura_externa_liberar"
            )
        })
        .collect();
    assert_eq!(
        fluxos,
        [
            "GET assinatura_externa_gerenciar",
            "POST usuario_externo_auto_completar",
            "GET assinatura_externa_gerenciar",
            "POST usuario_externo_auto_completar",
            "POST assinatura_externa_liberar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_gerenciar",
        ]
    );
}
