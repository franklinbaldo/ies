use super::{CENARIO, Modo, NUP, com_bancada, estado};
use iesei::comentarios::{self, Observacao, Visao};
use iesei::documentos_simulados::{self, Processo, Tipo};
use rusqlite::Connection;
use serde_json::Value;

const DOCUMENTO: &str = "1000001";
const TEXTO: &str = "Comentário medido na bancada";
const ABRIR: &[&str] = &["--json", "documento", "--processo", NUP];

fn preparar() -> (Connection, iesei::instalacao::Instalacao) {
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
    comentarios::guardar(
        &mut banco,
        &origem,
        CENARIO,
        "10",
        &Observacao {
            visao: Visao::Todos,
            total_declarado: 0,
            itens: vec![],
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
    serde_json::from_slice(&saida.stdout).unwrap()
}

fn preparar_com_conteudo() -> (Connection, iesei::instalacao::Instalacao) {
    use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
    use std::num::NonZeroU32;

    let (mut banco, origem) = preparar();
    let documentos = documentos_simulados::documentos(&banco, &origem, CENARIO, "10").unwrap();
    let [documento] = documentos.as_slice() else {
        panic!("esperado um documento da bancada");
    };
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: origem.clone(),
            id_documento: documento.id.to_string(),
            id_procedimento: "10".into(),
            numero_processo: NUP.into(),
            numero: documento.numero_sei.clone(),
            tipo: documento.tipo.clone(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::new(1).unwrap(),
                usuario: "Operador".into(),
                unidade: "TESTE".into(),
                modificacao: "10/11/2026".into(),
                html_corpo: "<p>Conteúdo de teste</p>".into(),
            }],
        },
    )
    .unwrap();
    (banco, origem)
}

fn fluxo_indexado() -> ((Value, Value), Vec<String>) {
    com_bancada(Modo::Completa, preparar, |chamar| {
        assert!(
            chamar(&[ABRIR, &["comentarios", DOCUMENTO]].concat())
                .status
                .success()
        );
        let comentario = [ABRIR, &["comentar", DOCUMENTO, "--texto", TEXTO]].concat();
        let previa = chamar(&comentario);
        let confirmado = chamar(&[comentario.as_slice(), &["--confirmar"]].concat());
        (json(&previa), json(&confirmado))
    })
}

fn fluxo_sem_indice() -> ((Value, Value), Vec<String>) {
    com_bancada(Modo::Desconhecida, preparar, |chamar| {
        let comentario = [ABRIR, &["comentar", DOCUMENTO, "--texto", TEXTO]].concat();
        let previa = chamar(&comentario);
        let confirmado = chamar(&[comentario.as_slice(), &["--confirmar"]].concat());
        (json(&previa), json(&confirmado))
    })
}

#[test]
fn ler_documento_e_comentar_reusa_oferta_sem_pular_releitura() {
    for unidade in [None, Some("TESTE")] {
        let ((leitura, confirmacao, relido), eventos) =
            com_bancada(Modo::Completa, preparar_com_conteudo, |chamar| {
                let leitura = json(&chamar(&[ABRIR, &[DOCUMENTO, "__indice"]].concat()));
                let mut args = [
                    ABRIR,
                    &[
                        "comentar",
                        DOCUMENTO,
                        "--texto",
                        TEXTO,
                        "--confirmar",
                        "__indice",
                    ],
                ]
                .concat();
                if let Some(unidade) = unidade {
                    args.extend(["--unidade", unidade]);
                }
                let confirmacao = json(&chamar(&args));
                let relido = json(&chamar(
                    &[ABRIR, &["comentarios", DOCUMENTO, "__indice"]].concat(),
                ));
                (leitura, confirmacao, relido)
            });
        let leituras = leitura["requisicoes"].as_u64().unwrap() as usize;
        assert_eq!(leituras, 4, "{eventos:?}");
        assert_eq!(
            confirmacao["requisicoes"],
            5 + usize::from(unidade.is_some()),
            "{eventos:?}"
        );
        assert_eq!(confirmacao["confirmado"], true);
        assert_eq!(relido["total"], 1);
        assert_eq!(relido["comentarios"][0]["texto"], TEXTO);
        assert_eq!(relido["comentarios"][0]["id"], confirmacao["id_comentario"]);
        let trilha = [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "POST comentario_cadastrar",
            "GET comentario_listar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
        ];
        assert_eq!(
            eventos[leituras..],
            trilha[usize::from(unidade.is_none())..]
        );
        eprintln!(
            "unidade={unidade:?}; leitura={leituras}; confirmação={}; consulta={}; HTTP {eventos:?}",
            confirmacao["requisicoes"], relido["requisicoes"]
        );
    }
}

#[test]
fn arvore_indexada_reduz_comentario_documental_sem_pular_releitura() {
    let ((previa_indexada, confirmado_indexado), eventos_indexados) = fluxo_indexado();
    let ((previa_sem_indice, confirmado_sem_indice), eventos_sem_indice) = fluxo_sem_indice();
    for campo in [
        "numero",
        "id_documento",
        "id_procedimento",
        "texto",
        "confirmado",
    ] {
        assert_eq!(previa_indexada[campo], previa_sem_indice[campo]);
        assert_eq!(confirmado_indexado[campo], confirmado_sem_indice[campo]);
    }
    assert_eq!(previa_indexada["confirmado"], false);
    assert_eq!(confirmado_indexado["confirmado"], true);
    assert_eq!(
        confirmado_indexado["id_comentario"],
        confirmado_sem_indice["id_comentario"]
    );
    eprintln!(
        "trilhas arvore_indexada: com índice={eventos_indexados:?}; sem índice={eventos_sem_indice:?}"
    );
    assert_eq!(previa_indexada["requisicoes"], 2);
    assert_eq!(confirmado_indexado["requisicoes"], 4);
    assert_eq!(previa_sem_indice["requisicoes"], 5);
    assert_eq!(confirmado_sem_indice["requisicoes"], 7);
    assert_eq!(
        eventos_indexados,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "POST comentario_cadastrar",
            "GET comentario_listar",
        ]
    );
    assert_eq!(
        eventos_sem_indice,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET comentario_listar",
            "GET comentario_cadastrar",
            "POST comentario_cadastrar",
            "GET comentario_listar",
        ]
    );
    assert_eq!(
        eventos_indexados
            .iter()
            .filter(|evento| evento.starts_with("POST "))
            .count(),
        1
    );
    let pos_post = eventos_indexados
        .iter()
        .position(|evento| *evento == "POST comentario_cadastrar")
        .unwrap();
    assert_eq!(eventos_indexados[pos_post + 1], "GET comentario_listar");
}

#[test]
fn busca_exata_reduz_previa_e_confirmacao_de_comentario() {
    let [
        [sem_busca, sem_previa, sem_confirmacao],
        [busca, previa, confirmacao],
    ] = ["__sem_indice", "__indice"].map(|indice| {
        let ([busca, previa, confirmacao], eventos) =
            com_bancada(Modo::Desconhecida, preparar, |chamar| {
                let busca = json(&chamar(&[
                    "--json",
                    "documento",
                    "buscar",
                    DOCUMENTO,
                    indice,
                ]));
                let args = [
                    "--json",
                    "documento",
                    "comentar",
                    DOCUMENTO,
                    "--texto",
                    TEXTO,
                    indice,
                ];
                let previa = json(&chamar(&args));
                let confirmacao = json(&chamar(&[args.as_slice(), &["--confirmar"]].concat()));
                [busca, previa, confirmacao]
            });

        let [busca_n, previa_n, confirmacao_n] =
            [&busca, &previa, &confirmacao].map(|saida| saida["requisicoes"].as_u64().unwrap());
        eprintln!("{indice}: {busca_n} + {previa_n} + {confirmacao_n}; {eventos:?}");
        assert_eq!(eventos.len() as u64, busca_n + previa_n + confirmacao_n);
        assert_eq!(
            &eventos[..3],
            [
                "GET procedimento_controlar",
                "GET protocolo_pesquisar",
                "POST protocolo_pesquisar",
            ]
        );
        assert_eq!(
            eventos
                .iter()
                .filter(|evento| *evento == "POST comentario_cadastrar")
                .count(),
            1
        );
        assert_eq!(
            &eventos[eventos.len() - 2..],
            ["POST comentario_cadastrar", "GET comentario_listar"],
        );
        [busca, previa, confirmacao]
    });

    assert_eq!(busca, sem_busca);
    assert_eq!(busca["resultado"], "documento_unico");
    assert_eq!(busca["processo"]["id"], "10");
    assert_eq!(busca["requisicoes"], 3);
    assert_eq!(previa["requisicoes"], 4);
    assert_eq!(confirmacao["requisicoes"], 5);
    assert_eq!(sem_previa["requisicoes"], 6);
    assert_eq!(sem_confirmacao["requisicoes"], 8);
    assert_eq!(previa["confirmado"], false);
    assert_eq!(confirmacao["confirmado"], true);
    for campo in [
        "numero",
        "id_documento",
        "id_procedimento",
        "texto",
        "confirmado",
        "id_comentario",
    ] {
        assert_eq!(previa[campo], sem_previa[campo]);
        assert_eq!(confirmacao[campo], sem_confirmacao[campo]);
    }
}

fn cadeia_lista_comentario(sem_indice: bool, unidade: bool) -> ([Value; 3], Vec<String>) {
    let modo = if sem_indice {
        Modo::Desconhecida
    } else {
        Modo::Completa
    };
    let (etapas, eventos) = com_bancada(modo, preparar, |chamar| {
        let prefixo = if unidade {
            vec![
                "--json",
                "--unidade",
                "TESTE",
                "documento",
                "--processo",
                NUP,
            ]
        } else {
            ABRIR.to_vec()
        };
        let prefixo = prefixo.as_slice();
        let sinal_indice = if sem_indice {
            "__sem_indice"
        } else {
            "__indice"
        };
        let mut listar = [prefixo, &["comentarios", DOCUMENTO, sinal_indice]].concat();
        let inicial = json(&chamar(&listar));
        listar.pop();
        let mut comentar = [
            prefixo,
            &["comentar", DOCUMENTO, "--texto", TEXTO, sinal_indice],
        ]
        .concat();
        let previa = json(&chamar(&comentar));
        comentar.pop();
        let confirmacao = json(&chamar(&[comentar.as_slice(), &["--confirmar"]].concat()));
        [inicial, previa, confirmacao]
    });
    (etapas, eventos)
}

#[test]
fn listar_comentarios_prepara_previa_e_confirmacao_com_indice() {
    let (indexado, eventos_indexados) = cadeia_lista_comentario(false, false);
    let (sem_indice, eventos_sem_indice) = cadeia_lista_comentario(true, false);
    for etapa in 0..3 {
        for campo in ["numero", "id_documento", "processo", "total"] {
            assert_eq!(indexado[etapa][campo], sem_indice[etapa][campo]);
        }
    }
    assert_eq!(indexado[0]["total"], 0);
    assert_eq!(indexado[1]["confirmado"], false);
    assert_eq!(indexado[2]["confirmado"], true);
    assert_eq!(indexado[2]["id_comentario"], sem_indice[2]["id_comentario"]);
    let contagens = [&indexado, &sem_indice].map(|etapas| {
        [
            etapas[0]["requisicoes"].as_u64().unwrap(),
            etapas[1]["requisicoes"].as_u64().unwrap(),
            etapas[2]["requisicoes"].as_u64().unwrap(),
        ]
    });
    assert_eq!(contagens[0], [5, 2, 4]);
    assert_eq!(contagens[1], [5, 5, 7]);
    eprintln!(
        "A/B documento comentarios→comentar: índice {}+{}+{}; sem índice {}+{}+{}; eventos com índice={eventos_indexados:?}; sem índice={eventos_sem_indice:?}",
        contagens[0][0],
        contagens[0][1],
        contagens[0][2],
        contagens[1][0],
        contagens[1][1],
        contagens[1][2]
    );
    assert_eq!(
        eventos_indexados
            .iter()
            .filter(|evento| evento.as_str() == "POST comentario_cadastrar")
            .count(),
        1
    );
    let pos_post = eventos_indexados
        .iter()
        .position(|evento| evento == "POST comentario_cadastrar")
        .unwrap();
    assert_eq!(eventos_indexados[pos_post + 1], "GET comentario_listar");
    assert_eq!(
        eventos_indexados.len() as u64,
        contagens[0].iter().sum::<u64>()
    );
    assert_eq!(
        eventos_sem_indice.len() as u64,
        contagens[1].iter().sum::<u64>()
    );
}

#[test]
fn unidade_explicita_reusa_a_lista_antes_de_comentar() {
    let (etapas, eventos) = cadeia_lista_comentario(false, true);
    let inicial = etapas[0]["requisicoes"].as_u64().unwrap() as usize;
    let previa = etapas[1]["requisicoes"].as_u64().unwrap() as usize;
    let confirmacao = etapas[2]["requisicoes"].as_u64().unwrap() as usize;
    assert_eq!([inicial, previa, confirmacao], [5, 2, 4], "{eventos:?}");
    assert_eq!(eventos.len(), inicial + previa + confirmacao);
    assert_eq!(
        &eventos[eventos.len() - 2..],
        ["POST comentario_cadastrar", "GET comentario_listar"]
    );
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.starts_with("POST "))
            .count(),
        1
    );
    let trilha_previa = &eventos[inicial..inicial + previa];
    assert_eq!(
        trilha_previa,
        ["GET comentario_listar", "GET comentario_cadastrar"],
        "{eventos:?}"
    );
    assert_eq!(etapas[1]["confirmado"], false);
    assert_eq!(etapas[2]["confirmado"], true);
}

#[test]
fn oferta_recusada_reabre_arvore_e_mantem_previa() {
    let (etapas, eventos) = com_bancada(Modo::Completa, preparar, |chamar| {
        let listar = [ABRIR, &["comentarios", DOCUMENTO]].concat();
        let inicial = json(&chamar(&listar));
        let args = [
            ABRIR,
            &["comentar", DOCUMENTO, "--texto", TEXTO, "__recusar_oferta"],
        ]
        .concat();
        vec![inicial, json(&chamar(&args))]
    });
    assert_eq!(etapas[0]["total"], 0);
    assert_eq!(etapas[1]["confirmado"], false);
    assert!(
        eventos
            .iter()
            .any(|evento| evento == "GET comentario_listar 404")
    );
    let recusada = eventos
        .iter()
        .position(|evento| evento == "GET comentario_listar 404")
        .unwrap();
    assert!(eventos[recusada + 1..].contains(&"GET procedimento_visualizar".to_owned()));
    assert_eq!(
        eventos
            .iter()
            .filter(|evento| evento.as_str() == "POST comentario_cadastrar")
            .count(),
        0
    );
}
