//! Contenção SQLite determinística nas etapas de preparação e operação.
use super::*;

// Mantém a transação bloqueadora viva durante a chamada síncrona do
// índice. Não depende de sleeps, escalonamento ou alteração do timeout.
fn conferir_busy(indice: &IndiceLocal, etapa: &str) {
    assert!(!indice.ligado());
    assert!(matches!(
        &*indice.disponibilidade.borrow(),
        DisponibilidadeDoIndice::FalhaTerminal
    ));
    assert_eq!(
        serde_json::json!(indice.avisos()),
        serde_json::json!([{
            "falha": "banco",
            "causa": {"erro": "sqlite", "codigo_sqlite": 5, "etapa": etapa}
        }])
    );
    indice.registrar_processo(&instalacao(), "N2", "20");
    assert!(indice.avisos().is_empty());
}

#[test]
fn busy_ao_preparar_banco_delete_com_leitor_ativo() {
    let caminho = pasta("busy-delete-leitor").join(NOME_DO_ARQUIVO);
    let indice = IndiceLocal::em(caminho.clone());
    indice.registrar_processo(&instalacao(), "N1", "10");
    assert!(indice.ligado());

    let mut bloqueador = rusqlite::Connection::open(&caminho).unwrap();
    let modo: String = bloqueador
        .pragma_update_and_check(None, "journal_mode", "DELETE", |l| l.get(0))
        .unwrap();
    assert_eq!(modo, "delete");
    let leitura = bloqueador.transaction().unwrap();
    let total: i64 = leitura
        .query_row("SELECT count(*) FROM processo", [], |l| l.get(0))
        .unwrap();
    assert_eq!(total, 1);

    let novo = IndiceLocal::em(caminho.clone());
    novo.registrar_processo(&instalacao(), "N2", "20");
    conferir_busy(&novo, "ativar_wal");

    leitura.rollback().unwrap();
    drop(bloqueador);
    let recuperado = IndiceLocal::em(caminho);
    assert_eq!(
        recuperado.id_por_nup(&instalacao(), "N1").as_deref(),
        Some("10")
    );
    assert_eq!(recuperado.id_por_nup(&instalacao(), "N2"), None);
    assert!(recuperado.ligado());
}

#[test]
fn busy_com_escritor_wal_preserva_o_link_confirmado() {
    let caminho = pasta("busy-wal-escritor").join(NOME_DO_ARQUIVO);
    let pronto = IndiceLocal::em(caminho.clone());
    pronto.registrar_processo(&instalacao(), "N1", "10");
    assert!(pronto.ligado());
    assert!(matches!(
        &*pronto.disponibilidade.borrow(),
        DisponibilidadeDoIndice::Pronto(_)
    ));
    let sei = instalacao();
    let chave = ChaveDoLink {
        geracao_sessao: "geracao-teste",
        unidade: "110",
        acao: crate::acao_do_sei::AcaoDoSei::ProcedimentoTrabalhar,
        alvo: "10",
    };
    let url = format!(
        "https://sei.exemplo/sei/controlador.php?acao=procedimento_trabalhar&id_procedimento=10&infra_unidade_atual=110&infra_hash={}",
        "a".repeat(64)
    );
    pronto.registrar_link(&sei, chave, &url).unwrap();

    let mut bloqueador = rusqlite::Connection::open(&caminho).unwrap();
    let escrita = bloqueador
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    escrita
        .execute("UPDATE processo SET observado_em = 0", [])
        .unwrap();

    escrita.execute("DELETE FROM link_assinado", []).unwrap();

    // Controle independente: o WAL já vigente não precisa mudar; abrir
    // sem preparar também funciona mesmo com o escritor ativo.
    let controle = abertura::conectar(&caminho, false).unwrap();
    let modo: String = controle
        .pragma_update_and_check(None, "journal_mode", "WAL", |l| l.get(0))
        .unwrap();
    assert_eq!(modo, "wal");
    drop(controle);

    let leitor_frio = IndiceLocal::em(caminho.clone());
    for leitor in [&pronto, &leitor_frio] {
        assert_eq!(
            leitor.link(&sei, chave).as_ref().map(|link| link.url()),
            Some(url.as_str())
        );
        assert_eq!(leitor.id_por_nup(&sei, "N1").as_deref(), Some("10"));
        assert!(leitor.ligado());
    }

    let novo = IndiceLocal::em(caminho.clone());
    novo.registrar_processo(&instalacao(), "N2", "20");
    conferir_busy(&novo, "iniciar_transacao");

    pronto.registrar_processo(&instalacao(), "N2", "20");
    conferir_busy(&pronto, "iniciar_transacao");

    escrita.rollback().unwrap();
    drop(bloqueador);
    let recuperado = IndiceLocal::em(caminho);
    assert_eq!(
        recuperado.id_por_nup(&instalacao(), "N1").as_deref(),
        Some("10")
    );
    assert_eq!(recuperado.id_por_nup(&instalacao(), "N2"), None);
    assert!(recuperado.ligado());
}
