//! Confirmação sintética, divergências e releitura independente (#877).
use super::*;

// #877: hipótese sintética, não corpo original do SEI. Interessados e
// observação ainda são vazios fixos na tela simulada.
const NOVA: &str = "Especificação alterada";

fn banco_com_assuntos_lexicais() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_catalogo_modificado();
    banco
        .execute_batch(
            "UPDATE processo_criado_assunto SET id_assunto='021'
             WHERE id_processo=(SELECT id FROM processo_criado WHERE id_procedimento='91');
             INSERT INTO processo_criado_assunto (id_processo, posicao, id_assunto, assunto)
             SELECT id, 1, '21', '000.02 - Outro assunto'
             FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_assunto (id_processo, posicao, id_assunto, assunto)
             SELECT id, 2, '021', '000.01 - Assunto de Ensaio'
             FROM processo_criado WHERE id_procedimento='91';",
        )
        .unwrap();
    (banco, instalacao)
}

fn observar_confirmacao(
    banco: &Connection,
    instalacao: &Instalacao,
) -> (EstadoDoCadastro, Vec<(String, i64)>) {
    let mut consulta = banco
        .prepare("SELECT id_tipo, nivel FROM processo_criado ORDER BY id")
        .unwrap();
    let campos = consulta
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    (observar_catalogo_e_processos(banco, instalacao), campos)
}

fn contar_posts_de_alteracao(pedidos: &[String]) -> usize {
    pedidos
        .iter()
        .filter(|p| p.starts_with("POST procedimento_alterar "))
        .count()
}

#[test]
fn previa_com_assuntos_lexicais_e_noop_nao_gravam() {
    for pedida in [NOVA, ANTERIOR] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--especificacao",
                pedida,
            ],
            false,
            false,
            banco_com_assuntos_lexicais,
            observar_confirmacao,
        );
        assert_eq!(saida.status.code(), Some(0), "pedidos={pedidos:?}");
        assert_eq!(antes.0.contagens_globais, [2, 2, 1, 4]);
        assert_eq!(antes, depois);
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["numero"], NUP);
        assert_eq!(valor["id_procedimento"], "91");
        assert_eq!(valor["especificacao_anterior"], ANTERIOR);
        assert_eq!(valor["especificacao_pedida"], pedida);
        assert_eq!(valor["alteracao_necessaria"], pedida != ANTERIOR);
        assert_eq!(valor["alterado"], false);
        assert_eq!(valor["confirmado"], false);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    }
}

#[test]
fn confirmacao_altera_apenas_especificacao_e_rele_nup_pedido() {
    let (saida, leitura, (pedidos, pedidos_releitura), (mut antes, campos), depois) =
        executar_em_bancada_com_fases(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--especificacao",
                NOVA,
                "--confirmar",
            ],
            true,
            false,
            banco_com_assuntos_lexicais,
            observar_confirmacao,
            |_, _| {},
        );
    eprintln!(
        "exit={:?} antes={antes:?} depois={depois:?} pedidos={pedidos:?} releitura={pedidos_releitura:?} stderr={}",
        saida.status.code(),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(antes.contagens_globais, [2, 2, 1, 4]);
    assert_eq!(antes.associacoes[0].2, "021");
    assert_eq!(antes.associacoes[1].2, "21");
    assert_eq!(antes.associacoes[2].2, "021");
    assert_eq!(
        saida.status.code(),
        Some(0),
        "confirmação ainda não habilitada?"
    );
    assert_eq!(contar_posts_de_alteracao(&pedidos), 1);
    assert_eq!(
        pedidos
            .iter()
            .chain(&pedidos_releitura)
            .filter(|p| p.starts_with("POST "))
            .count(),
        1
    );
    assert!(
        pedidos_releitura
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    let post = pedidos
        .iter()
        .position(|p| p.starts_with("POST procedimento_alterar "))
        .unwrap();
    assert!(
        pedidos[post + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    let resultado: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resultado["numero"], NUP);
    assert_eq!(resultado["id_procedimento"], "91");
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(resultado["alterado"], true);
    let leitura = leitura.expect("releitura independente do NUP pedido");
    assert_eq!(leitura.status.code(), Some(0));
    let valor: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    assert_eq!(valor["numero"], NUP);
    assert_eq!(valor["propriedades"]["especificacao"], NOVA);
    assert_eq!(valor["propriedades"]["tipo"], TIPO);
    assert_eq!(valor["propriedades"]["nivel_de_acesso"], "publico");
    assert_eq!(valor["propriedades"]["data_de_geracao"], "01/01/2026");
    assert_eq!(valor["propriedades"]["observacoes"], "");
    assert_eq!(valor["propriedades"]["interessados"], serde_json::json!([]));
    assert_eq!(
        valor["propriedades"]["assuntos"],
        serde_json::json!([
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"},
            {"codigo": "000.02", "descricao": "Outro assunto"},
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"}
        ])
    );
    assert_eq!(antes.processos[0].2, ANTERIOR);
    antes.processos[0].2 = NOVA.to_owned();
    assert_eq!(
        (antes, campos),
        depois,
        "somente a especificação pode mudar"
    );
}

fn banco_com_divergencia_pos_escrita(mudar_id: bool) -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_assuntos_lexicais();
    let efeito = if mudar_id {
        "UPDATE processo_criado_assunto SET id_assunto='21' WHERE id_processo=NEW.id AND posicao=2"
    } else {
        "DELETE FROM processo_criado_assunto WHERE id_processo=NEW.id AND posicao=2"
    };
    banco
        .execute_batch(&format!(
            "CREATE TEMP TRIGGER divergir_assunto AFTER UPDATE OF especificacao ON processo_criado
             WHEN NEW.id_procedimento='91' AND NEW.especificacao<>OLD.especificacao
             BEGIN
               {efeito};
             END;"
        ))
        .unwrap();
    (banco, instalacao)
}

fn conferir_releitura_divergente(preparar: fn() -> (Connection, Instalacao), mudar_id: bool) {
    let (saida, _, pedidos, (mut antes, campos), depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            NOVA,
            "--confirmar",
        ],
        false,
        false,
        preparar,
        observar_confirmacao,
    );
    eprintln!(
        "exit={:?} antes={antes:?} depois={depois:?} pedidos={pedidos:?} stderr={}",
        saida.status.code(),
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(antes.contagens_globais, [2, 2, 1, 4]);
    assert_eq!(
        contar_posts_de_alteracao(&pedidos),
        1,
        "não basta recusar antes do POST"
    );
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert_eq!(antes.processos[0].2, ANTERIOR);
    NOVA.clone_into(&mut antes.processos[0].2);
    assert_eq!(
        antes.associacoes[2],
        (
            "91".to_owned(),
            2,
            "021".to_owned(),
            "000.01 - Assunto de Ensaio".to_owned()
        )
    );
    if mudar_id {
        "21".clone_into(&mut antes.associacoes[2].2);
    } else {
        antes.associacoes.remove(2);
        antes.contagens_globais[3] -= 1;
    }
    assert_eq!((antes, campos), depois);
    let post = pedidos
        .iter()
        .position(|p| p.starts_with("POST procedimento_alterar "))
        .unwrap();
    assert!(
        pedidos[post + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("NaoConfirmadoPorDivergencia"));
}

#[test]
fn releitura_divergente_nao_confirma_nem_repete_post_de_alteracao() {
    conferir_releitura_divergente(|| banco_com_divergencia_pos_escrita(false), false);
}

#[test]
fn releitura_com_id_lexical_divergente_nao_confirma_nem_repete() {
    conferir_releitura_divergente(|| banco_com_divergencia_pos_escrita(true), true);
}

#[test]
fn resposta_perdida_da_alteracao_reconcilia_sem_repetir() {
    let (saida, _, pedidos, (mut antes, campos), depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            NOVA,
            "--confirmar",
        ],
        false,
        true,
        banco_com_assuntos_lexicais,
        observar_confirmacao,
    );
    assert_eq!(saida.status.code(), Some(0));
    assert_eq!(contar_posts_de_alteracao(&pedidos), 1);
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["reconciliado_por_leitura"], true);
    antes.processos[0].2 = NOVA.to_owned();
    assert_eq!((antes, campos), depois);
}
