//! WIP RED sintético #876; oráculos da bancada HTTPS.
use super::*;

pub(super) fn foto_auxiliar(db: &Connection) -> Vec<(String, String, String, String, String)> {
    db.prepare("SELECT numero,documento,processo,anotacoes,tipo_documento FROM sim_bloco_item UNION ALL SELECT numero,descricao,grupo,'','' FROM sim_bloco_cadastro_sintetico JOIN sim_bloco_linha USING(origem,cenario,tipo,numero) ORDER BY 1,2")
        .unwrap().query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))
        .unwrap().collect::<Result<_,_>>().unwrap()
}

pub(super) fn confirmar(caso: Caso) -> bool {
    matches!(
        caso,
        Caso::Confirmar
            | Caso::ConfirmarNoop
            | Caso::ActionOutroBloco
            | Caso::SemEfeito
            | Caso::PerdeMembro
            | Caso::DetalheParcial
            | Caso::PerdeWhitespace
            | Caso::DelimitadorDestino
            | Caso::DelimitadorPar
            | Caso::OrigemNaoSintetica
    )
}

pub(super) fn conferir_trilha_e_estado(
    caso: Caso,
    eventos: &[String],
    antes: &[Linha],
    depois: &[Linha],
) {
    assert_eq!(antes.len(), 3);
    if confirmar(caso) {
        let mut esperada = antes.to_vec();
        if matches!(
            caso,
            Caso::Confirmar | Caso::PerdeMembro | Caso::PerdeWhitespace
        ) {
            esperada.insert(
                2,
                (3, "2195".into(), "7".into(), "DESTINO - Área & B".into()),
            );
        }
        assert_eq!(esperada, depois, "{caso:?}: estado SQLite independente");
        if matches!(caso, Caso::OrigemNaoSintetica) {
            assert!(
                eventos.is_empty(),
                "origem não sintética deve falhar antes da rede"
            );
            return;
        }
        let permitidos = [
            "GET /sei/controlador.php acao=procedimento_controlar",
            "GET /sei/controlador.php acao=bloco_assinatura_listar",
            "GET /sei/controlador.php acao=bloco_assinatura_alterar",
            "GET /sei/controlador.php acao=rel_bloco_protocolo_listar",
            "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras",
            "POST /sei/controlador.php acao=bloco_assinatura_alterar",
        ];
        assert!(
            eventos.iter().all(|e| permitidos.contains(&e.as_str())),
            "{caso:?}: {eventos:?}"
        );
        assert!(
            eventos
                .iter()
                .any(|e| e == "GET /sei/controlador.php acao=bloco_assinatura_alterar"),
            "{caso:?}: deve chegar ao cadastro nominal"
        );
        if matches!(
            caso,
            Caso::ConfirmarNoop | Caso::DelimitadorDestino | Caso::DelimitadorPar
        ) {
            assert_eq!(
                eventos
                    .iter()
                    .filter(|e| e.as_str()
                        == "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras")
                    .count(),
                1
            );
        }
        if matches!(caso, Caso::DetalheParcial) {
            assert!(
                eventos
                    .iter()
                    .any(|e| e.ends_with("acao=rel_bloco_protocolo_listar"))
            );
        }
        let mut posts = eventos.iter().enumerate().filter(|(_, e)| {
            e.as_str() == "POST /sei/controlador.php acao=bloco_assinatura_alterar"
        });
        if matches!(
            caso,
            Caso::Confirmar | Caso::SemEfeito | Caso::PerdeMembro | Caso::PerdeWhitespace
        ) {
            let (i, _) = posts.next().expect("POST mutador único");
            assert!(
                eventos[..i]
                    .iter()
                    .any(|e| e.ends_with("acao=rel_bloco_protocolo_listar"))
            );
            assert!(
                eventos[i + 1..]
                    .iter()
                    .any(|e| e.starts_with("GET ") && e.ends_with("acao=bloco_assinatura_alterar"))
            );
            // A perda do membro deve ser descoberta depois do POST; no caso sem efeito, a releitura do cadastro pode falhar antes.
            if !matches!(caso, Caso::SemEfeito) {
                assert!(eventos[i + 1..].iter().any(
                    |e| e.starts_with("GET ") && e.ends_with("acao=rel_bloco_protocolo_listar")
                ));
            }
        }
        assert!(posts.next().is_none(), "sem retry ou POST indevido");
        return;
    }
    assert_eq!(antes, depois, "{caso:?}: estado SQLite independente");
    let permitido = [
        "GET /sei/controlador.php acao=procedimento_controlar",
        "GET /sei/controlador.php acao=bloco_assinatura_listar",
        "GET /sei/controlador.php acao=bloco_assinatura_alterar",
        "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras",
    ];
    assert!(
        eventos.iter().all(|e| permitido.contains(&e.as_str())),
        "{caso:?}: {eventos:?}"
    );
    let consulta = eventos.iter().filter(|e| e.starts_with("POST ")).count();
    let esperada = matches!(
        caso,
        Caso::Novo | Caso::Noop | Caso::Ausente | Caso::Ambiguo
    );
    assert_eq!(consulta, usize::from(esperada), "{caso:?}");
    // Cada cenário distingue as etapas alcançadas, sem fixar ordem ou
    // multiplicidade dos GETs. A allowlist e o POST único seguem separados.
    let etapas_esperadas = match caso {
        Caso::SemPara => [false, false, false],
        Caso::OrigemErrada => [true, false, false],
        Caso::SemLink => [true, true, false],
        _ => [true, true, true],
    };
    for (etapa, esperada) in permitido[..3].iter().zip(etapas_esperadas) {
        assert_eq!(
            eventos.iter().any(|e| e.as_str() == *etapa),
            esperada,
            "{caso:?}: etapa {etapa}"
        );
    }
    if matches!(caso, Caso::SemPara) {
        assert_eq!(eventos, &[] as &[String]);
    }
}

pub(super) fn conferir_saida(caso: Caso, saida: &std::process::Output) {
    if matches!(
        caso,
        Caso::Novo | Caso::Noop | Caso::Confirmar | Caso::ConfirmarNoop
    ) {
        assert!(
            saida.status.success(),
            "{caso:?}: {}",
            String::from_utf8_lossy(&saida.stderr)
        );
        let valor: Value = serde_json::from_slice(&saida.stdout).unwrap();
        let noop = matches!(caso, Caso::Noop | Caso::ConfirmarNoop);
        let alterado = matches!(caso, Caso::Confirmar);
        // Recibo e prévia descrevem o mesmo pré-estado; a foto SQL
        // e a trilha HTTPS verificam o pós-estado independentemente.
        assert_eq!(
            valor,
            json!({
                "bloco":"2195", "unidade":"ORIGEM",
                "destino": if noop { json!({"id":"007","nome":"Anterior &\u{a0}B"}) } else { json!({"id":"7","nome":"DESTINO - Área & B"}) },
                "atuais":[{"id":"007","nome":"Anterior &\u{a0}B"},{"id":"9","nome":"Outra"}],
                "ja_associada":noop,"mudaria":!noop,"alterado":alterado
            })
        );
    } else if confirmar(caso) {
        assert_eq!(saida.status.code(), Some(1), "{caso:?}");
        assert!(saida.stdout.is_empty(), "{caso:?}: sem recibo de sucesso");
        assert!(
            !saida.stderr.is_empty(),
            "{caso:?}: diagnóstico obrigatório"
        );
    } else if matches!(caso, Caso::SemPara) {
        assert_eq!(saida.status.code(), Some(2));
    } else {
        assert_eq!(saida.status.code(), Some(1), "{caso:?}");
        assert_eq!(saida.stdout, Vec::<u8>::new());
        let erro = match caso {
            Caso::SemLink => "LinkDeBlocosAusente",
            Caso::OutroBloco => "Identidade",
            Caso::SemDeclaracao => "AutocompleteNaoDeclarado",
            Caso::Ausente => "DestinoNaoOferecido",
            Caso::Ambiguo => "DestinoAmbiguo",
            Caso::OrigemErrada => "UnidadeInesperada",
            _ => unreachable!(),
        };
        assert!(
            String::from_utf8_lossy(&saida.stderr).contains(erro),
            "{caso:?}"
        );
    }
}

// Este ramo só é chamado se o nominal falha. O caso continua RED; no GREEN
// o mesmo teste exige recibo, POST único, releitura e foto do pós-estado.
pub(super) fn conferir_red_causal(
    saida: &std::process::Output,
    eventos: &[String],
    antes: &[Linha],
    depois: &[Linha],
    sem_escrita_sql: bool,
) {
    eprintln!("nominal: trilha={eventos:?}; SQL sem escrita={sem_escrita_sql}");
    assert_eq!(saida.status.code(), Some(1), "RED não causal: exit");
    assert!(saida.stdout.is_empty(), "RED não causal: recibo inesperado");
    assert!(
        String::from_utf8_lossy(&saida.stderr).contains("ConfirmacaoDestinoNaoImplementada"),
        "RED não causal: diagnóstico"
    );
    let previa = [
        "GET /sei/controlador.php acao=procedimento_controlar",
        "GET /sei/controlador.php acao=bloco_assinatura_listar",
        "GET /sei/controlador.php acao=bloco_assinatura_alterar",
        "POST /sei/controlador_ajax.php acao_ajax=unidade_auto_completar_outras",
    ];
    assert!(
        eventos.iter().map(String::as_str).eq(previa),
        "RED não causal: trilha"
    );
    assert_eq!(antes.len(), 3, "RED não causal: semeadura");
    assert_eq!(antes, depois, "RED não causal: destinos");
    // total_changes inclui alterações SQL revertidas por transação. A foto
    // auxiliar já foi conferida na thread do servidor antes do join.
    assert!(sem_escrita_sql, "RED não causal: houve escrita SQL");
}
