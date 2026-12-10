use super::*;

fn conferir_indice_aquecido(pasta: &Pasta, oferta_historico_esperada: bool) {
    let diretorio = pasta.0.join("indice");
    assert!(diretorio.exists(), "pasta privada do índice não foi criada");
    assert_eq!(
        fs::metadata(&diretorio).unwrap().permissions().mode() & 0o777,
        0o700,
        "pasta do índice não foi criada com permissão privada"
    );
    let caminho = diretorio.join("ies.sqlite3");
    assert!(caminho.exists(), "SQLite local não foi criado");
    let banco = Connection::open(caminho).unwrap();
    let (id_processo, id_documento): (String, String) = banco
        .query_row(
            "SELECT id_procedimento, id_documento FROM documento \
             WHERE origem=?1 AND numero_sei=?2",
            [ORIGEM, DOC],
            |linha| Ok((linha.get(0)?, linha.get(1)?)),
        )
        .unwrap();
    assert_eq!(id_processo, "7");
    assert_eq!(id_documento, "42");
    let arvore_guardada: i64 = banco
        .query_row(
            "SELECT count(*) FROM link_assinado \
             WHERE origem=?1 AND unidade='110000001' \
             AND acao='procedimento_visualizar'",
            [ORIGEM],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(
        arvore_guardada, 1,
        "árvore não foi guardada na unidade da URL de Controle"
    );
    let oferta_historico: i64 = banco
        .query_row(
            "SELECT count(*) FROM link_assinado \
             WHERE origem=?1 AND unidade='110000001' \
             AND acao='documento_versao_listar'",
            [ORIGEM],
            |linha| linha.get(0),
        )
        .unwrap();
    assert_eq!(oferta_historico, i64::from(oferta_historico_esperada));
    let trabalho: String = banco
        .query_row(
            "SELECT url FROM link_assinado \
             WHERE origem=?1 AND unidade='110000001' \
             AND acao='procedimento_trabalhar' AND objeto='7'",
            [ORIGEM],
            |linha| linha.get(0),
        )
        .unwrap();
    assert!(trabalho.contains("infra_sistema=100000100"));
    assert!(trabalho.contains("infra_unidade_atual=110000001"));
}

fn preparar_processo(pasta: &Pasta) {
    let (mut banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 0, false);
    registrar_processo_do_documento(&banco, &instalacao);
    iesei::processos::guardar(
        &mut banco,
        &instalacao,
        CENARIO,
        &iesei::processos::ProcessoSimulado {
            id: "7".into(),
            numero: NUP_DO_DOCUMENTO.into(),
            unidade_origem: "TESTE".into(),
            aberto_em: vec!["TESTE".into()],
            anotacao_origem: None,
            destinos: vec![],
        },
    )
    .unwrap();
    drop(banco);
}

fn conferir_leituras(args: &[&str], quente_esperada: usize, remover_oferta: bool) {
    let pasta = Pasta::nova();
    if args.contains(&"--processo") {
        preparar_processo(&pasta);
    }
    let mut frios = args.to_vec();
    frios.extend(["__indice", "__eventos", "__medir"]);
    let fria = executar(&pasta, &frios, 16);
    assert_eq!(
        fria.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&fria.stderr)
    );
    let eventos_frios = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    conferir_indice_aquecido(&pasta, true);
    if remover_oferta {
        let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
        banco
            .execute(
                "DELETE FROM link_assinado WHERE origem=?1 \
                 AND unidade='110000001' AND acao='documento_versao_listar'",
                [ORIGEM],
            )
            .unwrap();
    }

    let quente = executar(&pasta, &frios, 16);
    let eventos_quentes = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        quente.status.code(),
        Some(0),
        "{}; eventos frios: {eventos_frios}; eventos quentes: {eventos_quentes}",
        String::from_utf8_lossy(&quente.stderr),
    );

    let mut sem_indice = args.to_vec();
    sem_indice.extend(["__sem_indice", "__eventos", "__medir"]);
    let sem_indice = executar(&pasta, &sem_indice, 16);
    assert_eq!(
        sem_indice.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&sem_indice.stderr)
    );
    let eventos_sem_indice = fs::read_to_string(pasta.0.join("eventos")).unwrap();

    let fria = json(&fria);
    let quente = json(&quente);
    let sem_indice = json(&sem_indice);
    for campo in ["numero", "processo", "versoes", "versao_atual", "total"] {
        assert_eq!(fria[campo], quente[campo], "campo quente {campo}");
        assert_eq!(fria[campo], sem_indice[campo], "campo sem índice {campo}");
    }
    assert_eq!(fria["requisicoes"], 5);
    assert_eq!(quente["requisicoes"], quente_esperada);
    assert_eq!(sem_indice["requisicoes"], 5);
    assert_eq!(eventos_frios, eventos_sem_indice);
    let eventos_quentes: Vec<_> = eventos_quentes.lines().collect();
    assert_eq!(eventos_quentes.len(), quente_esperada);
    assert_eq!(eventos_quentes.last(), Some(&"GET documento_versao_listar"));
    if args.contains(&"--unidade") && remover_oferta {
        assert_eq!(
            eventos_quentes
                .iter()
                .filter(|e| **e == "GET procedimento_visualizar")
                .count(),
            1
        );
        assert!(eventos_quentes.contains(&"GET procedimento_trabalhar"));
    } else if remover_oferta {
        assert_eq!(
            eventos_quentes,
            ["GET procedimento_visualizar", "GET documento_versao_listar"]
        );
    } else {
        assert_eq!(eventos_quentes, ["GET documento_versao_listar"]);
    }
    if let Some(posicao) = frios.iter().position(|arg| *arg == "--unidade") {
        frios[posicao + 1] = "OUTRA";
        let recusada = executar(&pasta, &frios, 16);
        let trilha = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert!(!recusada.status.success(), "{trilha}");
        assert!(!trilha.contains("GET documento_versao_listar"), "{trilha}");
    }
}

#[test]
fn cli_lista_versoes_em_duas_requisicoes_com_arvore_guardada() {
    conferir_leituras(&["--json", "documento", "listar-versoes", DOC], 2, true);
}

#[test]
fn cli_repeticao_lista_versoes_reusa_oferta_confirmada() {
    conferir_leituras(&["--json", "documento", "listar-versoes", DOC], 1, false);
}

#[test]
fn cli_lista_versoes_com_unidade_e_reusa_a_lista_confirmada() {
    conferir_leituras(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "listar-versoes",
            DOC,
        ],
        1,
        false,
    );
}

#[test]
fn cli_lista_versoes_com_unidade_e_processo_explicitos() {
    conferir_leituras(
        &[
            "--json",
            "--unidade",
            "TESTE",
            "documento",
            "--processo",
            NUP_DO_DOCUMENTO,
            "listar-versoes",
            DOC,
        ],
        1,
        false,
    );
}

#[test]
fn jornada_processo_aberto_reusa_oferta_fresca_da_barra_documental() {
    fn medir(com_indice: bool) -> (Vec<String>, Vec<String>, Value) {
        let pasta = Pasta::nova();
        preparar_processo(&pasta);
        let mut abrir = vec![
            "--json",
            "processo",
            NUP_DO_DOCUMENTO,
            "--sem-andamentos",
            "--sem-propriedades",
            "--sem-marcadores",
            "__eventos",
            "__medir",
        ];
        abrir.push(if com_indice {
            "__indice"
        } else {
            "__sem_indice"
        });
        let abertura = executar(&pasta, &abrir, 16);
        assert_eq!(
            abertura.status.code(),
            Some(0),
            "abertura do processo: {}",
            String::from_utf8_lossy(&abertura.stderr)
        );
        let eventos_abertura: Vec<String> = fs::read_to_string(pasta.0.join("eventos"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        if com_indice {
            let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
            let documentos: i64 = banco
                .query_row(
                    "SELECT count(*) FROM documento WHERE origem=?1",
                    [ORIGEM],
                    |r| r.get(0),
                )
                .unwrap();
            let ofertas: i64 = banco
                .query_row(
                    "SELECT count(*) FROM link_assinado WHERE origem=?1 AND acao='documento_versao_listar'",
                    [ORIGEM],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(
                (documentos, ofertas),
                (1, 1),
                "preparação={} eventos da abertura={eventos_abertura:?}",
                eventos_abertura.len()
            );
            let url: String = banco
                .query_row(
                    "SELECT url FROM link_assinado WHERE origem=?1 AND unidade='110000001' \
                     AND acao='documento_versao_listar' AND objeto='versoes:7:42'",
                    [ORIGEM],
                    |linha| linha.get(0),
                )
                .unwrap();
            assert!(url.contains("id_procedimento=7"));
            assert!(url.contains("id_documento=42"));
            assert!(url.contains("infra_sistema=100000100"));
            assert!(url.contains("infra_unidade_atual=110000001"));
        }

        let mut listar = vec![
            "--json",
            "documento",
            "listar-versoes",
            DOC,
            "__eventos",
            "__medir",
        ];
        listar.push(if com_indice {
            "__indice"
        } else {
            "__sem_indice"
        });
        let lista = executar(&pasta, &listar, 16);
        assert_eq!(
            lista.status.code(),
            Some(0),
            "histórico: {}",
            String::from_utf8_lossy(&lista.stderr)
        );
        let eventos_lista: Vec<String> = fs::read_to_string(pasta.0.join("eventos"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        let lista_json = json(&lista);
        assert_eq!(lista_json["numero"], DOC);
        assert_eq!(lista_json["processo"], NUP_DO_DOCUMENTO);
        assert_eq!(lista_json["total"], 2);
        (eventos_abertura, eventos_lista, lista_json)
    }

    let frio = medir(false);
    let quente = medir(true);
    assert_eq!(frio.0, quente.0, "a preparação deve ser equivalente");
    assert_eq!(frio.1.len(), 5, "sem índice: histórico frio");
    assert_eq!(quente.1.len(), 1, "índice: só o GET fresco do histórico");
    assert_eq!(quente.1, vec!["GET documento_versao_listar".to_owned()]);
    for campo in ["numero", "processo", "versoes", "versao_atual", "total"] {
        assert_eq!(frio.2[campo], quente.2[campo], "resultado {campo}");
    }
    eprintln!(
        "A/B documento listar-versoes: preparação={} GETs nos dois cenários; leitura posterior {} → {} GETs",
        frio.0.len(),
        frio.1.len(),
        quente.1.len()
    );
}
