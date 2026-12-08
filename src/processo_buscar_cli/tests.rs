//! RED/GREEN da borda de `ies processo buscar`: JSON das três respostas e
//! gramática Clap. Sem rede.
use super::*;
use crate::dominio::IdProcedimento;
use crate::pesquisa_web::ResultadoPesquisa;
use crate::pesquisa_web::resposta::{FaixaDaPesquisa, ListaDaPesquisa, RespostaDaPesquisa};

fn busca(resposta: RespostaDaPesquisa, requisicoes: u8) -> BuscaRealizada {
    BuscaRealizada {
        unidade: "UNIDADE TESTE".to_owned(),
        resposta,
        requisicoes,
        trabalho: None,
        contato_resolvido: None,
        contato_avancado: None,
    }
}

fn termo() -> NumeroProcesso {
    NumeroProcesso::novo("  00001  ").unwrap()
}

#[test]
fn processo_unico_publica_so_o_id_e_o_termo() {
    let valor = json_da_busca(
        termo().as_str(),
        &busca(
            RespostaDaPesquisa::ProcessoUnico {
                id: IdProcedimento::novo("4321").unwrap(),
            },
            3,
        ),
    );
    assert_eq!(
        valor,
        json!({
            "resultado": "processo_unico",
            "termo": "00001",
            "unidade": "UNIDADE TESTE",
            "origem": "web",
            "requisicoes": 3,
            "processo": {"id": "4321"}
        })
    );
}

#[test]
fn lista_publica_total_faixa_e_numeros() {
    let lista = ListaDaPesquisa {
        processos: vec![ResultadoPesquisa {
            numero: NumeroProcesso::novo("00001.000011/2026-00").unwrap(),
        }],
        total_declarado: 1234,
        faixa: FaixaDaPesquisa {
            inicio: 11,
            fim: 12,
        },
        linhas_ausentes_da_faixa: 1,
    };
    let realizada = busca(RespostaDaPesquisa::Lista(lista), 4);
    // Goiás: a faixa da barra é publicada com as posições sem linha.
    assert!(humano(termo().as_str(), &realizada).contains("faixa 11 a 12, 1 sem linha na tabela"));
    let valor = json_da_busca(termo().as_str(), &realizada);
    assert_eq!(
        valor,
        json!({
            "resultado": "lista",
            "termo": "00001",
            "unidade": "UNIDADE TESTE",
            "origem": "web",
            "requisicoes": 4,
            "total_declarado": 1234,
            "faixa_observada": {"inicio": 11, "fim": 12},
            "linhas_ausentes_da_faixa": 1,
            "processos": [{"numero": "00001.000011/2026-00"}]
        })
    );
}

#[test]
fn sem_resultado_publica_total_zero_sem_faixa() {
    let valor = json_da_busca(
        termo().as_str(),
        &busca(RespostaDaPesquisa::SemResultado, 3),
    );
    assert_eq!(
        valor,
        json!({
            "resultado": "sem_resultado",
            "termo": "00001",
            "unidade": "UNIDADE TESTE",
            "origem": "web",
            "requisicoes": 3,
            "total_declarado": 0,
            "processos": []
        })
    );
    assert!(valor.get("completa").is_none());
}

fn aceita(args: &[&str]) -> bool {
    use clap::Parser;
    let mut todos = vec!["ies", "processo"];
    todos.extend_from_slice(args);
    crate::Cli::try_parse_from(todos).is_ok()
}

#[test]
fn buscar_aceita_opcoes_e_exige_pagina_positiva() {
    assert!(aceita(&["buscar", "00001"]));
    assert!(aceita(&["buscar", "00001.000001/2026-00", "--pagina", "2"]));
    assert!(!aceita(&["buscar", "1", "--pagina", "0"]));
    assert!(!aceita(&["buscar", "1", "--pagina", "x"]));
    assert!(aceita(&["buscar", "--assunto", "x"]));
    assert!(aceita(&[
        "buscar",
        "--contato",
        "x",
        "--papel-contato",
        "remetente"
    ]));
    assert!(!aceita(&["buscar", "--papel-contato", "remetente"]));
    assert!(!aceita(&["buscar", "--texto", "x"]));
    assert!(aceita(&[
        "buscar",
        "--considerar-documentos",
        "--texto",
        "x"
    ]));
    assert!(aceita(&[
        "buscar",
        "--considerar-documentos",
        "--texto",
        "plano de trabalho",
        "--frase-exata"
    ]));
    assert!(!aceita(&[
        "buscar",
        "--considerar-documentos",
        "--frase-exata"
    ]));
    assert!(!aceita(&["buscar", "--texto", "x", "--frase-exata"]));
    assert!(aceita(&["buscar", "--tipo", "Administrativo"]));
    assert!(aceita(&["buscar", "--descricao", "Ação"]));
    assert!(aceita(&["buscar", "--observacao", "Ação"]));
    assert!(!aceita(&["buscar", "--descricao", "  "]));
    assert!(!aceita(&["buscar", "--observacao", "a\nb"]));
    assert!(aceita(&["buscar", "--de", "01/01/2026"]));
    assert!(aceita(&["buscar", "--ate", "31/01/2026"]));
    assert!(!aceita(&["buscar", "1", "2"]));
}

#[test]
fn pesquisa_por_filtros_sem_protocolo_publica_termo_vazio() {
    let valor = json_da_busca("", &busca(RespostaDaPesquisa::SemResultado, 3));
    assert_eq!(valor["termo"], "");
    assert!(
        humano("", &busca(RespostaDaPesquisa::SemResultado, 3)).contains("pesquisa por filtros")
    );
    assert_eq!(valor["resultado"], "sem_resultado");
}

#[test]
fn publica_identidade_resolvida_no_zero_observado() {
    let mut resultado = busca(RespostaDaPesquisa::SemResultado, 4);
    resultado.contato_resolvido = Some(("007".into(), "Pessoa A".into()));
    let json = json_da_busca("", &resultado);
    assert_eq!(json["interessado"]["id"], "007");
    assert_eq!(json["interessado"]["rotulo"], "Pessoa A");
    assert_eq!(json["interessado"]["papel"], "interessado");
    assert_eq!(json["resultado"], "sem_resultado");
    assert!(humano("", &resultado).contains("Pessoa A"));
}

#[test]
fn publica_contato_avancado_sem_rotular_como_interessado() {
    let mut resultado = busca(RespostaDaPesquisa::SemResultado, 4);
    resultado.contato_avancado = Some(crate::pesquisa_web::fluxo::ContatoSelecionado {
        id: "007".into(),
        rotulo: "Pessoa A".into(),
        papeis: vec!["remetente", "destinatario"],
    });
    let json = json_da_busca("", &resultado);
    assert_eq!(
        json["contato"],
        json!({"id":"007","rotulo":"Pessoa A","papeis":["remetente","destinatario"]})
    );
    assert!(json.get("interessado").is_none());
    assert!(humano("", &resultado).contains("Pessoa A"));
    assert!(humano("", &resultado).contains("remetente, destinatario"));
}
