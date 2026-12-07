//! Prévia do tipo cadastral: CLI real, anti-IES e SQLite sintético.
use super::*;

const OUTRO: &str = "Outro tipo";

fn banco_com_tipos() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_processo();
    for (id, nome) in [
        ("013", OUTRO),
        ("13", "Outro tipo distinto"),
        ("14", "Ambíguo"),
        ("15", "Ambíguo"),
    ] {
        criacao_processo::registrar(
            &banco,
            &instalacao,
            CENARIO,
            &TipoDeProcesso {
                id: id.into(),
                nome: nome.into(),
                id_assunto: "22".into(),
                assunto: "000.02 - Outro assunto".into(),
            },
        )
        .unwrap();
    }
    (banco, instalacao)
}

#[test]
fn previa_tipo_exato_preserva_cadastro_sem_post() {
    for (nome, id, necessario) in [
        (TIPO, "12", false),
        (OUTRO, "013", true),
        ("Outro tipo distinto", "13", true),
    ] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &["--json", "processo", "alterar", NUP, "--tipo", nome],
            false,
            false,
            banco_com_tipos,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["numero"], NUP);
        assert_eq!(json["id_procedimento"], "91");
        assert_eq!(json["tipo_anterior"], format!("12#{TIPO}"));
        assert_eq!(json["tipo_pedido"], format!("{id}#{nome}"));
        assert_eq!(json["alteracao_necessaria"], necessario);
        assert_eq!(json["alterado"], false);
        assert_eq!(json["confirmado"], false);
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn previa_tipo_ausente_ou_ambiguo_recusa_sem_post() {
    for nome in ["Ausente", "Ambíguo", "outro tipo"] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &["--json", "processo", "alterar", NUP, "--tipo", nome],
            false,
            false,
            banco_com_tipos,
            observar,
        );
        assert_eq!(saida.status.code(), Some(1));
        assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
        assert!(pedidos.iter().all(|p| !p.starts_with("POST ")));
        assert_eq!(antes, depois);
    }
}

#[test]
fn confirmar_tipo_recarrega_salva_e_rele_cadastro() {
    for (nome, id) in [(TIPO, "12"), (OUTRO, "013"), ("Outro tipo distinto", "13")] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                "--tipo",
                nome,
                "--confirmar",
            ],
            false,
            false,
            banco_com_tipos,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["tipo_anterior"], format!("12#{TIPO}"));
        assert_eq!(json["tipo_pedido"], format!("{id}#{nome}"));
        assert_eq!(json["confirmado"], true);
        assert_eq!(json["alterado"], id != "12");
        let posts: Vec<_> = pedidos
            .iter()
            .filter(|p| p.starts_with("POST "))
            .map(String::as_str)
            .collect();
        if id == "12" {
            assert!(posts.is_empty());
        } else {
            assert_eq!(
                posts,
                [
                    "POST procedimento_alterar 200",
                    "POST procedimento_alterar 302"
                ]
            );
            let salvar = pedidos
                .iter()
                .position(|p| p == "POST procedimento_alterar 302")
                .unwrap();
            assert!(
                pedidos[salvar + 1..]
                    .iter()
                    .any(|p| p == "GET procedimento_alterar 200")
            );
        }
        let mut esperado = antes;
        esperado.id_tipo = id.to_owned();
        esperado.tipo = nome.to_owned();
        assert_eq!(depois, esperado);
    }
}

fn banco_restrito_com_listas() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_com_tipos();
    banco
        .execute_batch(
            "UPDATE processo_criado SET nivel=1, hipotese_id='031', hipotese_nome='Base A'
             WHERE id_procedimento='91';
             INSERT INTO processo_criado_interessado (id_processo, posicao, id_interessado, nome)
             SELECT id, 0, '021', 'Pessoa A' FROM processo_criado WHERE id_procedimento='91';
             INSERT INTO processo_criado_assunto (id_processo, posicao, id_assunto, assunto)
             SELECT id, 1, '022', '000.02 - Manual' FROM processo_criado WHERE id_procedimento='91';",
        )
        .unwrap();
    banco
        .execute(
            "UPDATE processo_criado SET observacoes=?1 WHERE id_procedimento='91'",
            ["Linha A\r\nLinha B"],
        )
        .unwrap();
    (banco, instalacao)
}

#[test]
fn confirmar_tipo_restrito_preserva_listas_e_hipotese() {
    let (saida, _, pedidos, mut antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--tipo",
            OUTRO,
            "--confirmar",
        ],
        false,
        false,
        banco_restrito_com_listas,
        observar,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(antes.nivel, 1);
    assert_eq!(antes.hipotese_id.as_deref(), Some("031"));
    assert_eq!(antes.assuntos.len(), 2);
    assert_eq!(antes.interessados.len(), 1);
    antes.id_tipo = "013".to_owned();
    antes.tipo = OUTRO.to_owned();
    assert_eq!(antes, depois);
}

// A mesma fixture restrita usada na alteração de tipo permite confirmar
// textos sem perder a hipótese legal nem as associações.
#[test]
fn confirmar_textos_restritos_preserva_cadastro() {
    for (flag, pedida, mudou) in [
        ("--especificacao", "Nova descrição", true),
        ("--especificacao", ANTERIOR, false),
        ("--observacao", "Nova linha\nOutra", true),
        ("--observacao", "", true),
        ("--observacao", "Linha A\nLinha B", false),
    ] {
        let (saida, _, pedidos, mut antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                flag,
                pedida,
                "--confirmar",
            ],
            false,
            false,
            banco_restrito_com_listas,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["numero"], NUP);
        assert_eq!(json["id_procedimento"], "91");
        assert_eq!(json["confirmado"], true);
        assert_eq!(json["alterado"], mudou);
        let posts: Vec<_> = pedidos
            .iter()
            .filter(|p| p.starts_with("POST "))
            .map(String::as_str)
            .collect();
        if mudou {
            assert_eq!(posts, ["POST procedimento_alterar 302"]);
            let salvar = pedidos
                .iter()
                .position(|p| p == "POST procedimento_alterar 302")
                .unwrap();
            assert!(
                pedidos[salvar + 1..]
                    .iter()
                    .any(|p| p == "GET procedimento_alterar 200")
            );
        } else {
            assert!(posts.is_empty());
        }
        assert_eq!(antes.nivel, 1);
        assert_eq!(antes.hipotese_id.as_deref(), Some("031"));
        assert_eq!(antes.hipotese_nome.as_deref(), Some("Base A"));
        assert_eq!(antes.assuntos.len(), 2);
        assert_eq!(antes.interessados.len(), 1);
        if flag == "--especificacao" {
            antes.especificacao = pedida.to_owned();
        } else if mudou {
            antes.observacoes = pedida.replace('\n', "\r\n");
        }
        assert_eq!(antes, depois);
    }
}

fn banco_restrito_um_assunto() -> (Connection, Instalacao) {
    let (banco, instalacao) = banco_restrito_com_listas();
    banco
        .execute(
            "DELETE FROM processo_criado_assunto WHERE id_assunto='022'
             AND id_processo IN (SELECT id FROM processo_criado WHERE id_procedimento='91')",
            [],
        )
        .unwrap();
    (banco, instalacao)
}

#[test]
fn confirmar_listas_restritas_preserva_cadastro() {
    for (flag, pedida) in [
        ("--retirar-interessado", "021"),
        ("--incluir-interessado", "Entidade sentinela"),
        ("--retirar-assunto", "022"),
        ("--incluir-assunto", "000.02"),
    ] {
        let fixture = if flag == "--incluir-assunto" {
            banco_restrito_um_assunto
        } else {
            banco_restrito_com_listas
        };
        let (saida, _, pedidos, mut antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                flag,
                pedida,
                "--confirmar",
            ],
            false,
            false,
            fixture,
            observar,
        );
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["confirmado"], true);
        assert_eq!(json["alterado"], true);
        let posts: Vec<_> = pedidos
            .iter()
            .filter(|p| p.starts_with("POST procedimento_alterar "))
            .map(String::as_str)
            .collect();
        assert_eq!(posts, ["POST procedimento_alterar 302"]);
        let salvar = pedidos
            .iter()
            .position(|p| p == "POST procedimento_alterar 302")
            .unwrap();
        assert!(
            pedidos[salvar + 1..]
                .iter()
                .any(|p| p == "GET procedimento_alterar 200")
        );
        assert_eq!(antes.nivel, 1);
        assert_eq!(antes.hipotese_id.as_deref(), Some("031"));
        assert_eq!(antes.hipotese_nome.as_deref(), Some("Base A"));
        match flag {
            "--retirar-interessado" => antes.interessados.retain(|i| i.id != "021"),
            "--incluir-interessado" => {
                antes
                    .interessados
                    .push(criacao_processo::InteressadoDoProcesso {
                        id: "022".into(),
                        nome: "Entidade sentinela".into(),
                    });
            }
            "--retirar-assunto" => antes.assuntos.retain(|a| a.id != "022"),
            "--incluir-assunto" => antes.assuntos.push(criacao_processo::AssuntoDoProcesso {
                id: "022".into(),
                rotulo: "000.02 - Sugestão posterior".into(),
            }),
            _ => unreachable!(),
        }
        assert_eq!(antes, depois);
    }
}

#[test]
fn listas_restritas_noop_e_ultimo_assunto_nao_gravam() {
    for (flag, pedida, codigo) in [
        ("--retirar-interessado", "999", 0),
        ("--incluir-interessado", "Entidade & <A> + %", 1),
        ("--retirar-assunto", "21", 1),
    ] {
        let (saida, _, pedidos, antes, depois) = executar_em_bancada(
            &[
                "--json",
                "processo",
                "alterar",
                NUP,
                flag,
                pedida,
                "--confirmar",
            ],
            false,
            false,
            banco_restrito_um_assunto,
            observar,
        );
        assert_eq!(saida.status.code(), Some(codigo), "{pedidos:?}");
        assert!(
            pedidos
                .iter()
                .all(|p| !p.starts_with("POST procedimento_alterar "))
        );
        assert_eq!(antes, depois);
    }
}

#[test]
fn confirmar_textos_juntos_restrito_preserva_listas_e_hipotese() {
    let (saida, _, pedidos, mut antes, depois) = executar_em_bancada(
        &[
            "--json",
            "processo",
            "alterar",
            NUP,
            "--especificacao",
            "Nova descrição",
            "--observacao",
            "Nova linha\nOutra",
            "--confirmar",
        ],
        false,
        false,
        banco_restrito_com_listas,
        observar,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(antes.nivel, 1);
    assert_eq!(antes.assuntos.len(), 2);
    assert_eq!(antes.interessados.len(), 1);
    let posts: Vec<_> = pedidos
        .iter()
        .filter(|p| p.starts_with("POST "))
        .map(String::as_str)
        .collect();
    assert_eq!(posts, ["POST procedimento_alterar 302"]);
    let salvar = pedidos
        .iter()
        .position(|p| p == "POST procedimento_alterar 302")
        .unwrap();
    assert!(
        pedidos[salvar + 1..]
            .iter()
            .any(|p| p == "GET procedimento_alterar 200")
    );
    let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(json["especificacao_anterior"], ANTERIOR);
    assert_eq!(json["especificacao_pedida"], "Nova descrição");
    assert_eq!(json["observacao_anterior"], "Linha A\nLinha B");
    assert_eq!(json["observacao_pedida"], "Nova linha\nOutra");
    assert_eq!(json["confirmado"], true);
    assert_eq!(json["alterado"], true);
    "Nova descrição".clone_into(&mut antes.especificacao);
    "Nova linha\r\nOutra".clone_into(&mut antes.observacoes);
    assert_eq!(antes, depois);
}

#[test]
fn tipo_e_especificacao_em_um_salvar() {
    for (nome, id, texto, confirmar) in [
        (OUTRO, "013", "Nova descrição", false),
        (OUTRO, "013", "Nova descrição", true),
        (OUTRO, "013", ANTERIOR, true),
        (TIPO, "12", "Nova descrição", true),
        (TIPO, "12", ANTERIOR, true),
    ] {
        let mut args = vec![
            "--json",
            "processo",
            "alterar",
            NUP,
            "--tipo",
            nome,
            "--especificacao",
            texto,
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (saida, _, pedidos, mut antes, depois) =
            executar_em_bancada(&args, false, false, banco_restrito_com_listas, observar);
        assert_eq!(
            saida.status.code(),
            Some(0),
            "stderr={} pedidos={pedidos:?}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
        assert_eq!(json["tipo_anterior"], format!("12#{TIPO}"));
        assert_eq!(json["tipo_pedido"], format!("{id}#{nome}"));
        assert_eq!(json["especificacao_anterior"], ANTERIOR);
        assert_eq!(json["especificacao_pedida"], texto);
        let necessaria = id != "12" || texto != ANTERIOR;
        assert_eq!(json["alteracao_necessaria"], necessaria);
        assert_eq!(json["confirmado"], confirmar);
        assert_eq!(json["alterado"], confirmar && necessaria);
        let posts: Vec<_> = pedidos
            .iter()
            .filter(|p| p.starts_with("POST "))
            .map(String::as_str)
            .collect();
        if confirmar && necessaria {
            if id == "12" {
                assert_eq!(posts, ["POST procedimento_alterar 302"]);
            } else {
                assert_eq!(
                    posts,
                    [
                        "POST procedimento_alterar 200",
                        "POST procedimento_alterar 302"
                    ]
                );
            }
            let salvar = pedidos
                .iter()
                .position(|p| p == "POST procedimento_alterar 302")
                .unwrap();
            assert!(
                pedidos[salvar + 1..]
                    .iter()
                    .any(|p| p == "GET procedimento_alterar 200")
            );
            antes.id_tipo = id.to_owned();
            antes.tipo = nome.to_owned();
            antes.especificacao = texto.to_owned();
        } else {
            assert!(posts.is_empty());
        }
        assert_eq!(antes, depois);
    }
}
