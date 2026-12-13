//! #877: leitura de cadastro persistido, hipótese sintética separada do replay.
use super::*;

#[path = "cadastro/preservacao.rs"]
mod preservacao;

#[path = "cadastro/observacao.rs"]
mod observacao;

#[path = "cadastro/interessado.rs"]
mod interessado;

#[path = "cadastro/inclusao.rs"]
mod inclusao;

#[path = "cadastro/assuntos.rs"]
mod assuntos;

#[path = "cadastro/nivel.rs"]
mod nivel;

pub(super) const SENTINELA: &str = "00000.000002/2026-01";
const OBS_BRUTA: &str = "\r\nLinha A\r\nLinha B &amp; <C> + %";
const OBS_LIDA: &str = "\nLinha A\nLinha B &amp; <C> + %";
const NOME: &str = "Entidade & <A> + %";
const DISTINTA: &str = "Entidade distinta";

pub(super) fn banco_com_cadastro() -> (Connection, Instalacao) {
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
             SELECT id, 3, '020', 'Entidade distinta' FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 0, '022', 'Entidade sentinela' FROM processo_criado WHERE id_procedimento='92';",
        )
        .unwrap();
    (banco, instalacao)
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Cadastro {
    anterior: EstadoDoCadastro,
    total_changes: i64,
    observacoes: Vec<(String, String)>,
    interessados: Vec<(String, i64, String, String)>,
}

pub(super) fn fotografar(banco: &Connection, instalacao: &Instalacao) -> Cadastro {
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
            ("91".to_owned(), 1, "21".to_owned(), NOME.to_owned()),
            ("91".to_owned(), 2, "021".to_owned(), NOME.to_owned()),
            ("91".to_owned(), 3, "020".to_owned(), DISTINTA.to_owned()),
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
    conferir_leitura(NUP, OBS_LIDA, &[NOME, NOME, NOME, DISTINTA]);
}

#[test]
fn cadastro_persistido_em_texto_preserva_ordem_duplicata_e_observacao() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "processo",
            NUP,
            "--sem-documentos",
            "--sem-andamentos",
            "--sem-marcadores",
        ],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(0));
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains(NUP));
    assert!(!texto.contains(SENTINELA));
    let nomes: Vec<_> = texto
        .lines()
        .filter_map(|linha| linha.strip_prefix("- interessado "))
        .collect();
    assert_eq!(nomes, [NOME, NOME, NOME, DISTINTA]);
    assert!(texto.contains(&format!("Observações: {OBS_LIDA}")));
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    assert_eq!(antes, depois);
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

// HTTP do anti-IES real, sem CLI, para contraprovar a fronteira de escrita.
fn pedido_direto(banco: &Connection, instalacao: &Instalacao, metodo: &str, corpo: &str) -> String {
    let escuta = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let destino = escuta.local_addr().unwrap();
    let pedido = format!(
        "{metodo} /sei/controlador.php?acao=procedimento_alterar&id_procedimento=91&infra_hash={} HTTP/1.1\r\nHost: sei.test\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        "a".repeat(64),
        corpo.len()
    );
    let cliente = thread::spawn(move || {
        let mut fluxo = TcpStream::connect(destino).unwrap();
        fluxo.write_all(pedido.as_bytes()).unwrap();
        fluxo.shutdown(Shutdown::Write).unwrap();
        let mut resposta = String::new();
        fluxo.read_to_string(&mut resposta).unwrap();
        resposta
    });
    {
        let (mut fluxo, _) = escuta.accept().unwrap();
        atender_http(&mut fluxo, Some((banco, instalacao, CENARIO))).unwrap();
    }
    cliente.join().unwrap()
}

#[test]
fn html_direto_preserva_ids_lexicais_homonimos_e_textarea() {
    let (banco, instalacao) = banco_com_cadastro();
    let antes = fotografar(&banco, &instalacao);
    let resposta = pedido_direto(&banco, &instalacao, "GET", "");
    assert!(resposta.starts_with("HTTP/1.1 200 "));
    assert!(resposta.contains(concat!(
        "<select id='selInteressadosProcedimento' name='selInteressadosProcedimento' multiple>",
        "<option value='021'>Entidade &amp; &lt;A&gt; + %</option>",
        "<option value='21'>Entidade &amp; &lt;A&gt; + %</option>",
        "<option value='021'>Entidade &amp; &lt;A&gt; + %</option>",
        "<option value='020'>Entidade distinta</option>",
        "</select>"
    )));
    assert!(resposta.contains(concat!(
        "<textarea id='txaObservacoes' name='txaObservacoes'>",
        "\n\r\nLinha A\r\nLinha B &amp;amp; &lt;C&gt; + %</textarea>"
    )));
    assert!(resposta.contains(
        "<input type='hidden' id='hdnInteressadosProcedimento' name='hdnInteressadosProcedimento' value=''>"
    ));
    assert_eq!(antes, fotografar(&banco, &instalacao));
}

#[test]
fn post_direto_aceita_composto_e_recusa_assuntos_vazios() {
    const CORPO: &str = concat!(
        "hdnIdProcedimento=91&hdnProtocoloFormatado=00000.000001%2F2026-01",
        "&hdnIdTipoProcedimento=12&selTipoProcedimento=12&hdnFlagProcedimentoCadastro=2",
        "&hdnAssuntos=21%C2%B1000.01+-+Assunto+de+Ensaio",
        "&hdnInteressadosProcedimento=&txaObservacoes=&rdoNivelAcesso=0",
        "&selHipoteseLegal=null&hdnSinIndividual=N&hdnDtaGeracao=01%2F01%2F2026",
        "&txtDescricao=Nova+descricao"
    );
    const CORPO_SEM_ASSUNTOS: &str = concat!(
        "hdnIdProcedimento=91&hdnProtocoloFormatado=00000.000001%2F2026-01",
        "&hdnIdTipoProcedimento=12&selTipoProcedimento=12&hdnFlagProcedimentoCadastro=2",
        "&hdnAssuntos=",
        "&hdnInteressadosProcedimento=&txaObservacoes=&rdoNivelAcesso=0",
        "&selHipoteseLegal=null&hdnSinIndividual=N&hdnDtaGeracao=01%2F01%2F2026",
        "&txtDescricao=Nova+descricao"
    );
    for (observacao, interessado) in [(true, false), (false, true), (true, true), (false, false)] {
        let (banco, instalacao) = banco_com_cadastro();
        if !observacao {
            banco
                .execute(
                    "UPDATE processo_criado SET observacoes='' WHERE id_procedimento='91'",
                    [],
                )
                .unwrap();
        }
        if !interessado {
            banco
                .execute(
                    "DELETE FROM processo_criado_interessado WHERE id_processo=(
                         SELECT id FROM processo_criado WHERE id_procedimento='91'
                     )",
                    [],
                )
                .unwrap();
        }
        let mut antes = fotografar(&banco, &instalacao);
        let resposta = pedido_direto(&banco, &instalacao, "POST", CORPO);
        assert_eq!(antes.anterior.processos[0].2, ANTERIOR);
        "Nova descricao".clone_into(&mut antes.anterior.processos[0].2);
        antes.observacoes[0].1.clear();
        antes.interessados.retain(|(id, _, _, _)| id != "91");
        let depois = fotografar(&banco, &instalacao);
        assert!(depois.total_changes > antes.total_changes);
        antes.total_changes = depois.total_changes;
        assert!(
            resposta.starts_with("HTTP/1.1 302 "),
            "perfil {observacao}/{interessado}: {resposta}"
        );
        assert_eq!(antes, depois);
    }

    let (banco, instalacao) = banco_com_cadastro();
    let antes = fotografar(&banco, &instalacao);
    let resposta = pedido_direto(&banco, &instalacao, "POST", CORPO_SEM_ASSUNTOS);
    assert!(resposta.starts_with("HTTP/1.1 400 "), "{resposta}");
    assert_eq!(antes, fotografar(&banco, &instalacao));
}

#[test]
fn confirmar_cadastro_preenchido_igual_sem_post() {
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
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["numero"], NUP);
    assert_eq!(json["confirmado"], true);
    assert_eq!(json["alterado"], false);
    assert_eq!(json["alteracao_necessaria"], false);
    let saida_publica = String::from_utf8_lossy(&saida.stdout);
    let erro = String::from_utf8_lossy(&saida.stderr);
    for fragmento in [
        NOME,
        DISTINTA,
        "Linha A",
        "Linha B",
        "Entidade sentinela",
        "Sentinela",
    ] {
        assert!(!saida_publica.contains(fragmento));
        assert!(!erro.contains(fragmento));
    }
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    let preservado = antes == depois;
    assert!(preservado);
}

#[test]
fn ids_do_cadastro_sao_opcionais_e_preservam_homonimos() {
    for (nup, identificados, id_assunto) in [
        (
            NUP,
            serde_json::json!([
                {"id": "021", "nome": NOME},
                {"id": "21", "nome": NOME},
                {"id": "021", "nome": NOME},
                {"id": "020", "nome": DISTINTA}
            ]),
            "21",
        ),
        (
            SENTINELA,
            serde_json::json!([{"id": "022", "nome": "Entidade sentinela"}]),
            "022",
        ),
    ] {
        for pedir_ids in [false, true] {
            let mut args = vec![
                "--json",
                "processo",
                nup,
                "--sem-documentos",
                "--sem-andamentos",
                "--sem-marcadores",
            ];
            if pedir_ids {
                args.push("--ids-propriedades");
            }
            let (saida, _, pedidos, antes, depois) =
                executar_em_bancada(&args, false, false, banco_com_cadastro, fotografar);
            assert_eq!(saida.status.code(), Some(0));
            assert_eq!(antes, depois);
            assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
            assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
            let valor: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
            assert_eq!(valor["numero"], nup);
            let props = &valor["propriedades"];
            if pedir_ids {
                assert_eq!(props["interessados_identificados"], identificados);
                let (codigo, descricao) = if nup == NUP {
                    ("000.01", "Assunto de Ensaio")
                } else {
                    ("000.02", "Sugestão posterior")
                };
                assert_eq!(
                    props["assuntos_identificados"],
                    serde_json::json!([{
                        "id": id_assunto, "codigo": codigo, "descricao": descricao
                    }])
                );
            } else {
                assert!(props.get("interessados_identificados").is_none());
                assert!(props.get("assuntos_identificados").is_none());
            }
            let nomes: Vec<_> = identificados
                .as_array()
                .unwrap()
                .iter()
                .map(|i| &i["nome"])
                .collect();
            assert_eq!(props["interessados"], serde_json::json!(nomes));
        }
    }
}

#[test]
fn ids_do_cadastro_em_texto_e_conflito_sem_propriedades() {
    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &[
            "processo",
            NUP,
            "--ids-propriedades",
            "--sem-documentos",
            "--sem-andamentos",
            "--sem-marcadores",
        ],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(0));
    let texto = String::from_utf8(saida.stdout).unwrap();
    assert!(texto.contains(&format!("interessado ID 021: {NOME}")));
    assert!(texto.contains(&format!("interessado ID 21: {NOME}")));
    assert!(texto.contains("assunto ID 21: 000.01 - Assunto de Ensaio"));
    assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
    assert_eq!(antes, depois);

    let (saida, _, pedidos, antes, depois) = executar_em_bancada(
        &["processo", NUP, "--ids-propriedades", "--sem-propriedades"],
        false,
        false,
        banco_com_cadastro,
        fotografar,
    );
    assert_eq!(saida.status.code(), Some(2));
    assert_eq!(pedidos.len(), 0);
    assert_eq!(antes, depois);
}
