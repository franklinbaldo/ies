//! Comentário documental com uma fotografia completa e documentos vizinhos.
use super::{CENARIO, Modo, NUP, com_bancada, estado};
use iesei::comentarios::{self, Comentario, Observacao, Visao};
use iesei::documentos_simulados::{self, Processo, Tipo};
use serde_json::Value;
use std::process::Output;

const PRIMARIO: &str = "1000001";
const VIZINHO: &str = "1000002";
const TEXTO: &str = "Comentário do primeiro documento: ã & +";

#[test]
fn cli_comenta_no_documento_e_rele_a_mesma_relacao() {
    let ((), eventos) = com_bancada(
        Modo::Desconhecida,
        || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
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
            for (numero, descricao) in [(PRIMARIO, "alvo"), (VIZINHO, "vizinho")] {
                let doc =
                    documentos_simulados::criar(&banco, &origem, CENARIO, "10", "7", descricao)
                        .unwrap();
                assert_eq!(doc.numero_sei, numero);
            }
            comentarios::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                &Observacao {
                    visao: Visao::Todos,
                    total_declarado: 1,
                    itens: vec![Comentario {
                        id: "42".into(),
                        data_hora: "10/11/2026 08:00".into(),
                        unidade: "TESTE".into(),
                        usuario: "operador".into(),
                        texto: "Comentário em outro documento".into(),
                        protocolo: Some(VIZINHO.into()),
                        tipo: Some("Despacho".into()),
                    }],
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let prefixo: &[&str] = &["--json", "documento", "--processo", NUP];
            let executar = |sufixo: &[&str]| {
                let saida = chamar(&[prefixo, sufixo].concat());
                assert!(
                    saida.status.success(),
                    "{}",
                    String::from_utf8_lossy(&saida.stderr)
                );
                serde_json::from_slice::<Value>(&saida.stdout).unwrap()
            };
            let texto = &["comentar", PRIMARIO, "--texto", TEXTO];
            let previa = executar(texto);
            assert_eq!(previa["confirmado"], false);
            assert!(previa["id_comentario"].is_null());
            assert_eq!(executar(&["comentarios", PRIMARIO])["total"], 0);
            let vizinho = executar(&["comentarios", VIZINHO]);

            let confirmado = executar(&[texto.as_slice(), &["--confirmar"]].concat());
            assert_eq!(confirmado["confirmado"], true);
            let comentarios = executar(&["comentarios", PRIMARIO]);
            assert_eq!(comentarios["total"], 1);
            assert_eq!(
                comentarios["comentarios"][0]["id"],
                confirmado["id_comentario"]
            );
            assert_eq!(comentarios["comentarios"][0]["texto"], TEXTO);
            assert_eq!(
                executar(&["comentarios", VIZINHO])["comentarios"],
                vizinho["comentarios"]
            );
            let segundo = executar(&[
                "comentar",
                PRIMARIO,
                "--texto",
                "Outro comentário",
                "--confirmar",
            ]);
            assert_eq!(segundo["confirmado"], true);
            let relidos = executar(&["comentarios", PRIMARIO]);
            assert_eq!(relidos["total"], 2);
            assert_eq!(relidos["comentarios"][0], comentarios["comentarios"][0]);
        },
    );
    let posts = eventos
        .iter()
        .enumerate()
        .filter(|(_, evento)| evento.starts_with("POST "))
        .collect::<Vec<_>>();
    assert_eq!(posts.len(), 2, "{eventos:?}");
    for (posicao, post) in posts {
        assert_eq!(post, "POST comentario_cadastrar");
        assert_eq!(eventos[posicao + 1], "GET comentario_listar");
    }
}

#[test]
fn cli_le_comentarios_documentais_com_arvore_guardada_sem_perder_identidade() {
    for lista_vazia in [false, true] {
        medir_comentarios_documentais(lista_vazia);
    }
}

fn medir_comentarios_documentais(lista_vazia: bool) {
    let ((frio, quente, sem_indice, direto), eventos) = com_bancada(
        Modo::Desconhecida,
        move || {
            let (mut banco, origem) = estado(Modo::Desconhecida);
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
            documentos_simulados::criar(&banco, &origem, CENARIO, "10", "7", "alvo").unwrap();
            let itens = if lista_vazia {
                vec![]
            } else {
                vec![Comentario {
                    id: "42".into(),
                    data_hora: "10/11/2026 08:00".into(),
                    unidade: "TESTE".into(),
                    usuario: "operador".into(),
                    texto: "Comentário em documento alvo".into(),
                    protocolo: Some(PRIMARIO.into()),
                    tipo: Some("Despacho".into()),
                }]
            };
            comentarios::guardar(
                &mut banco,
                &origem,
                CENARIO,
                "10",
                &Observacao {
                    visao: Visao::Todos,
                    total_declarado: itens.len(),
                    itens,
                },
            )
            .unwrap();
            (banco, origem)
        },
        |chamar| {
            let args = [
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                "--processo",
                NUP,
                "comentarios",
                PRIMARIO,
            ];
            let mut frio = args.to_vec();
            frio.push("__indice");
            let mut sem_indice = args.to_vec();
            sem_indice.push("__sem_indice");
            let direto = [&args[..1], &args[3..], &["__indice"]].concat();
            let ler = |saida: Output| {
                assert!(
                    saida.status.success(),
                    "{}",
                    String::from_utf8_lossy(&saida.stderr)
                );
                serde_json::from_slice::<Value>(&saida.stdout).unwrap()
            };
            let leituras = (
                ler(chamar(&frio)),
                ler(chamar(&frio)),
                ler(chamar(&sem_indice)),
                ler(chamar(&direto)),
            );
            frio[2] = "OUTRA";
            assert!(!chamar(&frio).status.success());
            leituras
        },
    );
    for campo in ["numero", "id_documento", "processo", "total", "comentarios"] {
        assert_eq!(frio[campo], quente[campo], "resultado quente {campo}");
        assert_eq!(frio[campo], direto[campo], "resultado direto {campo}");
        assert_eq!(
            frio[campo], sem_indice[campo],
            "resultado sem índice {campo}"
        );
    }
    let extra = u64::from(lista_vazia);
    assert_eq!(frio["total"], 1 - extra);
    assert_eq!(frio["requisicoes"], 4 + extra, "{eventos:?}");
    assert_eq!(quente["requisicoes"], 1 + extra, "{eventos:?}");
    assert_eq!(sem_indice["requisicoes"], 4 + extra, "{eventos:?}");
    assert_eq!(direto["requisicoes"], 1 + extra, "{eventos:?}");
    let normal = [
        "GET procedimento_controlar",
        "GET procedimento_trabalhar",
        "GET procedimento_visualizar",
        "GET comentario_listar",
    ];
    let direto = ["GET comentario_listar"];
    let esperado = [
        normal.as_slice(),
        direto.as_slice(),
        normal.as_slice(),
        direto.as_slice(),
    ]
    .into_iter()
    .flat_map(|pedidos| {
        pedidos
            .iter()
            .copied()
            .chain(lista_vazia.then_some("GET comentario_cadastrar"))
    })
    .collect::<Vec<_>>();
    let (consultas, unidade_divergente) = eventos.split_at(esperado.len());
    assert_eq!(consultas, esperado);
    assert!(!unidade_divergente.is_empty(), "{eventos:?}");
    assert!(
        unidade_divergente
            .iter()
            .all(|evento| !evento.contains("comentario_")),
        "{eventos:?}"
    );
}
