use super::*;

fn conferir_indice_aquecido(pasta: &Pasta) {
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
}

fn conferir_trabalho_guardado_com_unidade(pasta: &Pasta) {
    let banco = Connection::open(pasta.0.join("indice").join("ies.sqlite3")).unwrap();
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

fn conferir_leituras(args: &[&str], quente_esperada: usize) {
    let pasta = Pasta::nova();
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
    conferir_indice_aquecido(&pasta);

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
    assert_eq!(
        eventos_quentes
            .iter()
            .filter(|e| **e == "GET procedimento_visualizar")
            .count(),
        1
    );
    if args.contains(&"--unidade") {
        assert!(eventos_quentes.contains(&"GET procedimento_trabalhar"));
    } else {
        assert_eq!(
            eventos_quentes,
            ["GET procedimento_visualizar", "GET documento_versao_listar"]
        );
    }
}

#[test]
fn cli_lista_versoes_em_duas_requisicoes_com_arvore_guardada() {
    conferir_leituras(&["--json", "documento", "listar-versoes", DOC], 2);
}

#[test]
fn cli_lista_versoes_com_unidade_e_confere_a_tela_de_trabalho() {
    let leitura = [
        "--json",
        "--unidade",
        "TESTE",
        "documento",
        "listar-versoes",
        DOC,
    ];
    let fria_pasta = Pasta::nova();
    let mut args_frias = leitura.to_vec();
    args_frias.extend(["__indice", "__eventos", "__medir"]);
    let fria = executar(&fria_pasta, &args_frias, 16);
    assert_eq!(
        fria.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&fria.stderr)
    );
    let eventos_frios = fs::read_to_string(fria_pasta.0.join("eventos")).unwrap();
    let fria = json(&fria);
    assert_eq!(fria["requisicoes"], 5);
    conferir_indice_aquecido(&fria_pasta);

    let quente_pasta = Pasta::nova();
    let semente = [
        "--json",
        "--unidade",
        "TESTE",
        "processo",
        "00001.000001/2026-01",
        "--sem-andamentos",
        "--sem-documentos",
        "--sem-propriedades",
        "--sem-marcadores",
        "__indice",
        "__medir",
    ];
    let semente = executar(&quente_pasta, &semente, 16);
    assert_eq!(
        semente.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&semente.stderr)
    );
    conferir_indice_aquecido(&quente_pasta);
    conferir_trabalho_guardado_com_unidade(&quente_pasta);

    let mut args_quentes = leitura.to_vec();
    args_quentes.extend(["__indice", "__eventos", "__medir"]);
    let quente = executar(&quente_pasta, &args_quentes, 16);
    assert_eq!(
        quente.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&quente.stderr)
    );
    let eventos_quentes = fs::read_to_string(quente_pasta.0.join("eventos")).unwrap();
    let quente = json(&quente);
    assert_eq!(quente["requisicoes"], 3);
    assert_eq!(
        eventos_quentes.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_versao_listar"
        ]
    );

    let mut args_sem_indice = leitura.to_vec();
    args_sem_indice.extend(["__sem_indice", "__eventos", "__medir"]);
    let sem_indice = executar(&quente_pasta, &args_sem_indice, 16);
    assert_eq!(
        sem_indice.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&sem_indice.stderr)
    );
    let eventos_sem_indice = fs::read_to_string(quente_pasta.0.join("eventos")).unwrap();
    let sem_indice = json(&sem_indice);
    for campo in ["numero", "processo", "versoes", "versao_atual", "total"] {
        assert_eq!(fria[campo], quente[campo], "campo quente {campo}");
        assert_eq!(fria[campo], sem_indice[campo], "campo sem índice {campo}");
    }
    assert_eq!(sem_indice["requisicoes"], 5);
    assert_eq!(eventos_frios, eventos_sem_indice);
    assert_eq!(
        eventos_sem_indice.lines().collect::<Vec<_>>(),
        [
            "GET procedimento_controlar",
            "POST protocolo_pesquisa_rapida",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET documento_versao_listar"
        ]
    );
}
