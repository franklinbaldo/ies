//! #877: leitura de cadastro persistido, hipótese sintética separada do replay.
use super::*;

const SENTINELA: &str = "00000.000002/2026-01";
const OBS_BRUTA: &str = "\r\nLinha A\r\nLinha B &amp; <C> + %";
const OBS_LIDA: &str = "\nLinha A\nLinha B &amp; <C> + %";
const NOME: &str = "Entidade & <A> + %";

fn banco_com_cadastro() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_catalogo_modificado();
    banco
        .execute(
            "UPDATE processo_criado SET observacoes=?1 WHERE id_procedimento='91'",
            [OBS_BRUTA],
        )
        .unwrap();
    banco
        .execute_batch(
            "UPDATE processo_criado SET observacoes='Sentinela' WHERE id_procedimento='92';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 0, '021', 'Entidade & <A> + %' FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 1, '21', 'Entidade & <A> + %' FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 2, '021', 'Entidade & <A> + %' FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 0, '022', 'Entidade sentinela' FROM processo_criado WHERE id_procedimento='92';",
        )
        .unwrap();
    (banco, instalacao)
}

#[derive(Debug, PartialEq, Eq)]
struct Cadastro {
    anterior: EstadoDoCadastro,
    total_changes: i64,
    observacoes: Vec<(String, String)>,
    interessados: Vec<(String, i64, String, String)>,
}

fn fotografar(banco: &Connection, instalacao: &Instalacao) -> Cadastro {
    let mut observacoes = banco
        .prepare("SELECT id_procedimento, observacoes FROM processo_criado ORDER BY id")
        .unwrap();
    let observacoes = observacoes
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let mut interessados = banco
        .prepare(
            "SELECT c.id_procedimento, i.posicao, i.id_interessado, i.nome
             FROM processo_criado_interessado i JOIN processo_criado c ON c.id=i.id_processo
             ORDER BY c.id, i.posicao",
        )
        .unwrap();
    let interessados = interessados
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    Cadastro {
        anterior: observar_catalogo_e_processos(banco, instalacao),
        total_changes: banco
            .query_row("SELECT total_changes()", [], |r| r.get(0))
            .unwrap(),
        observacoes,
        interessados,
    }
}

// Recibo causal antes das assertivas, sem conteúdo cadastral ou credenciais.
fn recibo(
    saida: &Output,
    pedidos: &[String],
    antes: &Cadastro,
    depois: &Cadastro,
    esperado: (&str, &str, &[&str]),
) {
    let (nup, observacao, nomes) = esperado;
    let json = serde_json::from_slice::<serde_json::Value>(&saida.stdout).ok();
    eprintln!(
        "cadastro exit={:?} foto_igual={} delta_linhas={} get_alterar={} posts={} json={} identidade={} observacao={} interessados={}",
        saida.status.code(),
        antes == depois,
        depois.total_changes - antes.total_changes,
        pedidos.iter().any(|p| p == "GET procedimento_alterar 200"),
        pedidos.iter().filter(|p| p.starts_with("POST ")).count(),
        json.is_some(),
        json.as_ref().is_some_and(|v| v["numero"] == nup),
        json.as_ref()
            .is_some_and(|v| v["propriedades"]["observacoes"] == observacao),
        json.as_ref()
            .is_some_and(|v| v["propriedades"]["interessados"] == serde_json::json!(nomes)),
    );
}

fn conferir_leitura(nup: &str, observacao: &str, nomes: &[&str]) {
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
        banco_com_cadastro,
        fotografar,
    );
    recibo(&saida, &pedidos, &antes, &depois, (nup, observacao, nomes));
    assert_eq!(
        antes.observacoes,
        [
            ("91".to_owned(), OBS_BRUTA.to_owned()),
            ("92".to_owned(), "Sentinela".to_owned()),
        ]
    );
    assert_eq!(
        antes.interessados,
        [
            ("91".to_owned(), 0, "021".to_owned(), NOME.to_owned()),
            (
                "91".to_owned(),
                1,
                "21".to_owned(),
                NOME.to_owned()
            ),
            ("91".to_owned(), 2, "021".to_owned(), NOME.to_owned()),
            (
                "92".to_owned(),
                0,
                "022".to_owned(),
                "Entidade sentinela".to_owned()
            ),
        ]
    );
    assert_eq!(antes, depois);
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["numero"], nup);
    let (codigo, descricao) = if nup == NUP {
        ("000.01", "Assunto de Ensaio")
    } else {
        ("000.02", "Sugestão posterior")
    };
    assert_eq!(
        json["propriedades"]["assuntos"],
        serde_json::json!([{"codigo": codigo, "descricao": descricao}])
    );
    assert_eq!(
        (
            &json["propriedades"]["observacoes"],
            &json["propriedades"]["interessados"],
        ),
        (&serde_json::json!(observacao), &serde_json::json!(nomes))
    );
}

#[test]
fn cadastro_persistido_e_lido_sem_escrita() {
    conferir_leitura(NUP, OBS_LIDA, &[NOME, NOME, NOME]);
}

#[test]
fn cadastro_do_segundo_processo_nao_se_confunde_com_o_primeiro() {
    conferir_leitura(SENTINELA, "Sentinela", &["Entidade sentinela"]);
}

#[test]
fn cadastro_criado_vazio_continua_legivel() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            NUP,
            "--sem-documentos",
            "--sem-andamentos",
            "--sem-marcadores",
        ],
        false,
        false,
        banco_com_processo,
        fotografar,
    );
    recibo(&saida, &pedidos, &antes, &depois, (NUP, "", &[]));
    assert_eq!(antes.observacoes, [("91".to_owned(), String::new())]);
    assert_eq!(antes.interessados, [] as [(String, i64, String, String); 0]);
    assert_eq!(antes, depois);
    assert_eq!(saida.status.code(), Some(0));
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["numero"], NUP);
    assert_eq!(json["propriedades"]["observacoes"], "");
    assert_eq!(json["propriedades"]["interessados"], serde_json::json!([]));
}
