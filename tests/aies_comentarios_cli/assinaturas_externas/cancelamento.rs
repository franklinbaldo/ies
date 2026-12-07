use super::super::{CENARIO, Modo, NUP, com_bancada, falha};
use super::{DOCUMENTO, ID_DOCUMENTO, estado_assinatura, json};
use iesei::assinaturas_externas::{self, Escopo};

#[test]
fn cli_cancela_uma_liberacao_de_assinatura_externa_e_preserva_a_outra() {
    let ((), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (banco, origem) = estado_assinatura();
            let escopo = Escopo {
                instalacao: &origem,
                cenario: CENARIO,
                processo: "10",
                documento: ID_DOCUMENTO,
                unidade: "TESTE",
            };
            let oferta = assinaturas_externas::oferta(&banco, &escopo)
                .unwrap()
                .unwrap();
            let usuario = &oferta.usuarios.first().unwrap().id;
            for dias in [14, 21] {
                assert!(
                    assinaturas_externas::liberar(&banco, &escopo, usuario, dias)
                        .unwrap()
                        .is_some()
                );
            }
            (banco, origem)
        },
        |chamar| {
            let prefixo: &[&str] = &[
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                "--processo",
                NUP,
            ];
            let executar = |sufixo: &[&str]| chamar(&[prefixo, sufixo].concat());
            let listar = || json(&executar(&["assinaturas-externas", DOCUMENTO]));
            let original = listar();
            let liberacoes = original["liberacoes"].as_array().unwrap();
            let [alvo, vizinha] = liberacoes.as_slice() else {
                panic!("duas liberações iniciais")
            };
            let id = alvo["id"].as_str().unwrap();
            assert_eq!(alvo["cancelamento"], "");
            assert_ne!(alvo["id"], vizinha["id"]);

            let mut cancelar = vec![
                "cancelar-assinatura-externa",
                DOCUMENTO,
                "--acesso",
                id,
                "--motivo",
                "Correção de ensaio",
            ];
            let previa = json(&executar(&cancelar));
            assert_eq!(previa["estado"], "previa");
            assert!(previa["cancelada_em"].is_null());
            assert_eq!(listar()["liberacoes"], original["liberacoes"]);

            cancelar.push("--confirmar");
            let resultado = json(&executar(&cancelar));
            assert_eq!(resultado["estado"], "cancelado");
            assert_eq!(resultado["id_acesso_externo"], id);
            assert!(
                resultado["cancelada_em"]
                    .as_str()
                    .is_some_and(|data| !data.is_empty())
            );
            let relida = listar();
            let mut esperado = alvo.clone();
            esperado["cancelamento"] = resultado["cancelada_em"].clone();
            assert_eq!(relida["liberacoes"], serde_json::json!([esperado, vizinha]));
            falha(
                &executar(&cancelar),
                "LiberacaoDeAssinaturaExternaJaCancelada",
            );
        },
    );
    let posts: Vec<_> = eventos
        .iter()
        .enumerate()
        .filter(|(_, evento)| evento.starts_with("POST "))
        .collect();
    let [(posicao, post)] = posts.as_slice() else {
        panic!("esperado um POST: {eventos:?}")
    };
    assert_eq!(*post, "POST assinatura_externa_cancelar");
    assert_eq!(eventos[*posicao + 1], "GET assinatura_externa_gerenciar");
}
