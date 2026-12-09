//! Ciclo sintético de conclusão e reabertura na forma variável (UFRJ/GO).
//! O acervo registra o efeito; a identidade e o menu desta bancada são fictícios.
use super::*;
use iesei::atribuicoes::{self, Observacao, Usuario};

pub(super) fn preparar(banco: &mut Connection, instalacao: &Instalacao) {
    banco
        .execute(
            "INSERT INTO sessao_usuario (origem, cenario, usuario) VALUES (?1, ?2, 'operador')",
            rusqlite::params![instalacao.url_base(), CENARIO],
        )
        .unwrap();
    atribuicoes::registrar(
        banco,
        instalacao,
        CENARIO,
        "10",
        "ORIGEM",
        &Observacao {
            login_atual: String::new(),
            usuarios: vec![Usuario {
                id: "1".into(),
                login: "operador".into(),
                nome: "Operador".into(),
            }],
        },
    )
    .unwrap();
}

pub(super) fn conferir_atribuicao(banco: &Connection, instalacao: &Instalacao) {
    let observado = atribuicoes::ler(banco, instalacao, CENARIO, "10", "ORIGEM")
        .unwrap()
        .unwrap();
    assert_eq!(observado.login_atual, "operador");
}

#[test]
fn concluir_reabrir_e_reler_com_uma_unica_escrita_de_reabertura() {
    let (sem_indice, trilha_sem_indice) = executar_ciclo(true);
    let (com_indice, trilha_com_indice) = executar_ciclo(false);
    let total_sem_indice = sem_indice.iter().sum::<u64>();
    let total_com_indice = com_indice.iter().sum::<u64>();
    assert_eq!(
        (total_sem_indice, total_com_indice),
        (
            trilha_sem_indice.len() as u64,
            trilha_com_indice.len() as u64
        ),
        "sem índice {sem_indice:?}: {trilha_sem_indice:?}; com índice {com_indice:?}: {trilha_com_indice:?}"
    );
    assert!(
        total_com_indice < total_sem_indice,
        "sem índice {sem_indice:?}: {trilha_sem_indice:?}; com índice {com_indice:?}: {trilha_com_indice:?}"
    );
}

fn executar_ciclo(sem_indice: bool) -> (Vec<u64>, Vec<String>) {
    let concluir = ["--json", "processo", "concluir", NUP, "--confirmar"];
    let previa = ["--json", "processo", "reabrir", NUP];
    let confirmar = ["--json", "processo", "reabrir", NUP, "--confirmar"];
    let consulta = [
        "--json",
        "processo",
        NUP,
        "--sem-andamentos",
        "--sem-propriedades",
        "--sem-marcadores",
    ];
    let (saidas, pedidos, estado) = executar_com_indice(
        &[&concluir, &previa, &confirmar, &consulta, &confirmar],
        sem_indice,
    );
    for saida in &saidas {
        assert!(saida.status.success(), "{saida:?}; pedidos {pedidos:?}");
    }
    assert_eq!(json(&saidas[0])["depois"], serde_json::json!([]));
    let p = json(&saidas[1]);
    assert_eq!(p["confirmado"], false);
    assert_eq!(p["alterado"], false);
    assert_eq!(p["reabertura_oferecida"], true);
    assert_eq!(p["aberto_em"], serde_json::json!([]));
    assert!(p.get("forma").is_none());
    let c = json(&saidas[2]);
    assert_eq!(c["confirmado"], true);
    assert_eq!(c["alterado"], true);
    assert_eq!(c["forma"], "variavel");
    assert_eq!(c["depois"], serde_json::json!(["ORIGEM"]));
    assert_eq!(c["reconciliado_por_leitura"], false);
    let lido = json(&saidas[3]);
    assert_eq!(lido["numero"], NUP);
    let unidades = lido["aberto_em"].as_array().unwrap();
    assert_eq!(unidades.len(), 1);
    assert_eq!(unidades[0]["sigla"], "ORIGEM");
    let repetido = json(&saidas[4]);
    assert_eq!(repetido["alterado"], false);
    assert_eq!(repetido["reabertura_oferecida"], false);
    assert_eq!(estado.aberto_em, ["ORIGEM"]);
    let escritas: Vec<_> = pedidos
        .iter()
        .filter(|p| *p == "GET procedimento_reabrir" || *p == "POST procedimento_concluir")
        .map(String::as_str)
        .collect();
    assert_eq!(
        escritas,
        ["POST procedimento_concluir", "GET procedimento_reabrir"]
    );
    assert!(
        pedidos
            .iter()
            .rposition(|p| p == "GET procedimento_visualizar")
            > pedidos.iter().position(|p| p == "GET procedimento_reabrir"),
        "{pedidos:?}"
    );
    let contagens = saidas
        .iter()
        .map(|saida| json(saida)["requisicoes"].as_u64().expect("contagem CLI"))
        .collect();
    (contagens, pedidos)
}
