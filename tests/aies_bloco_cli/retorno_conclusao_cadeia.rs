use super::*;

#[test]
fn retorno_integral_concluir_reabrir_e_redistribuir_cli() {
    let (mut db, i) = preparar();
    let membros = detalhe(&db, &i, CENARIO);
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap();
    let flags = |db: &Connection| -> i64 {
        db.query_row(
            "SELECT coalesce(sum(retornado),0) FROM sim_bloco_vinculo_sintetico
             WHERE (origem,gerador,tipo,numero)=(?1,?2,'assinatura',?3)",
            rusqlite::params![ORIGEM, CENARIO, ALVO],
            |r| r.get(0),
        )
        .unwrap()
    };
    for _ in 0..2 {
        db = executar(db, &i, CENARIO, "GERADORA", "disponibilizar", 10);
        db = recusar_acrescimo(db, &i);
        for receptor in ["a", "b"] {
            assert_eq!(lista(&db, &i, receptor).linhas[0].estado, "Recebido");
            assert_eq!(detalhe(&db, &i, receptor), membros);
        }
        db = executar(db, &i, "a", "A", "devolver", 7);
        let concluir = [
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "concluir",
            ALVO,
            "--confirmar",
        ];
        let (novo, saida, pedidos) = executar_cli(db, &i, CENARIO, &concluir, 2);
        db = novo;
        assert_eq!(saida.status.code(), Some(1));
        assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
        assert_eq!(flags(&db), 1);
        db = executar(db, &i, "b", "B", "devolver", 7);
        assert_eq!(lista(&db, &i, CENARIO).linhas[0].estado, "Retornado");
        db = recusar_acrescimo(db, &i);
        let (novo, saida, _) = executar_cli(db, &i, CENARIO, &concluir, 6);
        db = novo;
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(json(&saida)["bloco"]["estado"], "Concluído");
        assert_eq!(flags(&db), 2);
        let reabrir = [
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "reabrir",
            ALVO,
            "--confirmar",
        ];
        let (novo, saida, pedidos) = executar_cli(db, &i, CENARIO, &reabrir, 6);
        db = novo;
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        assert_eq!(json(&saida)["bloco"]["estado"], "Gerado");
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.contains("acao=bloco_assinatura_reabrir_sintetico"))
                .count(),
            1
        );
        assert_eq!(flags(&db), 0);
        assert_eq!(detalhe(&db, &i, CENARIO), membros);
        assert_eq!(
            iesei::bloco_destino_sintetico::ler(&db, &i, CENARIO, ALVO).unwrap(),
            cadastro
        );
        for receptor in ["a", "b"] {
            assert!(lista(&db, &i, receptor).linhas.is_empty());
            assert_eq!(detalhe(&db, &i, receptor), None);
        }
    }
    acrescentar_apos_reabrir(db, &i);
}

fn acrescentar_apos_reabrir(db: Connection, i: &Instalacao) {
    use iesei::grupos_envio::{self, Escopo, Membro};
    grupos_envio::semear(
        &db,
        Escopo {
            instalacao: i,
            cenario: CENARIO,
            unidade: "GERADORA",
        },
        &[Membro {
            id: "10".into(),
            nome: "C - Terceira".into(),
        }],
    )
    .unwrap();
    let mut esperado = iesei::bloco_destino_sintetico::ler(&db, i, CENARIO, ALVO)
        .unwrap()
        .unwrap();
    esperado
        .destinos
        .push(iesei::bloco_destino_sintetico::Destino {
            id: "10".into(),
            nome: "C - Terceira".into(),
        });
    let listas = [CENARIO, "a", "b"].map(|c| lista(&db, i, c));
    let membros = detalhe(&db, i, CENARIO);
    let args = [
        "--json",
        "--unidade",
        "GERADORA",
        "bloco",
        "alterar",
        ALVO,
        "--para",
        "C",
        "--confirmar",
    ];
    let (db, saida, pedidos) = executar_cli(db, i, CENARIO, &args, 10);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert_eq!(json(&saida)["alterado"], true);
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.starts_with("POST /sei/controlador.php?"))
            .count(),
        1
    );
    assert_eq!(
        iesei::bloco_destino_sintetico::ler(&db, i, CENARIO, ALVO).unwrap(),
        Some(esperado)
    );
    assert_eq!(detalhe(&db, i, CENARIO), membros);
    assert_eq!([CENARIO, "a", "b"].map(|c| lista(&db, i, c)), listas);
}

fn recusar_acrescimo(mut db: Connection, i: &Instalacao) -> Connection {
    let cadastro = iesei::bloco_destino_sintetico::ler(&db, i, CENARIO, ALVO).unwrap();
    let membros = detalhe(&db, i, CENARIO);
    let listas = [CENARIO, "a", "b"].map(|c| lista(&db, i, c));
    for confirmar in [false, true] {
        let mut args = vec![
            "--json",
            "--unidade",
            "GERADORA",
            "bloco",
            "alterar",
            ALVO,
            "--para",
            "C",
        ];
        if confirmar {
            args.push("--confirmar");
        }
        let (novo, saida, pedidos) = executar_cli(db, i, CENARIO, &args, 2);
        db = novo;
        assert_eq!(saida.status.code(), Some(1));
        assert!(saida.stdout.is_empty());
        assert!(String::from_utf8_lossy(&saida.stderr).contains("EstadoNaoGerado"));
        assert!(pedidos.iter().all(|p| p.starts_with("GET ")));
        assert_eq!(
            iesei::bloco_destino_sintetico::ler(&db, i, CENARIO, ALVO).unwrap(),
            cadastro
        );
        assert_eq!(detalhe(&db, i, CENARIO), membros);
        assert_eq!([CENARIO, "a", "b"].map(|c| lista(&db, i, c)), listas);
    }
    db
}
