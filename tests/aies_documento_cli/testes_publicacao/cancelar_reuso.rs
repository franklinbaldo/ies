use super::super::*;
use iesei::publicacao_documento::{self, Publicacao};

fn preparar_pasta() -> (Pasta, Connection, Instalacao) {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 1, false);
    publicacao_documento::registrar(
        &banco,
        &instalacao,
        CENARIO,
        "7",
        "42",
        &Publicacao {
            numero: DOC.into(),
            agendamento: Some("007".into()),
            tipo: "Despacho".into(),
            veiculo: "Boletim sintético".into(),
            data: "31/12/2026".into(),
            motivo: "Publicação".into(),
            resumo: "Ensaio sintético".into(),
        },
    )
    .unwrap();
    (pasta, banco, instalacao)
}

fn cancelar(pasta: &Pasta, confirmar: bool, com_indice: bool) -> (Value, Vec<String>) {
    let mut args = vec![
        "--json",
        "documento",
        "cancelar-publicacao",
        DOC,
        "--publicacao",
        "007",
        "__eventos",
        "__medir",
    ];
    args.push(if com_indice {
        "__indice"
    } else {
        "__sem_indice"
    });
    if confirmar {
        args.push("--confirmar");
    }
    let saida = executar(pasta, &args, 16);
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let eventos = fs::read_to_string(pasta.0.join("eventos"))
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    (json(&saida), eventos)
}

#[test]
fn lista_publicacoes_aquece_cancelamento_na_mesma_sessao() {
    let (pasta, banco, instalacao) = preparar_pasta();
    let listagem = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(listagem.status.success());
    let listagem = json(&listagem);
    assert_eq!(listagem["total"], 1);
    let (previa, eventos_previos) = cancelar(&pasta, false, true);
    assert_eq!(previa["cancelado"], false);
    let (confirmacao, eventos_confirmacao) = cancelar(&pasta, true, true);
    assert_eq!(confirmacao["cancelado"], true);
    assert_eq!(confirmacao["publicacao"], "007");
    let mutadores: Vec<_> = eventos_confirmacao
        .iter()
        .filter(|e| e.as_str() == "POST publicacao_cancelar_agendamento")
        .collect();
    assert_eq!(mutadores.len(), 1, "{eventos_confirmacao:?}");
    assert_eq!(
        eventos_confirmacao.last().map(String::as_str),
        Some("GET procedimento_visualizar"),
        "a árvore fresca precisa ser a última leitura: {eventos_confirmacao:?}"
    );
    assert_eq!(
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", "42")
            .unwrap()
            .unwrap()
            .agendamento,
        None
    );
    println!(
        "Jornada listar→cancelar: listagem={}, prévia={} {:?}, confirmação={} {:?}, total={}",
        listagem["requisicoes"],
        previa["requisicoes"],
        eventos_previos,
        confirmacao["requisicoes"],
        eventos_confirmacao,
        listagem["requisicoes"].as_u64().unwrap()
            + previa["requisicoes"].as_u64().unwrap()
            + confirmacao["requisicoes"].as_u64().unwrap()
    );
}

#[test]
fn oferta_recusada_e_unidade_explicita_preservam_a_navegacao() {
    let (pasta, _, _) = preparar_pasta();
    let listagem = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(listagem.status.success());
    super::expirar_oferta_de_lista(&pasta);
    let (recuperada, trilha) = cancelar(&pasta, false, true);
    assert!(recuperada["cancelado"] == false);
    assert_eq!(
        trilha,
        [
            "GET publicacao_listar",
            "GET procedimento_trabalhar",
            "GET procedimento_visualizar",
            "GET publicacao_listar"
        ]
    );

    let outra = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(outra.status.success());
    let unidade = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "cancelar-publicacao",
            DOC,
            "--publicacao",
            "007",
            "--unidade",
            "TESTE",
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(unidade.status.success());
    let trilha_unidade = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(
        trilha_unidade.lines().next(),
        Some("GET procedimento_trabalhar"),
        "--unidade explícita precisa reconferir a sigla antes da lista: {trilha_unidade}"
    );
}

#[test]
fn jornada_sem_indice_permanece_independente_da_oferta() {
    let (pasta, banco, instalacao) = preparar_pasta();
    let listagem = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__sem_indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(listagem.status.success());
    let (previa, _) = cancelar(&pasta, false, false);
    let (confirmacao, trilha) = cancelar(&pasta, true, false);
    assert_eq!(previa["requisicoes"], 5);
    assert_eq!(confirmacao["requisicoes"], 7, "{trilha:?}");
    assert_eq!(
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", "42")
            .unwrap()
            .unwrap()
            .agendamento,
        None
    );
    println!(
        "Jornada sem índice: listagem={} + prévia={} + confirmação={} = {}",
        json(&listagem)["requisicoes"],
        previa["requisicoes"],
        confirmacao["requisicoes"],
        json(&listagem)["requisicoes"].as_u64().unwrap()
            + previa["requisicoes"].as_u64().unwrap()
            + confirmacao["requisicoes"].as_u64().unwrap()
    );
}
