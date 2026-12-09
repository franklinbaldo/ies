//! Jornada real de CLI sobre uma única bancada sintética.
use super::{
    CENARIO, ORIGEM, OrigemNaBancada, TIPO, banco, executar_com_releitura,
    executar_em_bancada_com_jornada,
};
use iesei::instalacao::Instalacao;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde_json::Value;
use std::path::Path;
use std::process::Output;

#[test]
fn criacao_unica_e_releitura_independente_via_cli_real() {
    let (saida, leitura, pedidos, contagens, tipos) = executar_com_releitura(
        &[
            "--json",
            "processo",
            "criar",
            "--tipo",
            TIPO,
            "--especificacao",
            "Cadastro causal de ensaio",
            "--confirmar",
        ],
        true,
        false,
        false,
    );
    assert_eq!(
        saida.status.code(),
        Some(0),
        "stdout={} stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    );
    let resultado: serde_json::Value = serde_json::from_slice(&saida.stdout).unwrap();
    assert_eq!(resultado["confirmado"], true);
    assert_eq!(resultado["tipo"], TIPO);
    assert_eq!(resultado["nivel"], "publico");
    assert_eq!(resultado["especificacao"], "Cadastro causal de ensaio");
    assert!(resultado["nup"].as_str().is_some_and(|nup| !nup.is_empty()));
    assert!(pedidos.iter().any(|p| p == "POST procedimento_gerar 302"));
    assert!(pedidos.iter().any(|p| p == "GET procedimento_alterar 200"));
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.starts_with("POST procedimento_gerar "))
            .count(),
        1,
        "a consulta independente nunca repete a escrita",
    );
    let leitura = leitura.expect("a criação foi confirmada");
    assert_eq!(
        leitura.status.code(),
        Some(0),
        "consulta do NUP stdout={} stderr={} pedidos={pedidos:?}",
        String::from_utf8_lossy(&leitura.stdout),
        String::from_utf8_lossy(&leitura.stderr),
    );
    let confirmado: serde_json::Value = serde_json::from_slice(&leitura.stdout).unwrap();
    assert_eq!(confirmado["numero"], resultado["nup"]);
    assert_eq!(confirmado["propriedades"]["tipo"], TIPO);
    assert_eq!(
        confirmado["propriedades"]["especificacao"],
        "Cadastro causal de ensaio"
    );
    assert_eq!(confirmado["propriedades"]["nivel_de_acesso"], "publico");
    assert_eq!(
        confirmado["propriedades"]["assuntos"][0]["codigo"],
        "000.01"
    );
    assert_eq!(
        confirmado["propriedades"]["assuntos"][0]["descricao"],
        "Assunto de Ensaio"
    );
    assert_eq!(confirmado["propriedades"]["data_de_geracao"], "01/01/2026");
    assert_eq!(contagens, (0, 1), "um único processo antes/depois");
    assert_eq!(tipos, 1, "cadastro de tipos permanece");
}

const CRIAR: &[&str] = &[
    "--json",
    "processo",
    "criar",
    "--tipo",
    TIPO,
    "--especificacao",
    "Cadastro da jornada",
    "--confirmar",
];

fn json(saida: &Output) -> Value {
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    serde_json::from_slice(&saida.stdout).unwrap()
}

fn id_no_indice(caminho: &Path, nup: &str) -> Option<String> {
    let banco = Connection::open_with_flags(caminho, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap().url_base();
    banco
        .query_row(
            "SELECT id_procedimento FROM processo WHERE origem=?1 AND nup=?2",
            params![origem, nup],
            |r| r.get(0),
        )
        .optional()
        .unwrap()
}

type Identidades = Vec<(String, String)>;

fn observar(banco: &Connection, instalacao: &Instalacao) -> (Identidades, Identidades) {
    let ler = |tabela: &str| {
        let mut stmt = banco
            .prepare(&format!(
                "SELECT id_procedimento, nup FROM {tabela}
                 WHERE origem=?1 AND cenario=?2 ORDER BY id_procedimento"
            ))
            .unwrap();
        stmt.query_map(params![instalacao.url_base(), CENARIO], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .unwrap()
        .collect::<rusqlite::Result<Identidades>>()
        .unwrap()
    };
    (ler("sim_processo"), ler("processo_excluido"))
}

#[test]
fn cria_exclui_e_recria_sem_reutilizar_identidade_nem_link_local() {
    let (primeiro, segundo, (pedidos_criacao, pedidos_jornada), antes, depois) =
        executar_em_bancada_com_jornada(
            CRIAR,
            false,
            banco,
            observar,
            |_, _| {},
            OrigemNaBancada {
                url: ORIGEM,
                corpo_post: None,
            },
            |executar, primeiro, indice, trilha| {
                let criado = json(primeiro);
                assert_eq!(criado["confirmado"], true);
                let nup = criado["nup"].as_str().unwrap();
                let leitura = |numero: &str| {
                    executar(&[
                        "--json",
                        "processo",
                        numero,
                        "--sem-documentos",
                        "--sem-andamentos",
                        "--sem-marcadores",
                    ])
                };
                let inicial = json(&leitura(nup));
                assert_eq!(inicial["numero"], nup);
                assert_eq!(
                    inicial["propriedades"]["especificacao"],
                    "Cadastro da jornada"
                );
                let previa = json(&executar(&["--json", "processo", "excluir", nup]));
                assert_eq!(previa["confirmado"], false);
                assert_eq!(previa["nup"], nup);
                let id = previa["id_procedimento"].as_str().unwrap();
                assert_eq!(id_no_indice(indice, nup).as_deref(), Some(id));
                let excluido = json(&executar(&[
                    "--json",
                    "processo",
                    "excluir",
                    nup,
                    "--confirmar",
                ]));
                assert_eq!(excluido["confirmado"], true);
                assert_eq!(excluido["id_procedimento"], previa["id_procedimento"]);
                assert_eq!(id_no_indice(indice, nup), None);
                let segundo = executar(CRIAR);
                let novo = json(&segundo);
                assert_eq!(novo["confirmado"], true);
                let novo_nup = novo["nup"].as_str().unwrap();
                assert_ne!(nup, novo_nup);
                // O HOME e o índice da CLI são os mesmos durante toda a jornada.
                let inicio_pesquisa = trilha.lock().unwrap().len();
                let antiga = leitura(nup);
                {
                    let registro = trilha.lock().unwrap();
                    let pedidos = &registro[inicio_pesquisa..];
                    assert!(
                        pedidos
                            .iter()
                            .any(|p| p == "POST protocolo_pesquisa_rapida 200"),
                        "a consulta do NUP retirado precisa chegar à pesquisa: {pedidos:?}"
                    );
                }
                assert_eq!(antiga.status.code(), Some(1));
                assert!(antiga.stdout.is_empty());
                let erro = String::from_utf8_lossy(&antiga.stderr);
                assert!(erro.contains("PesquisaRapidaSemUrlDeTrabalho"), "{erro}");
                let atual = json(&leitura(novo_nup));
                assert_eq!(atual["numero"], novo_nup);
                assert_eq!(
                    atual["propriedades"]["especificacao"],
                    "Cadastro da jornada"
                );
                assert_eq!(id_no_indice(indice, nup), None);
                assert!(id_no_indice(indice, novo_nup).is_some());
                Some(segundo)
            },
        );
    assert_eq!(antes, (vec![], vec![]));
    let primeiro = json(&primeiro);
    let segundo = json(&segundo.unwrap());
    let [vivo] = depois.0.as_slice() else {
        panic!("esperado exatamente um processo vivo");
    };
    let [tombado] = depois.1.as_slice() else {
        panic!("esperada exatamente uma identidade excluída");
    };
    assert_eq!(vivo.1, segundo["nup"].as_str().unwrap());
    assert_eq!(tombado.1, primeiro["nup"].as_str().unwrap());
    assert_ne!(vivo.0, tombado.0);
    assert_eq!(
        pedidos_criacao
            .iter()
            .chain(&pedidos_jornada)
            .filter(|p| p.starts_with("POST procedimento_gerar "))
            .count(),
        2
    );
    assert_eq!(
        pedidos_jornada
            .iter()
            .filter(|p| p.starts_with("GET procedimento_excluir "))
            .count(),
        1
    );
}

#[test]
fn criacao_guarda_a_arvore_para_a_consulta_do_novo_processo() {
    let mut resultados = Vec::new();
    for reusar in [false, true] {
        let mut args = CRIAR.to_vec();
        if !reusar {
            args.push("__sem_indice");
        }
        let (criacao, leitura, (pedidos_criacao, pedidos_leitura), antes, depois) =
            executar_em_bancada_com_jornada(
                &args,
                false,
                banco,
                observar,
                |_, _| {},
                OrigemNaBancada {
                    url: ORIGEM,
                    corpo_post: None,
                },
                |executar, criacao, indice, _| {
                    let resultado = json(criacao);
                    assert_eq!(resultado["confirmado"], true);
                    let nup = resultado["nup"].as_str().unwrap();
                    if reusar {
                        assert!(id_no_indice(indice, nup).is_some());
                    }
                    let mut ler = vec![
                        "--json",
                        "processo",
                        nup,
                        "--sem-documentos",
                        "--sem-andamentos",
                        "--sem-marcadores",
                        "--sem-propriedades",
                    ];
                    if !reusar {
                        ler.push("__sem_indice");
                    }
                    Some(executar(&ler))
                },
            );
        let criado = json(&criacao);
        let lido = json(&leitura.unwrap());
        assert_eq!(lido["numero"], criado["nup"]);
        assert_eq!(lido["requisicoes"], pedidos_leitura.len());
        assert_eq!(criado["requisicoes"], pedidos_criacao.len());
        assert_eq!(pedidos_criacao.len(), 7, "{pedidos_criacao:?}");
        assert_eq!(
            pedidos_criacao
                .iter()
                .filter(|p| *p == "POST procedimento_gerar 302")
                .count(),
            1
        );
        assert!(pedidos_criacao.ends_with(&[
            "GET procedimento_trabalhar 200".to_owned(),
            "GET procedimento_visualizar 200".to_owned(),
            "GET procedimento_alterar 200".to_owned(),
        ]));
        if reusar {
            assert_eq!(pedidos_leitura, ["GET procedimento_visualizar 200"]);
        } else {
            assert!(pedidos_leitura.len() > 1, "{pedidos_leitura:?}");
        }
        assert!(antes.0.is_empty());
        assert_eq!(depois.0.len(), 1);
        assert_eq!(depois.0[0].0, lido["id_procedimento"]);
        assert_eq!(depois.0[0].1, lido["numero"]);
        resultados.push((criado, depois));
    }
    assert_eq!(resultados[0], resultados[1]);
}
