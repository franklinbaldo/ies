//! O último agendamento é cancelado sem remover a oferta do documento vizinho.
use super::*;
use iesei::publicacao_documento::{self, Publicacao};

#[test]
fn cancelar_publicacao_cli_preserva_documento_e_agendamento_vizinho() {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (mut banco, instalacao) = estado(&caminho, true, 1, false);
    let mut vizinho = documento_versoes::ler(&banco, &instalacao, CENARIO, "42")
        .unwrap()
        .unwrap();
    vizinho.id_documento = "43".into();
    vizinho.numero = "0011520".into();
    documento_versoes::guardar(&mut banco, CENARIO, &vizinho).unwrap();
    for (documento, numero, id) in [("42", DOC, "007"), ("43", "0011520", "7")] {
        publicacao_documento::registrar(
            &banco,
            &instalacao,
            CENARIO,
            "7",
            documento,
            &Publicacao {
                numero: numero.into(),
                agendamento: Some(id.into()),
                tipo: "Despacho".into(),
                veiculo: "Boletim sintético".into(),
                data: "31/12/2026".into(),
                motivo: "Publicação".into(),
                resumo: "Ensaio sintético".into(),
            },
        )
        .unwrap();
    }

    let ler = |documento| {
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", documento)
            .unwrap()
            .unwrap()
            .agendamento
    };
    let mut args = vec![
        "--json",
        "documento",
        "cancelar-publicacao",
        DOC,
        "--publicacao",
        "007",
    ];
    let previa = executar(&pasta, &args, 5);
    assert!(!json(&previa)["cancelado"].as_bool().unwrap());
    assert_eq!(ler("42").as_deref(), Some("007"));
    assert_eq!(ler("43").as_deref(), Some("7"));
    args.extend(["--confirmar", "__sem_indice", "__medir"]);
    let confirmado = executar(&pasta, &args, 16);
    let efeito = json(&confirmado);
    assert_eq!(efeito["requisicoes"], 7);
    assert_eq!(efeito["cancelado"], true);
    assert_eq!(efeito["publicacao"], "007");
    assert_eq!(efeito["numero"], DOC);
    assert_eq!(ler("42"), None);
    assert_eq!(ler("43").as_deref(), Some("7"));
    assert!(
        documento_versoes::ler(&banco, &instalacao, CENARIO, "42")
            .unwrap()
            .is_some()
    );
}

#[test]
fn agendar_publicacao_cli_confere_nova_linha_e_preserva_sequencia_apos_cancelar() {
    for com_indice in [false, true] {
        agendar_e_cancelar_publicacao(com_indice, &[]);
    }
}

#[test]
fn agendar_e_cancelar_publicacao_reusa_arvore_do_processo_informado() {
    agendar_e_cancelar_publicacao(false, &["--processo", NUP_DO_DOCUMENTO]);
}

fn agendar_e_cancelar_publicacao(com_indice: bool, processo: &[&str]) {
    let pasta = Pasta::nova();
    let caminho = pasta.0.join("anti-ies.sqlite3");
    let (banco, instalacao) = estado(&caminho, true, 1, false);
    if !processo.is_empty() {
        registrar_processo_do_documento(&banco, &instalacao);
    }
    publicacao_documento::registrar(
        &banco,
        &instalacao,
        CENARIO,
        "7",
        "42",
        &Publicacao {
            numero: DOC.into(),
            agendamento: None,
            tipo: "Despacho".into(),
            veiculo: "Boletim sintético".into(),
            data: "31/12/2026".into(),
            motivo: "Publicação".into(),
            resumo: String::new(),
        },
    )
    .unwrap();
    let ler = || {
        publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", "42")
            .unwrap()
            .unwrap()
    };
    let base = ["--json", "documento"]
        .into_iter()
        .chain(processo.iter().copied());
    let mut args: Vec<_> = base
        .clone()
        .chain([
            "agendar-publicacao",
            DOC,
            "--data",
            "2027-01-02",
            "--resumo",
            "Resumo & publicação",
        ])
        .collect();
    let indice = if com_indice {
        "__indice"
    } else {
        "__sem_indice"
    };
    args.extend([indice, "__medir", "__eventos"]);
    let previa = executar(&pasta, &args, 16);
    let proposta = json(&previa);
    assert_eq!(proposta["requisicoes"], 5);
    assert_eq!(proposta["agendado"], false);
    assert_eq!(proposta["resumo"], "Resumo & publicação");
    assert!(ler().agendamento.is_none());
    args.push("--confirmar");
    let confirmado = executar(&pasta, &args, 16);
    let efeito = json(&confirmado);
    assert_eq!(efeito["requisicoes"], if com_indice { 5 } else { 8 });
    conferir_releitura(
        &pasta,
        "POST publicacao_agendar",
        false,
        &["GET procedimento_visualizar", "GET publicacao_listar"],
    );
    if com_indice {
        let trilha = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert_eq!(trilha.lines().next(), Some("GET procedimento_visualizar"));
    }
    assert_eq!(efeito["agendado"], true);
    assert_eq!(efeito["data"], "02/01/2027");
    assert_eq!(efeito["veiculo"], "Boletim sintético");
    let item = ler();
    assert_eq!(item.resumo, "Resumo & publicação");
    let id = item.agendamento.unwrap();
    let cancelado = executar(
        &pasta,
        &base
            .chain([
                "cancelar-publicacao",
                DOC,
                "--publicacao",
                &id,
                "--confirmar",
                indice,
                "__medir",
                "__eventos",
            ])
            .collect::<Vec<_>>(),
        16,
    );
    let cancelado = json(&cancelado);
    assert_eq!(cancelado["cancelado"], true);
    assert_eq!(cancelado["requisicoes"], if com_indice { 3 } else { 7 });
    conferir_releitura(
        &pasta,
        "POST publicacao_cancelar_agendamento",
        false,
        &["GET procedimento_visualizar"],
    );
    if com_indice {
        let trilha = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert_eq!(trilha.lines().next(), Some("GET publicacao_listar"));
    }
    let total: u64 = [&proposta, &efeito, &cancelado]
        .iter()
        .map(|saida| saida["requisicoes"].as_u64().unwrap())
        .sum();
    assert_eq!(total, if com_indice { 13 } else { 20 });
    assert!(ler().agendamento.is_none());
    let novamente = executar(&pasta, &args, 16);
    assert_eq!(json(&novamente)["agendado"], true);
    assert!(ler().agendamento.is_some_and(|novo| novo != id));
}

fn conferir_releitura(pasta: &Pasta, post: &str, com_indice: bool, depois: &[&str]) {
    let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    let trilha: Vec<_> = eventos.lines().collect();
    let trabalho_e_arvore = ["GET procedimento_trabalhar", "GET procedimento_visualizar"];
    if com_indice {
        assert!(trilha.starts_with(&trabalho_e_arvore), "{trilha:?}");
    }
    let envios: Vec<_> = trilha
        .iter()
        .enumerate()
        .filter(|(_, linha)| **linha == post)
        .collect();
    let [(envio, _)] = envios.as_slice() else {
        panic!("esperava um POST mutador: {trilha:?}");
    };
    assert_eq!(&trilha[envio + 1..], depois, "{trilha:?}");
}

fn pasta_com_publicacao() -> Pasta {
    pasta_com_publicacao_inicial(Some("007"), "Ensaio sintético")
}

fn pasta_com_publicacao_inicial(agendamento: Option<&str>, resumo: &str) -> Pasta {
    let pasta = Pasta::nova();
    let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 1, false);
    publicacao_documento::registrar(
        &banco,
        &instalacao,
        CENARIO,
        "7",
        "42",
        &Publicacao {
            numero: DOC.into(),
            agendamento: agendamento.map(str::to_owned),
            tipo: "Despacho".into(),
            veiculo: "Boletim sintético".into(),
            data: "31/12/2026".into(),
            motivo: "Publicação".into(),
            resumo: resumo.into(),
        },
    )
    .unwrap();
    pasta
}

#[test]
fn agendar_e_listar_publicacao_reusam_oferta_confirmada() {
    let pasta = pasta_com_publicacao_inicial(None, "");
    let agendamento = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "agendar-publicacao",
            DOC,
            "--data",
            "2027-01-02",
            "--resumo",
            "Resumo & publicação",
            "--confirmar",
            "__indice",
            "__medir",
            "__eventos",
        ],
        16,
    );
    let confirmado = json(&agendamento);
    assert_eq!(confirmado["agendado"], true);
    assert_eq!(confirmado["requisicoes"], 8);
    conferir_releitura(
        &pasta,
        "POST publicacao_agendar",
        false,
        &["GET procedimento_visualizar", "GET publicacao_listar"],
    );
    let lista = executar(
        &pasta,
        &[
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__indice",
            "__medir",
            "__eventos",
        ],
        16,
    );
    let relido = json(&lista);
    assert_eq!(relido["numero"], DOC);
    assert_eq!(relido["processo"], confirmado["processo"]);
    assert_eq!(relido["total"], 1);
    assert_eq!(relido["publicacoes"][0]["resumo"], confirmado["resumo"]);
    assert_eq!(relido["publicacoes"][0]["data"], confirmado["data"]);
    let trilha = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert_eq!(relido["requisicoes"], 1, "{trilha}");
    assert_eq!(
        trilha.lines().collect::<Vec<_>>(),
        ["GET publicacao_listar"]
    );
    eprintln!(
        "Agendamento e lista posterior: confirmação={}, lista={}",
        confirmado["requisicoes"], relido["requisicoes"]
    );
}

#[test]
fn cli_lista_publicacoes_apos_ler_o_documento() {
    for unidade in [None, Some("TESTE")] {
        let pasta = pasta_com_publicacao();
        let documento = executar(
            &pasta,
            &[
                "--json",
                "documento",
                DOC,
                "__indice",
                "__eventos",
                "__medir",
            ],
            16,
        );
        let primeira = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert!(documento.status.success(), "{documento:?}; {primeira}");
        assert_eq!(json(&documento)["requisicoes"], 5, "{primeira}");

        let mut args = vec![
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            "__indice",
            "__eventos",
            "__medir",
        ];
        if let Some(unidade) = unidade {
            args.extend(["--unidade", unidade]);
        }
        let resposta = executar(&pasta, &args, 16);
        let segunda = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert!(resposta.status.success(), "{resposta:?}; {segunda}");
        let lista = json(&resposta);
        assert_eq!(lista["numero"], DOC);
        assert_eq!(lista["total"], 1);
        assert_eq!(lista["requisicoes"], 1, "{segunda}");
        assert_eq!(
            segunda.lines().collect::<Vec<_>>(),
            ["GET publicacao_listar"]
        );
        eprintln!(
            "unidade={unidade:?}; documento=5; publicações={}; HTTP {segunda}",
            lista["requisicoes"]
        );
    }
}

#[test]
fn cli_lista_publicacoes_com_arvore_guardada_e_unidade_opcional() {
    let pasta = pasta_com_publicacao();
    let consultar = |indice, unidade: Option<&str>| {
        let mut args = vec![
            "--json",
            "documento",
            "listar-publicacoes",
            DOC,
            indice,
            "__eventos",
            "__medir",
        ];
        if let Some(unidade) = unidade {
            args.extend(["--unidade", unidade]);
        }
        let saida = executar(&pasta, &args, 16);
        let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert!(
            saida.status.success(),
            "{}; {eventos}",
            String::from_utf8_lossy(&saida.stderr)
        );
        (json(&saida), eventos)
    };

    let (fria, trilha_fria) = consultar("__sem_indice", None);
    assert_eq!(fria["total"], 1);
    assert_eq!(fria["requisicoes"], 5, "{trilha_fria}");
    assert_eq!(
        trilha_fria.lines().next(),
        Some("GET procedimento_controlar")
    );
    let (primeira_indexada, trilha_primeira_indexada) = consultar("__indice", None);
    assert_eq!(primeira_indexada["publicacoes"], fria["publicacoes"]);
    assert_eq!(
        primeira_indexada["requisicoes"], 5,
        "{trilha_primeira_indexada}"
    );
    let (quente, trilha_quente) = consultar("__indice", None);
    let (com_unidade, trilha_com_unidade) = consultar("__indice", Some("TESTE"));
    for resposta in [&quente, &com_unidade] {
        for campo in ["numero", "processo", "publicacoes", "total"] {
            assert_eq!(resposta[campo], fria[campo], "{campo}");
        }
    }
    assert_eq!(quente["requisicoes"], 1);
    assert_eq!(
        trilha_quente.lines().collect::<Vec<_>>(),
        ["GET publicacao_listar"]
    );
    assert_eq!(com_unidade["requisicoes"], 1);
    assert_eq!(
        trilha_com_unidade.lines().collect::<Vec<_>>(),
        ["GET publicacao_listar"]
    );

    let argumentos_unidade_divergente = [
        "--json",
        "documento",
        "listar-publicacoes",
        DOC,
        "--unidade",
        "OUTRA",
        "__indice",
        "__eventos",
        "__medir",
    ];
    let recusada = executar(&pasta, &argumentos_unidade_divergente, 16);
    let trilha_unidade_divergente = fs::read_to_string(pasta.0.join("eventos")).unwrap();
    assert!(!recusada.status.success(), "{trilha_unidade_divergente}");
    assert_eq!(
        trilha_unidade_divergente.lines().next(),
        Some("GET procedimento_trabalhar")
    );
    assert!(
        !trilha_unidade_divergente
            .lines()
            .any(|evento| evento == "GET publicacao_listar")
    );

    expirar_oferta_de_lista(&pasta);
    let (fallback, trilha_fallback) = consultar("__indice", None);
    assert_eq!(fallback["publicacoes"], fria["publicacoes"]);
    assert_eq!(fallback["requisicoes"], 3, "{trilha_fallback}");
    assert_eq!(
        trilha_fallback.lines().collect::<Vec<_>>(),
        [
            "GET publicacao_listar",
            "GET procedimento_visualizar",
            "GET publicacao_listar"
        ]
    );
}

#[path = "testes_publicacao/cancelar_reuso.rs"]
mod cancelar_reuso;

fn expirar_oferta_de_lista(pasta: &Pasta) {
    use rusqlite::Connection;

    let caminho = pasta.0.join("indice").join("ies.sqlite3");
    let banco = Connection::open(caminho).unwrap();
    let url: String = banco
        .query_row(
            "SELECT url FROM link_assinado WHERE acao='publicacao_listar' AND objeto='42'",
            [],
            |linha| linha.get(0),
        )
        .unwrap();
    let (alvo, consulta) = url.split_once('?').unwrap();
    let mut hash_encontrado = false;
    let consulta = consulta
        .split('&')
        .map(|par| {
            if par.starts_with("infra_hash=") {
                hash_encontrado = true;
                format!("infra_hash={}", "f".repeat(64))
            } else {
                par.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("&");
    assert!(hash_encontrado);
    let alteradas = banco
        .execute(
            "UPDATE link_assinado SET url=?1 WHERE acao='publicacao_listar' AND objeto='42'",
            [format!("{alvo}?{consulta}")],
        )
        .unwrap();
    assert_eq!(alteradas, 1);
}

#[test]
fn agendamento_com_unidade_explicita_rele_a_lista_apos_post() {
    for com_indice in [false, true] {
        let pasta = Pasta::nova();
        let (banco, instalacao) = estado(&pasta.0.join("anti-ies.sqlite3"), true, 1, false);
        publicacao_documento::registrar(
            &banco,
            &instalacao,
            CENARIO,
            "7",
            "42",
            &Publicacao {
                numero: DOC.into(),
                agendamento: None,
                tipo: "Despacho".into(),
                veiculo: "Boletim sintético".into(),
                data: "31/12/2026".into(),
                motivo: "Publicação".into(),
                resumo: String::new(),
            },
        )
        .unwrap();
        let indice = if com_indice {
            "__indice"
        } else {
            "__sem_indice"
        };
        let mut args = vec![
            "--json",
            "documento",
            "agendar-publicacao",
            DOC,
            "--unidade",
            "TESTE",
            "--data",
            "2027-01-02",
            "--resumo",
            "Resumo & publicação",
            indice,
            "__medir",
            "__eventos",
        ];
        let ler = || {
            publicacao_documento::ler(&banco, &instalacao, CENARIO, "7", "42")
                .unwrap()
                .unwrap()
        };

        let previa = executar(&pasta, &args, 16);
        assert!(previa.status.success(), "{previa:?}");
        let previa = json(&previa);
        assert_eq!(previa["agendado"], false);
        assert_eq!(previa["requisicoes"], 5);
        assert!(ler().agendamento.is_none());

        args.push("--confirmar");
        let confirmado = executar(&pasta, &args, 16);
        assert!(confirmado.status.success(), "{confirmado:?}");
        let efeito = json(&confirmado);
        assert_eq!(efeito["agendado"], true);
        assert_eq!(efeito["numero"], DOC);
        assert_eq!(efeito["data"], "02/01/2027");
        let agendado = ler();
        assert!(agendado.agendamento.is_some());
        assert_eq!(agendado.resumo, "Resumo & publicação");

        let eventos = fs::read_to_string(pasta.0.join("eventos")).unwrap();
        assert_eq!(
            efeito["requisicoes"],
            if com_indice { 6 } else { 8 },
            "{eventos}"
        );
        assert_eq!(efeito["requisicoes"], eventos.lines().count(), "{eventos}");
        conferir_releitura(
            &pasta,
            "POST publicacao_agendar",
            com_indice,
            &["GET procedimento_visualizar", "GET publicacao_listar"],
        );
        eprintln!(
            "agendamento explícito: índice={com_indice}, prévia={}, confirmação={}: {eventos}",
            previa["requisicoes"], efeito["requisicoes"]
        );
    }
}
