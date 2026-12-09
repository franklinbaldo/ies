//! CLI real e uma sessão HTTPS sintética para a exclusão observada no PEN1.
use super::{CENARIO, envio, executar_em_bancada, executar_em_bancada_com_interferencia};
use iesei::{
    documentos_simulados::{self, Tipo},
    instalacao::Instalacao,
    processo_excluido,
    processos::{self, ProcessoSimulado},
};
use rusqlite::Connection;
use serde_json::Value;

const NUP: &str = envio::NUP;
const VIZINHO: &str = "00001.000002/2026-02";

fn preparar() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = envio::preparar();
    processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &ProcessoSimulado {
            id: "11".into(),
            numero: VIZINHO.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    documentos_simulados::registrar_tipo(
        &banco,
        &instalacao,
        CENARIO,
        "11",
        &Tipo {
            id: "291".into(),
            nome: "Despacho".into(),
        },
    )
    .unwrap();
    documentos_simulados::criar(&banco, &instalacao, CENARIO, "11", "291", "Vizinho").unwrap();
    (banco, instalacao)
}

#[derive(Debug, PartialEq, Eq)]
struct Estado {
    alvo: Option<ProcessoSimulado>,
    vizinho: Option<ProcessoSimulado>,
    excluido: bool,
    quantidade_documentos: usize,
}

fn observar(banco: &Connection, instalacao: &Instalacao) -> Estado {
    Estado {
        alvo: processos::ler(banco, instalacao, CENARIO, "10").unwrap(),
        vizinho: processos::ler(banco, instalacao, CENARIO, "11").unwrap(),
        excluido: processo_excluido::confirma_nup(banco, instalacao, CENARIO, NUP, "TESTE")
            .unwrap(),
        quantidade_documentos: documentos_simulados::documentos(banco, instalacao, CENARIO, "11")
            .unwrap()
            .len(),
    }
}

#[test]
fn exclusao_previa_preserva_o_processo_e_recusa_documento_existente() {
    for (nup, confirmar, sucesso) in [(NUP, false, true), (VIZINHO, true, false)] {
        let mut args = vec!["--json", "processo", "excluir", nup];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, antes, depois) =
            executar_em_bancada(&args, false, false, preparar, observar);
        assert_eq!(saida.status.success(), sucesso, "{saida:?} {pedidos:?}");
        assert_eq!(antes, depois);
        assert!(
            !pedidos
                .iter()
                .any(|p| p.starts_with("GET procedimento_excluir"))
        );
        if sucesso {
            let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(json["confirmado"], false);
            assert_eq!(json["nup"], nup);
        } else {
            assert!(
                String::from_utf8_lossy(&saida.stderr).contains("ExclusaoDeProcessoNaoOferecida")
            );
        }
    }
}

#[test]
fn exclusao_confirma_um_get_e_rele_o_nup_sem_remover_o_vizinho() {
    let args = ["--json", "processo", "excluir", NUP, "--confirmar"];
    let (saida, _, pedidos, antes, depois) =
        executar_em_bancada(&args, false, false, preparar, observar);
    assert!(saida.status.success(), "{saida:?}; {pedidos:?}");
    let json: Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["confirmado"], true);
    assert_eq!(json["resposta_reconhecida"], true);
    assert_eq!(json["id_procedimento"], "10");
    assert_eq!(json["requisicoes"], pedidos.len());
    let exclusao = pedidos
        .iter()
        .position(|p| p == "GET procedimento_excluir 200")
        .unwrap();
    assert_eq!(
        &pedidos[exclusao + 1..],
        [
            "GET procedimento_controlar 200",
            "POST protocolo_pesquisa_rapida 200"
        ]
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.starts_with("GET procedimento_excluir"))
            .count(),
        1
    );
    assert!(antes.alvo.is_some() && !antes.excluido);
    assert!(depois.alvo.is_none() && depois.excluido);
    assert_eq!(antes.vizinho, depois.vizinho);
    assert_eq!(depois.quantidade_documentos, 1);
}

#[test]
fn exclusao_sem_prova_independente_recusa_confirmacao_sem_repetir() {
    let args = ["--json", "processo", "excluir", NUP, "--confirmar"];
    let (saida, _, pedidos, _, depois) = executar_em_bancada_com_interferencia(
        &args,
        false,
        false,
        preparar,
        observar,
        |banco, _| {
            // Simula a perda da resposta válida de pesquisa após a escrita.
            banco.execute("DELETE FROM processo_excluido", []).unwrap();
        },
    );
    assert!(!saida.status.success(), "{saida:?}");
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("ExclusaoDeProcessoNaoConfirmada"));
    assert!(
        pedidos
            .iter()
            .any(|p| p == "POST protocolo_pesquisa_rapida 503")
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.starts_with("GET procedimento_excluir"))
            .count(),
        1
    );
    assert!(depois.alvo.is_none());
    assert!(depois.vizinho.is_some());
}

#[test]
fn exclusao_reusa_a_abertura_entre_previa_e_confirmacao() {
    let mut estados = Vec::new();
    for reusar in [false, true] {
        let mut previa = vec!["--json", "--unidade", "TESTE", "processo", "excluir", NUP];
        let mut confirmar = previa.clone();
        confirmar.push("--confirmar");
        if !reusar {
            previa.push("__sem_indice");
            confirmar.push("__sem_indice");
        }
        let (previa, confirmado, (pedidos_previa, pedidos_confirmacao), antes, depois) =
            super::executar_em_bancada_com_jornada(
                &previa,
                false,
                preparar,
                observar,
                |_, _| {},
                super::OrigemNaBancada {
                    url: super::ORIGEM,
                    corpo_post: None,
                },
                |executar, saida, _, _| {
                    assert!(saida.status.success(), "{saida:?}");
                    Some(executar(&confirmar))
                },
            );
        let confirmado = confirmado.unwrap();
        assert!(
            confirmado.status.success(),
            "{confirmado:?}; {pedidos_confirmacao:?}"
        );
        let previa: Value = serde_json::from_slice(&previa.stdout).unwrap();
        let confirmado: Value = serde_json::from_slice(&confirmado.stdout).unwrap();
        assert_eq!(previa["confirmado"], false);
        assert_eq!(confirmado["confirmado"], true);
        assert_eq!(confirmado["resposta_reconhecida"], true);
        assert_eq!(previa["nup"], confirmado["nup"]);
        assert_eq!(previa["id_procedimento"], confirmado["id_procedimento"]);
        assert_eq!(previa["requisicoes"], pedidos_previa.len());
        assert_eq!(confirmado["requisicoes"], pedidos_confirmacao.len());

        let abertura = [
            "GET procedimento_trabalhar 200",
            "GET procedimento_visualizar 200",
        ];
        let controle = ["GET procedimento_controlar 200"];
        assert_eq!(pedidos_previa, [controle.as_slice(), &abertura].concat());
        let mut esperadas = Vec::new();
        if !reusar {
            esperadas.extend(controle);
        }
        esperadas.extend(abertura);
        esperadas.extend([
            "GET arvore_visualizar 200",
            "GET procedimento_excluir 200",
            "GET procedimento_controlar 200",
            "POST protocolo_pesquisa_rapida 200",
        ]);
        assert_eq!(pedidos_confirmacao, esperadas);
        assert_eq!(
            pedidos_previa.len() + pedidos_confirmacao.len(),
            if reusar { 9 } else { 10 },
        );
        assert!(antes.alvo.is_some() && depois.alvo.is_none() && depois.excluido);
        assert_eq!(antes.vizinho, depois.vizinho);
        estados.push((antes, depois));
    }
    assert_eq!(estados[0], estados[1]);
}
