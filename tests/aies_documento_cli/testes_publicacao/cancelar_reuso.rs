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

fn cancelar(
    pasta: &Pasta,
    confirmar: bool,
    com_indice: bool,
    unidade: Option<&str>,
) -> (Value, Vec<String>) {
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
    if let Some(unidade) = unidade {
        args.extend(["--unidade", unidade]);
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
    medir_jornada(None, [5, 1, 3]);
}

#[test]
fn lista_publicacoes_aquece_cancelamento_com_unidade_explicita() {
    medir_jornada(Some("TESTE"), [5, 1, 4]);
}

fn medir_jornada(unidade: Option<&str>, esperadas: [u64; 3]) {
    let (pasta, banco, instalacao) = preparar_pasta();
    let mut argumentos = vec![
        "--json",
        "documento",
        "listar-publicacoes",
        DOC,
        "__indice",
        "__eventos",
        "__medir",
    ];
    if let Some(unidade) = unidade {
        argumentos.extend(["--unidade", unidade]);
    }
    let listagem = executar(&pasta, &argumentos, 16);
    assert!(listagem.status.success());
    let listagem = json(&listagem);
    assert_eq!(listagem["total"], 1);
    let (previa, eventos_previos) = cancelar(&pasta, false, true, unidade);
    assert_eq!(previa["cancelado"], false);
    let (confirmacao, eventos_confirmacao) = cancelar(&pasta, true, true, unidade);
    assert_eq!(confirmacao["cancelado"], true);
    assert_eq!(confirmacao["publicacao"], "007");
    let contagens =
        [&listagem, &previa, &confirmacao].map(|saida| saida["requisicoes"].as_u64().unwrap());
    assert_eq!(
        contagens, esperadas,
        "prévia={eventos_previos:?}; confirmação={eventos_confirmacao:?}"
    );
    assert_eq!(eventos_previos.len() as u64, contagens[1]);
    assert_eq!(eventos_confirmacao.len() as u64, contagens[2]);
    assert_eq!(
        eventos_previos.last().map(String::as_str),
        Some("GET publicacao_listar")
    );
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
fn oferta_recusada_ou_unidade_divergente_retoma_a_navegacao() {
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
    let (recuperada, trilha) = cancelar(&pasta, false, true, None);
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
            "OUTRA",
            "__indice",
            "__eventos",
            "__medir",
        ],
        16,
    );
    assert!(!unidade.status.success());
    let trilha_unidade = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert!(!trilha_unidade.is_empty());
    assert!(
        trilha_unidade
            .lines()
            .all(|pedido| !pedido.contains("publicacao_")),
        "a unidade divergente foi recusada antes de consultar a lista: {trilha_unidade}"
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
    let (previa, _) = cancelar(&pasta, false, false, None);
    let (confirmacao, trilha) = cancelar(&pasta, true, false, None);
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

#[test]
fn releitura_com_unidade_explicita_reusa_arvore_assinada_sem_indice() {
    let (pasta, _, _) = preparar_pasta();
    let (previa, eventos_previa) = cancelar(&pasta, false, false, Some("TESTE"));
    let (confirmacao, eventos_confirmacao) = cancelar(&pasta, true, false, Some("TESTE"));
    let post = eventos_confirmacao
        .iter()
        .position(|evento| evento == "POST publicacao_cancelar_agendamento")
        .unwrap();
    println!(
        "Cancelar-publicacao --unidade TESTE sem índice: prévia={} {:?}; confirmação={} {:?}",
        previa["requisicoes"], eventos_previa, confirmacao["requisicoes"], eventos_confirmacao
    );
    assert_eq!(previa["requisicoes"], 5);
    assert_eq!(confirmacao["requisicoes"], 7, "{eventos_confirmacao:?}");
    assert_eq!(confirmacao["numero"], DOC);
    assert_eq!(confirmacao["processo"], NUP_DO_DOCUMENTO);
    assert!(
        eventos_confirmacao[..post]
            .iter()
            .any(|evento| evento == "GET procedimento_trabalhar")
    );
    assert_eq!(
        &eventos_confirmacao[post + 1..],
        ["GET procedimento_visualizar"]
    );
    assert_eq!(
        eventos_confirmacao
            .iter()
            .filter(|evento| evento.as_str() == "POST publicacao_cancelar_agendamento")
            .count(),
        1
    );
}
