//! #877 R437: candidato RED privado, não compilado; revisa R436.
//! Instalar em previa_alteracao/cadastro/observacao.rs e declarar mod no pai.
//! Hipótese sintética: somente unidade da bancada; wire CRLF, armazenamento
//! novo CRLF, leitura LF. Não é evidência do POST original.
//! Whitespace de borda deliberado no valor novo: rejeita trim indevido.
use super::*;

const NOVA_ENTRADA: &str = " \nNova linha A\rLinha B\nC &amp; <D> + %\n ";
const NOVA_WIRE: &str = " \r\nNova linha A\r\nLinha B\r\nC &amp; <D> + %\r\n ";
const NOVA_LIDA: &str = " \nNova linha A\nLinha B\nC &amp; <D> + %\n ";

fn foto_observacao(
    banco: &Connection,
    instalacao: &Instalacao,
) -> (Cadastro, Vec<(String, String, i64)>) {
    let mut consulta = banco
        .prepare("SELECT id_procedimento, id_tipo, nivel FROM processo_criado ORDER BY id")
        .unwrap();
    let tipos = consulta
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    (fotografar(banco, instalacao), tipos)
}

fn conferir_saida(saida: &Output, pedida: &str, confirmar: bool, necessaria: bool) {
    assert_eq!(saida.status.code(), Some(0));
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(valor["numero"], NUP);
    assert_eq!(valor["id_procedimento"], "91");
    assert_eq!(valor["observacao_anterior"], OBS_LIDA);
    assert_eq!(valor["observacao_pedida"], pedida);
    assert_eq!(valor["alteracao_necessaria"], necessaria);
    assert_eq!(valor["confirmado"], confirmar);
    assert_eq!(valor["alterado"], confirmar && necessaria);
    assert_eq!(valor["reconciliado_por_leitura"], false);
}

#[test]
fn observacao_previa_e_noop_sem_post() {
    for (pedida, lida, confirmar) in [
        (NOVA_ENTRADA, NOVA_LIDA, false),
        (OBS_BRUTA, OBS_LIDA, true),
    ] {
        let mut args = vec!["--json", "processo", "alterar", NUP, "--observacao", pedida];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, antes, depois) =
            executar_em_bancada(&args, false, false, banco_com_cadastro, foto_observacao);
        eprintln!(
            "observacao previa/noop exit={:?} get={} posts={} foto_igual={}",
            saida.status.code(),
            pedidos.iter().any(|p| p == "GET procedimento_alterar 200"),
            pedidos.iter().filter(|p| p.starts_with("POST ")).count(),
            antes == depois,
        );
        conferir_saida(&saida, lida, confirmar, !confirmar);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert!(antes == depois);
    }
}

fn conferir_observacao_relida(saida: Option<Output>, pedida: &str) {
    let saida = saida.expect("releitura independente");
    assert_eq!(saida.status.code(), Some(0));
    let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    let props = &valor["propriedades"];
    assert_eq!(valor["numero"], NUP);
    assert_eq!(props["observacoes"], pedida);
    assert_eq!(props["especificacao"], ANTERIOR);
    assert_eq!(props["tipo"], TIPO);
    assert_eq!(props["nivel_de_acesso"], "publico");
    assert_eq!(props["data_de_geracao"], "01/01/2026");
    assert_eq!(
        props["assuntos"],
        serde_json::json!([
            {"codigo": "000.01", "descricao": "Assunto de Ensaio"}
        ])
    );
    assert_eq!(
        props["interessados"],
        serde_json::json!([NOME, NOME, NOME, DISTINTA])
    );
}

#[test]
fn observacao_confirma_e_limpa_sem_mudar_outro_campo() {
    for (entrada, wire, lida) in [(NOVA_ENTRADA, NOVA_WIRE, NOVA_LIDA), ("", "", "")] {
        let (saida, leitura, (pedidos, pedidos_releitura), (mut antes, tipos), depois) =
            executar_em_bancada_com_fases(
                &[
                    "--json",
                    "processo",
                    "alterar",
                    NUP,
                    "--observacao",
                    entrada,
                    "--confirmar",
                ],
                true,
                false,
                banco_com_cadastro,
                foto_observacao,
                |_, _| {},
            );
        let post = pedidos
            .iter()
            .position(|p| p == "POST procedimento_alterar 302");
        let posts = pedidos
            .iter()
            .chain(&pedidos_releitura)
            .filter(|p| p.starts_with("POST "))
            .count();
        eprintln!(
            "observacao confirmacao exit={:?} stdout_vazio={} posts={posts} post302={} delta={}",
            saida.status.code(),
            saida.stdout.is_empty(),
            post.is_some(),
            depois.0.total_changes - antes.total_changes,
        );
        conferir_saida(&saida, lida, true, true);
        let post = post.expect("POST de confirmação");
        assert_eq!(posts, 1);
        assert!(
            pedidos[..post]
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        );
        assert!(
            pedidos[post + 1..]
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        );
        assert!(
            pedidos_releitura
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        );
        conferir_observacao_relida(leitura, lida);
        assert_eq!(
            antes.observacoes[0],
            ("91".to_owned(), OBS_BRUTA.to_owned())
        );
        assert_eq!(
            antes.observacoes[1],
            ("92".to_owned(), "Sentinela".to_owned())
        );
        assert_eq!(antes.anterior.processos[0].2, ANTERIOR);
        assert_eq!(antes.interessados.len(), 5);
        wire.clone_into(&mut antes.observacoes[0].1);
        antes.total_changes += 1;
        let somente_observacao = (antes, tipos) == depois;
        assert!(somente_observacao);
    }
}
