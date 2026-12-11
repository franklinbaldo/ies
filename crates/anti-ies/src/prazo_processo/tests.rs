use super::*;
use iesei::banco_cassettes;
use iesei::processos::{self, ProcessoSimulado};

#[test]
fn post_recusa_data_impossivel_sem_mutar_o_prazo() {
    let mut banco = Connection::open_in_memory().unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let instalacao = Instalacao::interpretar("https://sei.test/sei").unwrap();
    processos::guardar(
        &mut banco,
        &instalacao,
        "data-civil",
        &ProcessoSimulado {
            id: "10".into(),
            numero: "00001.000001/2026-01".into(),
            unidade_origem: "UNIDADE".into(),
            aberto_em: vec!["UNIDADE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    prazos::guardar(
        &banco,
        &instalacao,
        "data-civil",
        "10",
        &EstadoDoPrazo::SemPrazo,
    )
    .unwrap();
    let alvo = "controlador.php?acao=controle_prazo_definir&id_procedimento=10";

    let recusado = responder(
        "POST",
        alvo,
        "hdnIdProcedimentos=10&rdoPrazo=1&txtPrazo=31%2F02%2F2027&txtDias=",
        &banco,
        &instalacao,
        "data-civil",
    );
    assert_eq!(recusado.estado, Estado::RequisicaoInvalida);
    assert_eq!(
        prazos::ler(&banco, &instalacao, "data-civil", "10").unwrap(),
        Some(EstadoDoPrazo::SemPrazo)
    );

    let aceito = responder(
        "POST",
        alvo,
        "hdnIdProcedimentos=10&rdoPrazo=1&txtPrazo=20%2F11%2F2026&txtDias=",
        &banco,
        &instalacao,
        "data-civil",
    );
    assert_eq!(aceito.estado, Estado::Redirecionamento);
    assert_eq!(
        prazos::ler(&banco, &instalacao, "data-civil", "10").unwrap(),
        Some(EstadoDoPrazo::Data("20/11/2026".into()))
    );
}
