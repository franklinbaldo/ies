use super::super::{CENARIO, Modo, NUP, com_bancada};
use super::{DOCUMENTO, ID_DOCUMENTO, estado_assinatura};
use iesei::assinaturas_externas::{self, Escopo};
use iesei::instalacao::Instalacao;
use rusqlite::Connection;
use serde_json::Value;
use std::process::Output;

const ACESSO: &str = "2";

fn preparar() -> (Connection, Instalacao) {
    let (banco, origem) = estado_assinatura();
    let escopo = Escopo {
        instalacao: &origem,
        cenario: CENARIO,
        processo: "10",
        documento: ID_DOCUMENTO,
        unidade: "TESTE",
    };
    for dias in [14, 21] {
        assinaturas_externas::liberar(&banco, &escopo, "9", dias)
            .unwrap()
            .expect("a oferta deve publicar a liberação");
    }
    (banco, origem)
}

fn json(saida: Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

fn executar(chamar: &dyn Fn(&[&str]) -> Output, acao: &[&str], sem_indice: bool) -> Value {
    let mut args = vec!["--json", "documento", "--processo", NUP];
    args.extend_from_slice(acao);
    if sem_indice {
        args.push("__sem_indice");
    }
    json(chamar(&args))
}

fn consulta() -> [&'static str; 2] {
    ["assinaturas-externas", DOCUMENTO]
}

fn cancelamento(confirmar: bool) -> Vec<&'static str> {
    let mut args = vec![
        "cancelar-assinatura-externa",
        DOCUMENTO,
        "--acesso",
        ACESSO,
        "--motivo",
        "Correção de ensaio",
    ];
    if confirmar {
        args.push("--confirmar");
    }
    args
}

fn jornada_quente() -> ((Value, Value, Value), Vec<String>) {
    com_bancada(Modo::Completa, preparar, |chamar| {
        let lista = executar(&chamar, &consulta(), false);
        assert_eq!(lista["requisicoes"], 4);
        assert_eq!(lista["liberacoes"][0]["id"], ACESSO);
        assert_eq!(lista["liberacoes"][1]["id"], "1");
        let previa = executar(&chamar, &cancelamento(false), false);
        let confirmada = executar(&chamar, &cancelamento(true), false);
        let relida = executar(&chamar, &consulta(), false);
        (previa, confirmada, relida)
    })
}

fn jornada_fria() -> ((Value, Value, Value), Vec<String>) {
    com_bancada(Modo::Desconhecida, preparar, |chamar| {
        let lista = executar(&chamar, &consulta(), true);
        assert_eq!(lista["liberacoes"][0]["id"], ACESSO);
        assert_eq!(lista["liberacoes"][1]["id"], "1");
        assert_eq!(lista["requisicoes"], 4);
        let previa = executar(&chamar, &cancelamento(false), true);
        let confirmada = executar(&chamar, &cancelamento(true), true);
        let relida = executar(&chamar, &consulta(), true);
        (previa, confirmada, relida)
    })
}

#[test]
fn arvore_indexada_reduz_cancelamento_sem_unidade_e_preserva_releitura() {
    let ((previa_quente, confirmada_quente, relida_quente), eventos_quentes) = jornada_quente();
    let ((previa_fria, confirmada_fria, relida_fria), eventos_frios) = jornada_fria();
    for campo in ["numero", "processo", "id_acesso_externo", "estado"] {
        assert_eq!(previa_quente[campo], previa_fria[campo], "prévia {campo}");
        assert_eq!(
            confirmada_quente[campo], confirmada_fria[campo],
            "confirmação {campo}"
        );
    }
    assert_eq!(previa_quente["estado"], "previa");
    assert_eq!(confirmada_quente["estado"], "cancelado");
    assert!(
        confirmada_quente["cancelada_em"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    for relida in [&relida_quente, &relida_fria] {
        assert_eq!(relida["liberacoes"][0]["id"], ACESSO);
        assert!(
            !relida["liberacoes"][0]["cancelamento"]
                .as_str()
                .unwrap()
                .is_empty()
        );
        assert_eq!(relida["liberacoes"][1]["id"], "1");
        assert_eq!(relida["liberacoes"][1]["cancelamento"], "");
    }
    assert_eq!(previa_quente["requisicoes"], 3);
    assert_eq!(confirmada_quente["requisicoes"], 5);
    assert_eq!(previa_fria["requisicoes"], 5);
    assert_eq!(confirmada_fria["requisicoes"], 7);
    assert_eq!(relida_fria["requisicoes"], 4);
    assert_eq!(relida_quente["requisicoes"], 1);
    assert_eq!(eventos_frios.len(), 20);
    assert_eq!(eventos_quentes.len(), 13);
    assert_eq!(
        eventos_quentes,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_cancelar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_cancelar",
            "POST assinatura_externa_cancelar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_gerenciar",
        ]
    );
    assert_eq!(
        eventos_frios,
        [
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_cancelar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
            "GET assinatura_externa_cancelar",
            "POST assinatura_externa_cancelar",
            "GET assinatura_externa_gerenciar",
            "GET procedimento_controlar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET assinatura_externa_gerenciar",
        ]
    );
    for eventos in [&eventos_quentes, &eventos_frios] {
        let posts: Vec<_> = eventos
            .iter()
            .enumerate()
            .filter(|(_, evento)| evento.as_str() == "POST assinatura_externa_cancelar")
            .collect();
        let [(posicao, _)] = posts.as_slice() else {
            panic!("um POST de cancelamento esperado: {eventos:?}");
        };
        assert_eq!(eventos[*posicao + 1], "GET assinatura_externa_gerenciar");
    }
}
