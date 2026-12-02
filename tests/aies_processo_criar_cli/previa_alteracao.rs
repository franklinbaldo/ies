//! #877: prévia CLI real, anti-IES e SQLite; nenhuma transição externa.
use super::*;

const NUP: &str = "00000.000001/2026-01";
const ANTERIOR: &str = "Cadastro anterior";

fn banco_com_processo() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco();
    let criado =
        criacao_processo::criar(&banco, &instalacao, CENARIO, "12", ANTERIOR, "TESTE").unwrap();
    assert_eq!(criado.nup, NUP);
    assert_eq!(criado.id_procedimento, "91");
    (banco, instalacao)
}

fn observar(banco: &Connection, instalacao: &Instalacao) -> criacao_processo::Criado {
    criacao_processo::ler_criado(banco, instalacao, CENARIO, "91")
        .unwrap()
        .unwrap()
}

#[test]
fn previa_e_noop_preservam_cadastro_e_identidade() {
    for pedida in ["Nova descrição", ANTERIOR] {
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
            banco_com_processo,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(valor["numero"], NUP);
        assert_eq!(valor["id_procedimento"], "91");
        assert_eq!(valor["especificacao_anterior"], ANTERIOR);
        assert_eq!(valor["especificacao_pedida"], pedida);
        assert_eq!(valor["alteracao_necessaria"], pedida != ANTERIOR);
        assert_eq!(valor["alterado"], false);
        assert_eq!(valor["confirmado"], false);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn confirmar_noop_na_bancada_nao_grava() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            ANTERIOR,
            "--confirmar",
        ],
        false,
        false,
        banco_com_processo,
        observar,
    );
    assert_eq!(saida.status.code(), Some(0));
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["confirmado"], true);
    assert_eq!(valor["alterado"], false);
    assert_eq!(valor["alteracao_necessaria"], false);
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    assert_eq!(antes, depois);
}

fn banco_com_catalogo_modificado() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_processo();
    criacao_processo::registrar(
        &banco,
        &instalacao,
        CENARIO,
        &TipoDeProcesso {
            id: "12".into(),
            nome: TIPO.into(),
            id_assunto: "022".into(),
            assunto: "000.02 - Sugestão posterior".into(),
        },
    )
    .unwrap();
    let novo = criacao_processo::criar(
        &banco,
        &instalacao,
        CENARIO,
        "12",
        "Cadastro posterior",
        "TESTE",
    )
    .unwrap();
    assert_eq!(novo.nup, "00000.000002/2026-01");
    (banco, instalacao)
}

#[derive(Debug, PartialEq, Eq)]
struct EstadoDoCadastro {
    sugestao: (String, String),
    processos: Vec<(String, String, String)>,
    associacoes: Vec<(String, i64, String, String)>,
    contagens_globais: [i64; 4],
}

fn observar_catalogo_e_processos(banco: &Connection, instalacao: &Instalacao) -> EstadoDoCadastro {
    let sugestao = banco
        .query_row(
            "SELECT id_assunto, assunto FROM tipo_processo_simulado
             WHERE origem=?1 AND cenario=?2 AND id_tipo='12'",
            rusqlite::params![instalacao.url_base(), CENARIO],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    let mut consulta = banco
        .prepare(
            "SELECT c.id_procedimento, p.nup, c.especificacao
             FROM processo_criado c JOIN sim_processo p
               ON p.origem=c.origem AND p.cenario=c.cenario
              AND p.id_procedimento=c.id_procedimento
             WHERE c.origem=?1 AND c.cenario=?2 ORDER BY c.id",
        )
        .unwrap();
    let processos = consulta
        .query_map(rusqlite::params![instalacao.url_base(), CENARIO], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let mut consulta_associacoes = banco
        .prepare(
            "SELECT c.id_procedimento, a.posicao, a.id_assunto, a.assunto
             FROM processo_criado c JOIN processo_criado_assunto a ON a.id_processo=c.id
             WHERE c.origem=?1 AND c.cenario=?2 ORDER BY c.id, a.posicao",
        )
        .unwrap();
    let associacoes = consulta_associacoes
        .query_map(rusqlite::params![instalacao.url_base(), CENARIO], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let contagens_globais = [
        "SELECT COUNT(*) FROM processo_criado",
        "SELECT COUNT(*) FROM sim_processo",
        "SELECT COUNT(*) FROM tipo_processo_simulado",
        "SELECT COUNT(*) FROM processo_criado_assunto",
    ]
    .map(|sql| banco.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap());
    EstadoDoCadastro {
        sugestao,
        processos,
        associacoes,
        contagens_globais,
    }
}

fn ler_assunto_apos_mudanca_do_catalogo(nup: &str, codigo: &str, descricao: &str) {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            nup,
            "--sem-documentos",
            "--sem-andamentos",
            "--sem-marcadores",
        ],
        false,
        false,
        banco_com_catalogo_modificado,
        observar_catalogo_e_processos,
    );
    // Recibo causal antes da primeira assertiva; trilha sem URLs/cookies.
    eprintln!(
        "nup={nup} exit={:?} antes={antes:?} depois={depois:?} pedidos={pedidos:?} stdout={}",
        saida.status.code(),
        String::from_utf8_lossy(&saida.stdout)
    );
    assert_eq!(
        antes.sugestao,
        ("022".to_owned(), "000.02 - Sugestão posterior".to_owned())
    );
    assert_eq!(
        antes.processos,
        [
            ("91".to_owned(), NUP.to_owned(), ANTERIOR.to_owned()),
            (
                "92".to_owned(),
                "00000.000002/2026-01".to_owned(),
                "Cadastro posterior".to_owned()
            ),
        ]
    );
    assert_eq!(
        antes.associacoes,
        [
            (
                "91".to_owned(),
                0,
                "21".to_owned(),
                "000.01 - Assunto de Ensaio".to_owned(),
            ),
            (
                "92".to_owned(),
                0,
                "022".to_owned(),
                "000.02 - Sugestão posterior".to_owned(),
            ),
        ]
    );
    assert_eq!(antes.contagens_globais, [2, 2, 1, 2]);
    assert_eq!(antes, depois);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["numero"], nup);
    assert_eq!(
        valor["propriedades"]["assuntos"],
        serde_json::json!([{"codigo": codigo, "descricao": descricao}])
    );
}

#[test]
fn assunto_anterior_nao_muda_com_catalogo() {
    ler_assunto_apos_mudanca_do_catalogo(NUP, "000.01", "Assunto de Ensaio");
}

#[test]
fn processo_posterior_recebe_nova_sugestao() {
    ler_assunto_apos_mudanca_do_catalogo("00000.000002/2026-01", "000.02", "Sugestão posterior");
}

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

fn banco_com_divergencia_pos_escrita() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_assuntos_lexicais();
    // Perda sintética de uma duplicata após a alteração.
    banco
        .execute_batch(
            "CREATE TEMP TRIGGER perder_assunto AFTER UPDATE OF especificacao ON processo_criado
             WHEN NEW.id_procedimento='91' AND NEW.especificacao<>OLD.especificacao
             BEGIN
               DELETE FROM processo_criado_assunto WHERE id_processo=NEW.id AND posicao=2;
             END;",
        )
        .unwrap();
    (banco, instalacao)
}

#[test]
fn releitura_divergente_nao_confirma_nem_repete_post_de_alteracao() {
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
        banco_com_divergencia_pos_escrita,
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
    antes.processos[0].2 = NOVA.to_owned();
    let removida = antes.associacoes.remove(2);
    assert_eq!(
        removida,
        (
            "91".to_owned(),
            2,
            "021".to_owned(),
            "000.01 - Assunto de Ensaio".to_owned()
        )
    );
    antes.contagens_globais[3] -= 1;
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
