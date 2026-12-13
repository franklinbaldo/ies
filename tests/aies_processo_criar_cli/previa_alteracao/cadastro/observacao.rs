//! #877 R437: candidato RED privado, não compilado; revisa R436.
//! Instalar em `previa_alteracao/cadastro/observacao.rs` e declarar mod no pai.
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
        assert_eq!(antes, depois);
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

#[test]
fn exige_ao_menos_um_campo_e_permite_combinacao_com_tipo() {
    let nenhum = ["--json", "processo", "alterar", NUP, "--confirmar"];
    let (saida, _, pedidos, antes, depois) =
        executar_em_bancada(&nenhum, false, false, banco_com_cadastro, foto_observacao);
    assert_eq!(saida.status.code(), Some(2));
    assert_eq!(pedidos, [] as [String; 0]);
    assert_eq!(antes, depois);

    let ambos = [
        "--json",
        "processo",
        "alterar",
        NUP,
        "--observacao",
        "Nova observação",
        "--tipo",
        TIPO,
        "--confirmar",
    ];
    let (saida, _, pedidos, _, depois) =
        executar_em_bancada(&ambos, false, false, banco_com_cadastro, foto_observacao);
    assert!(saida.status.success(), "{saida:?}");
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["alterado"], true);
    assert_eq!(json["pedido"]["observacao"], "Nova observação");
    assert_eq!(
        depois.0.observacoes[0],
        ("91".to_owned(), "Nova observação".to_owned())
    );
    assert!(
        pedidos.iter().any(|p| p == "POST procedimento_alterar 302"),
        "{pedidos:?}"
    );
}

#[test]
fn observacao_com_releitura_divergente_nao_confirma_nem_repete() {
    fn banco_divergente() -> (Connection, Instalacao) {
        let (banco, instalacao) = banco_com_cadastro();
        banco
            .execute_batch(
                "CREATE TEMP TRIGGER divergir_especificacao AFTER UPDATE OF observacoes
                 ON processo_criado WHEN NEW.id_procedimento='91'
                 BEGIN UPDATE processo_criado SET especificacao='Divergente' WHERE id=NEW.id; END;",
            )
            .unwrap();
        (banco, instalacao)
    }
    let (saida, _, pedidos, (mut antes, tipos), depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--observacao",
            NOVA_ENTRADA,
            "--confirmar",
        ],
        false,
        false,
        banco_divergente,
        foto_observacao,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert_eq!(saida.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&saida.stderr).contains("NaoConfirmadoPorDivergencia"));
    let post = pedidos
        .iter()
        .position(|p| p == "POST procedimento_alterar 302")
        .expect("POST único antes da divergência");
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    assert!(
        pedidos[post + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    NOVA_WIRE.clone_into(&mut antes.observacoes[0].1);
    "Divergente".clone_into(&mut antes.anterior.processos[0].2);
    antes.total_changes += 2;
    assert_eq!((antes, tipos), depois);
}

#[test]
fn dois_textos_uma_escrita_e_releitura_integral() {
    for (especificacao, observacao, wire, lida, confirmar, necessaria) in [
        (
            "Nova descrição",
            NOVA_ENTRADA,
            NOVA_WIRE,
            NOVA_LIDA,
            false,
            true,
        ),
        (
            "Nova descrição",
            NOVA_ENTRADA,
            NOVA_WIRE,
            NOVA_LIDA,
            true,
            true,
        ),
        (ANTERIOR, NOVA_ENTRADA, NOVA_WIRE, NOVA_LIDA, true, true),
        ("Nova descrição", OBS_BRUTA, OBS_BRUTA, OBS_LIDA, true, true),
        (ANTERIOR, OBS_BRUTA, OBS_BRUTA, OBS_LIDA, true, false),
        ("Nova descrição", "", "", "", true, true),
    ] {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            especificacao,
            "--observacao",
            observacao,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, (mut antes, tipos), depois) =
            executar_em_bancada(&args, false, false, banco_com_cadastro, foto_observacao);
        conferir_saida(&saida, lida, confirmar, necessaria);
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["especificacao_anterior"], ANTERIOR);
        assert_eq!(json["especificacao_pedida"], especificacao);
        let posts: Vec<_> = pedidos.iter().filter(|p| p.starts_with("POST ")).collect();
        if confirmar && necessaria {
            assert_eq!(posts.len(), 1);
            let post = pedidos
                .iter()
                .position(|p| p == "POST procedimento_alterar 302")
                .unwrap();
            assert!(
                pedidos[post + 1..]
                    .iter()
                    .any(|p| p == "GET procedimento_alterar 200")
            );
            especificacao.clone_into(&mut antes.anterior.processos[0].2);
            if lida != OBS_LIDA {
                wire.clone_into(&mut antes.observacoes[0].1);
            }
            antes.total_changes += 1;
        } else {
            assert!(posts.is_empty());
        }
        assert_eq!((antes, tipos), depois);
    }
}

// Se a releitura comprovar somente um texto, não emitir sucesso nem repetir.
#[test]
fn dois_textos_releitura_parcial_nao_confirma() {
    fn banco_divergente() -> (Connection, Instalacao) {
        let (banco, instalacao) = banco_com_cadastro();
        banco
            .execute_batch(
                "CREATE TEMP TRIGGER divergir_observacao AFTER UPDATE OF observacoes
                 ON processo_criado WHEN NEW.id_procedimento='91'
                 BEGIN UPDATE processo_criado SET observacoes=OLD.observacoes WHERE id=NEW.id; END;",
            )
            .unwrap();
        (banco, instalacao)
    }
    let (saida, _, pedidos, (mut antes, tipos), depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            "Nova descrição",
            "--observacao",
            NOVA_ENTRADA,
            "--confirmar",
        ],
        false,
        false,
        banco_divergente,
        foto_observacao,
    );
    assert_eq!(saida.status.code(), Some(1));
    assert!(saida.stdout.is_empty());
    assert!(String::from_utf8_lossy(&saida.stderr).contains("NaoConfirmadoPorDivergencia"));
    assert_eq!(pedidos.iter().filter(|p| p.starts_with("POST ")).count(), 1);
    "Nova descrição".clone_into(&mut antes.anterior.processos[0].2);
    antes.total_changes += 2;
    assert_eq!((antes, tipos), depois);
}
