//! Oráculo de não mutação restrito aos fixtures de inclusão processual.
use super::super::testes_ciencia_processo::executar_ciencia_processo;
use super::{BLOCO_INTERNO, CENARIO, Connection, Instalacao, ORIGEM, Output, Pasta};
use iesei::bloco_detalhe::{self, Detalhe};
use iesei::blocos::Tipo;
use iesei::processos::{self, ProcessoSimulado};

// Restrito a este fixture. Abrir processo pode registrar recebimento no
// SEI real; aqui só se aceita a navegação prevista e se compara o SQLite.
fn pedido_sem_mutacao(pedido: &str, abrir_processo: bool) -> bool {
    matches!(
        pedido,
        "GET procedimento_controlar"
            | "GET bloco_assinatura_listar"
            | "GET bloco_interno_listar"
            | "GET bloco_reuniao_listar"
            | "GET rel_bloco_protocolo_listar"
    ) || (abrir_processo
        && matches!(
            pedido,
            "POST protocolo_pesquisa_rapida"
                | "GET procedimento_trabalhar"
                | "GET procedimento_visualizar"
                | "GET arvore_visualizar"
        ))
}

/// Um único POST, com leitura do bloco exato em ambos os lados da escrita.
pub(super) fn confirmacao_causal(pedidos: &[String]) -> bool {
    const MUTACAO: &str = "POST rel_bloco_protocolo_cadastrar";
    let detalhe = format!("GET rel_bloco_protocolo_listar {BLOCO_INTERNO}");
    let mut mutacoes = pedidos.iter().enumerate().filter(|(_, p)| *p == MUTACAO);
    let Some((pos, _)) = mutacoes.next() else {
        return false;
    };
    mutacoes.next().is_none()
        && pedidos[..pos].contains(&detalhe)
        && pedidos[pos + 1..].contains(&detalhe)
        && pedidos.iter().all(|p| {
            if p.starts_with("GET rel_bloco_protocolo_listar") {
                p == &detalhe
            } else {
                pedido_sem_mutacao(p, true)
                    || matches!(p.as_str(), MUTACAO | "GET bloco_selecionar_processo")
            }
        })
}

pub(super) fn observar_ciencias(pasta: &Pasta) -> (i64, i64) {
    let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
    banco
        .query_row(
            "SELECT (SELECT COUNT(*) FROM ciencia_processo),
                    (SELECT COUNT(*) FROM ciencia_documental)",
            [],
            |linha| Ok((linha.get(0)?, linha.get(1)?)),
        )
        .unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct EstadoObservado {
    blocos: [Option<Detalhe>; 2],
    processo: Option<ProcessoSimulado>,
    ciencias: (i64, i64),
}

fn observar_estado(pasta: &Pasta) -> EstadoObservado {
    let banco = Connection::open(pasta.0.join("anti-ies.sqlite3")).unwrap();
    let instalacao = Instalacao::interpretar(ORIGEM).unwrap();
    EstadoObservado {
        blocos: [Tipo::Interno, Tipo::Reuniao].map(|tipo| {
            bloco_detalhe::ler(&banco, &instalacao, CENARIO, tipo, BLOCO_INTERNO).unwrap()
        }),
        processo: processos::ler(&banco, &instalacao, CENARIO, "7").unwrap(),
        ciencias: observar_ciencias(pasta),
    }
}

pub(super) fn executar_sem_mutacao(
    pasta: &Pasta,
    args: &[&str],
    abrir_processo: bool,
) -> (Output, Vec<String>) {
    let antes = observar_estado(pasta);
    let (saida, pedidos) = executar_ciencia_processo(pasta, args);
    let depois = observar_estado(pasta);
    eprintln!(
        "args={args:?} status={:?} stderr={} trilha={pedidos:?} antes={antes:?} depois={depois:?}",
        saida.status.code(),
        String::from_utf8_lossy(&saida.stderr),
    );
    assert_eq!(antes, depois, "estado simulado mudou");
    assert!(
        pedidos
            .iter()
            .all(|p| pedido_sem_mutacao(p, abrir_processo)),
        "ação não classificada para esta fase: {pedidos:?}",
    );
    (saida, pedidos)
}

#[test]
fn oraculo_de_nao_mutacao_distingue_fases_e_metodos() {
    for (pedido, abrir, esperado) in [
        ("GET procedimento_controlar", false, true),
        ("GET bloco_assinatura_listar", false, true),
        ("GET bloco_interno_listar", false, true),
        ("GET bloco_reuniao_listar", false, true),
        ("GET rel_bloco_protocolo_listar", false, true),
        ("POST protocolo_pesquisa_rapida", true, true),
        ("GET procedimento_trabalhar", true, true),
        ("GET procedimento_visualizar", true, true),
        ("GET arvore_visualizar", true, true),
        ("POST protocolo_pesquisa_rapida", false, false),
        ("GET procedimento_trabalhar", false, false),
        ("GET procedimento_visualizar", false, false),
        ("GET arvore_visualizar", false, false),
        ("GET procedimento_ciencia", true, false),
        ("GET procedimento_ciencia", false, false),
        ("GET procedimento_concluir", true, false),
        ("GET sem_acao", true, false),
        ("POST rel_bloco_protocolo_cadastrar", true, false),
        ("POST bloco_interno_listar", true, false),
        ("GET protocolo_pesquisa_rapida", true, false),
    ] {
        assert_eq!(pedido_sem_mutacao(pedido, abrir), esperado, "{pedido}");
    }
}

#[test]
fn oraculo_causal_recusa_identidade_e_mutacoes_colaterais() {
    let antes = "GET rel_bloco_protocolo_listar 3102";
    let outro = "GET rel_bloco_protocolo_listar 3103";
    let post = "POST rel_bloco_protocolo_cadastrar";
    for (trilha, esperado) in [
        (vec![antes, post, antes], true),
        (vec![post, antes], false),
        (vec![antes, post], false),
        (vec![outro, post, antes], false),
        (vec![antes, post, outro], false),
        (vec![antes, post, antes, outro], false),
        (
            vec!["GET rel_bloco_protocolo_listar invalido", post, antes],
            false,
        ),
        (vec![antes, post, post, antes], false),
        (vec![antes, post, "GET procedimento_ciencia", antes], false),
        (
            vec![antes, post, "POST procedimento_concluir", antes],
            false,
        ),
        (
            vec![antes, "GET rel_bloco_protocolo_cadastrar", antes],
            false,
        ),
    ] {
        let pedidos: Vec<_> = trilha.into_iter().map(str::to_owned).collect();
        assert_eq!(confirmacao_causal(&pedidos), esperado, "{pedidos:?}");
    }
}
