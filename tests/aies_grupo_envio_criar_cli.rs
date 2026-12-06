//! CLI real, proxy TLS loopback, anti-IES e SQLite sintéticos: criação de grupo.
//! Não constitui replay de instalação externa.
#![cfg(unix)]

use serde_json::Value;
use std::process::Output;
use std::sync::Mutex;

#[path = "aies_grupo_envio_criar_cli/bancada.rs"]
mod bancada;
use bancada::{BancadaCli, EstadoSql, NUP, conferir_persistencia, executar_com, executar_com_fase};

fn args_criar(confirmar: bool) -> Vec<&'static str> {
    let mut args = vec![
        "--json",
        "grupo-envio",
        "criar",
        "--nome",
        "Grupo teste",
        "--descricao",
        "Descrição",
        "--membro",
        "X",
        "--membro",
        "Y",
    ];
    if confirmar {
        args.push("--confirmar");
    }
    args
}

fn executar(confirmar: bool, falhar_releitura: Option<&str>) -> (Output, Vec<String>, EstadoSql) {
    let (saida, pedidos, estado) = executar_com(falhar_releitura, None, |cli, _| {
        cli.executar(&args_criar(confirmar))
    });
    (saida, pedidos, estado.catalogo)
}

fn json(saida: &Output) -> Value {
    serde_json::from_slice(&saida.stdout).unwrap_or_else(|erro| {
        panic!(
            "JSON inválido {erro}; exit {:?}; stdout {}; stderr {}",
            saida.status.code(),
            String::from_utf8_lossy(&saida.stdout),
            String::from_utf8_lossy(&saida.stderr)
        )
    })
}

fn post_mutador(pedidos: &[String]) -> usize {
    pedidos
        .iter()
        .filter(|p| *p == "POST grupo_unidade_cadastrar")
        .count()
}

#[test]
fn previa_resolve_membros_sem_gravar() {
    let (saida, pedidos, estado) = executar(false, None);
    assert!(saida.status.success(), "{saida:?} {pedidos:?}");
    let p = json(&saida);
    assert_eq!(p["estado"], "previa");
    assert_eq!(p["membros"][0]["id"], "001");
    assert_eq!(p["membros"][1]["id"], "1");
    assert_eq!(post_mutador(&pedidos), 0);
    assert_eq!(estado, (vec![], vec![], 1));
}

#[test]
fn confirmacao_unica_rele_identidade_e_membros() {
    let (saida, pedidos, estado) = executar(true, None);
    assert!(saida.status.success(), "{saida:?} {pedidos:?}");
    let p = json(&saida);
    assert_eq!(p["estado"], "criado");
    assert_eq!(p["grupo"]["id"], "1");
    assert_eq!(p["grupo"]["unidades"][0]["id"], "001");
    assert_eq!(p["grupo"]["unidades"][1]["id"], "1");
    assert_eq!(post_mutador(&pedidos), 1);
    let post = pedidos
        .iter()
        .position(|p| p == "POST grupo_unidade_cadastrar")
        .unwrap();
    assert_eq!(
        &pedidos[post + 1..],
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_consultar",
        ]
    );
    conferir_persistencia(&estado);
}

#[test]
fn falha_de_releitura_nao_repete_post() {
    let releitura = [
        "GET procedimento_controlar",
        "GET grupo_unidade_listar",
        "GET grupo_unidade_consultar",
    ];
    for (i, alvo) in [
        "procedimento_controlar",
        "grupo_unidade_listar",
        "grupo_unidade_consultar",
    ]
    .into_iter()
    .enumerate()
    {
        let (saida, pedidos, estado) = executar(true, Some(alvo));
        assert_eq!(saida.status.code(), Some(1), "{alvo}: {pedidos:?}");
        assert_eq!(saida.stdout, [] as [u8; 0]);
        assert!(String::from_utf8_lossy(&saida.stderr).contains("releitura"));
        assert_eq!(post_mutador(&pedidos), 1);
        let post = pedidos
            .iter()
            .position(|p| p == "POST grupo_unidade_cadastrar")
            .unwrap();
        assert_eq!(&pedidos[post + 1..], &releitura[..=i]);
        conferir_persistencia(&estado);
    }
}

fn conferir_leituras_previa(leituras: &[String]) {
    let permitidos = [
        "GET procedimento_controlar",
        "GET grupo_unidade_listar",
        "GET grupo_unidade_consultar",
        "GET procedimento_trabalhar",
        "GET procedimento_visualizar",
        "GET arvore_visualizar",
        "GET procedimento_enviar",
        "GET anotacao_registrar",
        "POST protocolo_pesquisa_rapida",
        "POST unidade_auto_completar_envio_processo",
    ];
    assert!(
        leituras.iter().all(|p| permitidos.contains(&p.as_str())),
        "{leituras:?}"
    );
    for acao in ["GET grupo_unidade_listar", "GET grupo_unidade_consultar"] {
        assert_eq!(leituras.iter().filter(|p| p.as_str() == acao).count(), 1);
    }
    // X, Y, Z, X: o fluxo consulta cada sigla, antes de deduplicar por ID.
    // Siglas sem "/" não têm fallback alargado nem órgão alternativo.
    assert_eq!(
        leituras
            .iter()
            .filter(|p| p.as_str() == "POST unidade_auto_completar_envio_processo")
            .count(),
        4,
        "{leituras:?}"
    );
}

fn criar_e_enviar(
    cli: &BancadaCli<'_>,
    trilha: &Mutex<Vec<String>>,
    confirmar: bool,
) -> Result<(Output, usize, String), String> {
    // Não fazer panic antes de desligar e juntar os threads da bancada.
    let criacao = cli.executar(&args_criar(true));
    if !criacao.status.success() {
        return Err(format!("criação: {criacao:?}"));
    }
    let criado: Value = serde_json::from_slice(&criacao.stdout)
        .map_err(|e| format!("JSON da criação: {e}; {criacao:?}"))?;
    if criado["estado"] != "criado"
        || criado["grupo"]["unidades"][0]["id"] != "001"
        || criado["grupo"]["unidades"][1]["id"] != "1"
    {
        return Err(format!("identidade da criação: {criado}"));
    }
    let id = criado["grupo"]["id"]
        .as_str()
        .ok_or_else(|| format!("ID ausente: {criado}"))?
        .to_owned();
    let corte = trilha.lock().unwrap().len();
    let mut args = vec![
        "--json",
        "processo",
        "enviar",
        NUP,
        "--grupo",
        &id,
        "--para",
        "Z",
        "--para",
        "X",
        "--remover-anotacoes",
    ];
    if confirmar {
        args.push("--confirmar");
    }
    Ok((cli.executar(&args), corte, id))
}

#[test]
fn grupo_criado_alimenta_previa_com_ofertas_independentes() {
    for divergente in [false, true] {
        let (resultado, pedidos, estado) = executar_com(None, Some(divergente), |cli, trilha| {
            criar_e_enviar(cli, trilha, false)
        });
        let (previa, corte, id) = resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
        conferir_persistencia(&estado.catalogo);
        assert_eq!(estado.processo.0, ["ORIGEM", "A"]);
        assert_eq!(estado.processo.1.as_deref(), Some("Nota da origem"));
        assert_eq!(post_mutador(&pedidos), 1);
        let leituras = &pedidos[corte..];
        conferir_leituras_previa(leituras);
        if divergente {
            assert_eq!(previa.status.code(), Some(1), "{previa:?} {leituras:?}");
            assert_eq!(previa.stdout, [] as [u8; 0]);
            assert!(
                String::from_utf8_lossy(&previa.stderr)
                    .contains("IdentidadeDoMembroDivergente { id: \"1\" }")
            );
            // A identidade é comparada antes de qualquer escrita.
            // A abertura/leitura do processo pode ocorrer antes da recusa.
            assert!(
                leituras
                    .iter()
                    .any(|p| p == "POST unidade_auto_completar_envio_processo")
            );
        } else {
            assert!(previa.status.success(), "{previa:?} {leituras:?}");
            let p = json(&previa);
            assert_eq!(p["grupo_id"], id);
            assert_eq!(p["confirmado"], false);
            assert_eq!(p["alterado"], false);
            assert_eq!(p["destinos"].as_array().unwrap().len(), 3);
            assert_eq!(p["destinos"][0]["id_unidade"], "001");
            assert_eq!(p["destinos"][1]["id_unidade"], "1");
            assert_eq!(p["destinos"][2]["id_unidade"], "003");
            assert_eq!(
                p["depois_esperado"],
                serde_json::json!(["A", "X", "Y", "Z"])
            );
            assert_eq!(p["aberto_em"], serde_json::json!(["ORIGEM", "A"]));
            assert_eq!(p["remover_anotacoes"], true);
            assert_eq!(p["anotacao_antes"], true);
            assert_eq!(p["metodo_remocao"], "checkbox_no_envio");
            assert!(p.get("anotacao_depois").is_none());
            assert!(p.get("destino").is_none());
            assert!(p.get("depois").is_none());
            assert_eq!(p["requisicoes"].as_u64(), Some(leituras.len() as u64));
        }
    }
}

#[test]
fn grupo_criado_confirma_envio_plural_sem_repetir_escrita() {
    for falhar in [None, Some("procedimento_visualizar")] {
        let (resultado, pedidos, estado) =
            executar_com_fase(falhar, Some(false), true, |cli, trilha| {
                criar_e_enviar(cli, trilha, true)
            });
        let (saida, corte, id) = resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
        conferir_persistencia(&estado.catalogo);
        assert_eq!(estado.processo.0, ["A", "X", "Y", "Z"]);
        assert_eq!(estado.processo.1.as_deref(), Some(""));
        assert_eq!(post_mutador(&pedidos), 1);

        let envio = &pedidos[corte..];
        let post = envio
            .iter()
            .position(|p| p == "POST procedimento_enviar")
            .unwrap();
        conferir_leituras_previa(&envio[..post]);
        let depois = &envio[post + 1..];
        // A pesquisa rápida é um POST de consulta, não de tramitação.
        // Nesta bancada a árvore chega por procedimento_visualizar.
        assert_eq!(
            depois,
            [
                "GET procedimento_controlar",
                "POST protocolo_pesquisa_rapida",
                "GET procedimento_trabalhar",
                "GET procedimento_visualizar",
                "GET anotacao_registrar",
            ]
        );

        if falhar.is_some() {
            assert_eq!(saida.status.code(), Some(1), "{saida:?} {envio:?}");
            assert_eq!(saida.stdout, [] as [u8; 0]);
            let erro = String::from_utf8_lossy(&saida.stderr);
            assert!(erro.contains("NaoConfirmadoNoEnvio"), "{erro}");
            assert!(erro.contains("anotacao_depois: Some(false)"), "{erro}");
        } else {
            assert!(saida.status.success(), "{saida:?} {envio:?}");
            let p = json(&saida);
            assert_eq!(p["grupo_id"], id);
            assert_eq!(p["confirmado"], true);
            assert_eq!(p["alterado"], true);
            assert_eq!(p["destinos"].as_array().unwrap().len(), 3);
            assert_eq!(p["destinos"][0]["id_unidade"], "001");
            assert_eq!(p["destinos"][1]["id_unidade"], "1");
            assert_eq!(p["destinos"][2]["id_unidade"], "003");
            assert_eq!(p["depois"], serde_json::json!(["A", "X", "Y", "Z"]));
            assert_eq!(p["depois_esperado"], p["depois"]);
            assert_eq!(p["anotacao_antes"], true);
            assert_eq!(p["anotacao_depois"], false);
            assert_eq!(p["metodo_remocao"], "checkbox_no_envio");
            assert_eq!(p["requisicoes"].as_u64(), Some(envio.len() as u64));
        }
    }
}

// R437: adicionar ao teste existente tests/aies_grupo_envio_criar_cli.rs.
// Executa a CLI real contra o mesmo proxy TLS/anti-IES/SQLite da criação.
// Depende de integrar o comando alterar e a rota GET; NOT_RUN nesta casa.
#[test]
fn alterar_noop_explicito_recusa_legado_antes_da_projecao() {
    // O controle usa exatamente o mesmo pedido do negativo; muda só o SQL bruto.
    for (bruta, aceita) in [("a\nb", true), ("a\r\nb", false)] {
        let (saida, pedidos, estado) = bancada::executar_noop(bruta, |cli, _| {
            cli.executar(&[
                "--json",
                "grupo-envio",
                "alterar",
                "1",
                "--descricao",
                "a\nb",
            ])
        });
        // Não aceitar falha de argumento/rota ausente como RED causal.
        assert!(
            pedidos.iter().any(|p| p == "GET grupo_unidade_alterar"),
            "{saida:?} {pedidos:?}"
        );
        assert_eq!(
            pedidos
                .iter()
                .filter(|p| p.as_str() == "GET grupo_unidade_alterar")
                .count(),
            1,
            "{pedidos:?}"
        );
        assert!(
            !pedidos.iter().any(|p| p.starts_with("POST ")),
            "{pedidos:?}"
        );
        assert_eq!(
            estado.catalogo.0[0],
            ("1".into(), "Legado".into(), bruta.into())
        );
        assert_eq!(
            estado.catalogo.0[1],
            ("2".into(), "Sentinela".into(), "Intacto".into())
        );
        assert_eq!(estado.catalogo.2, 3);
        if aceita {
            assert_eq!(
                pedidos
                    .iter()
                    .filter(|p| p.as_str() == "RESPOSTA alterar 200")
                    .count(),
                1,
                "{pedidos:?}"
            );
            assert!(saida.status.success(), "{saida:?} {pedidos:?}");
            assert_eq!(json(&saida)["estado"], "nada_a_fazer");
        } else {
            assert_eq!(
                pedidos
                    .iter()
                    .filter(|p| p.as_str() == "RESPOSTA alterar 503 observacao_insuficiente")
                    .count(),
                1,
                "CRLF bruto chegou ao GET, resposta esperada 503; saída={saida:?}; trilha={pedidos:?}"
            );
            assert_eq!(saida.status.code(), Some(1), "{saida:?} {pedidos:?}");
            assert_eq!(saida.stdout, [] as [u8; 0], "{saida:?}");
        }
    }
}

// Um único percurso nominal de confirmação, na bancada já existente.
// Reusar a prévia após sucesso deve recusar antes do segundo POST.
#[test]
fn alterar_confirma_previa_literal_uma_vez() {
    let (resultado, pedidos, estado) = bancada::executar_alteracao(|cli, _| {
        // Alterar só o nome: LF deve vir do cadastro existente.
        let mut args = vec!["--json", "grupo-envio", "alterar", "1", "--nome", "Novo"];
        let previa = cli.executar(&args);
        if !previa.status.success() {
            return Err(format!("prévia: {previa:?}"));
        }
        let caminho = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
        let caminho = caminho.to_str().ok_or("caminho inválido")?;
        args.extend(["--confirmar-previa", caminho]);
        let confirmado = cli.executar(&args);
        let repetido = cli.executar(&args);
        Ok((previa, confirmado, repetido))
    });
    let (previa, confirmado, repetido) = resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
    assert_eq!(json(&previa)["estado"], "previa");
    assert!(confirmado.status.success(), "{confirmado:?}; {pedidos:?}");
    let depois = json(&confirmado);
    assert_eq!(depois["estado"], "alterado");
    assert_eq!(depois["grupo"], json(&previa)["plano"]["depois"]);
    assert_eq!(repetido.status.code(), Some(1));
    assert_eq!(repetido.stdout, [] as [u8; 0]);
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_alterar")
            .count(),
        1
    );
    let post = pedidos
        .iter()
        .position(|p| p == "POST grupo_unidade_alterar")
        .unwrap();
    assert_eq!(
        &pedidos[post + 1..post + 4],
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_alterar"
        ]
    );
    assert_eq!(
        estado.catalogo.0,
        [
            ("1".to_owned(), "Novo".to_owned(), "\nA  B\n".to_owned()),
            ("2".to_owned(), "Sentinela".to_owned(), "Intacto".to_owned()),
        ]
    );
    assert_eq!(
        estado.catalogo.1,
        [
            ("1".to_owned(), "001".to_owned(), "X - Unidade".to_owned()),
            ("1".to_owned(), "1".to_owned(), "Y - Outra".to_owned())
        ]
    );
    assert_eq!(estado.catalogo.2, 3);
}

#[test]
fn lupa_unb_atualiza_indice_e_pesquisa_sem_http() {
    let ((refresh, pesquisa), pedidos, estado) = executar_com(None, None, |cli, _| {
        let refresh = cli.executar_lupa(&["--json", "unidade", "listar", "--atualizar"]);
        let pesquisa = cli.executar_lupa(&["--json", "unidade", "pesquisar", "sao/cde"]);
        (refresh, pesquisa)
    });
    let refresh = json(&refresh);
    let pesquisa = json(&pesquisa);
    assert_eq!(refresh["origem"], "sei");
    assert_eq!(refresh["persistida_no_indice"], true, "{refresh}");
    assert_eq!(refresh["total"], 2);
    assert_eq!(refresh["unidades"][0]["id"], "007");
    assert_eq!(refresh["unidades"][1]["id"], "7");
    assert_eq!(pesquisa["origem"], "indice");
    assert_eq!(pesquisa["requisicoes"], 0);
    assert_eq!(pesquisa["unidades"].as_array().unwrap().len(), 1);
    assert_eq!(pesquisa["unidades"][0], refresh["unidades"][0]);
    assert_eq!(pesquisa["unidades"][0]["descricao"], "Coordenação & Ensino");
    assert_eq!(pesquisa["unidades"][0]["orgao"], "Órgão teste");
    assert_eq!(estado.catalogo, (vec![], vec![], 1));
    assert_eq!(
        pedidos,
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_cadastrar",
            "GET unidade_selecionar_envio_processo",
            "POST unidade_selecionar_envio_processo",
        ]
    );
}

#[path = "aies_grupo_envio_criar_cli/lupa_go.rs"]
mod lupa_go;

// A prévia não exclui; a aprovação é vinculada ao catálogo observado.
// Oráculo: SQL independente, inclusive o grupo sobrevivente e o contador.
#[test]
fn excluir_grupo_previa_confirmacao_e_repeticao() {
    let (resultado, pedidos, estado) = executar_com(None, None, |cli, trilha| {
        for _ in 0..2 {
            let criado = cli.executar(&args_criar(true));
            if !criado.status.success() {
                return Err(format!("criação: {criado:?}"));
            }
        }
        let mut args = vec!["--json", "grupo-envio", "excluir", "1"];
        let previa = cli.executar(&args);
        if !previa.status.success() {
            return Err(format!("prévia: {previa:?}"));
        }
        let corte = trilha.lock().unwrap().len();
        let caminho = cli.guardar_previa(&String::from_utf8_lossy(&previa.stdout));
        let caminho = caminho.to_str().ok_or("caminho inválido")?;
        args.extend(["--confirmar-previa", caminho]);
        let confirmado = cli.executar(&args);
        let repetido = cli.executar(&args);
        Ok((previa, confirmado, repetido, corte))
    });
    let (previa, confirmado, repetido, corte) =
        resultado.unwrap_or_else(|e| panic!("{e}; {pedidos:?}"));
    assert_eq!(json(&previa)["estado"], "previa");
    assert_eq!(json(&previa)["plano"]["antes"]["id"], "1");
    assert_eq!(json(&previa)["plano"]["ids"], serde_json::json!(["1", "2"]));
    assert!(
        !pedidos[..corte]
            .iter()
            .any(|p| p == "POST grupo_unidade_excluir")
    );
    assert!(confirmado.status.success(), "{confirmado:?}; {pedidos:?}");
    assert_eq!(json(&confirmado)["estado"], "excluido");
    assert_eq!(repetido.status.code(), Some(1));
    assert!(repetido.stdout.is_empty());
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.as_str() == "POST grupo_unidade_excluir")
            .count(),
        1
    );
    assert_eq!(
        estado.catalogo,
        (
            vec![("2".into(), "Grupo teste".into(), "Descrição".into())],
            vec![
                ("2".into(), "001".into(), "X - Unidade".into()),
                ("2".into(), "1".into(), "Y - Outra".into()),
            ],
            3,
        )
    );
}

#[path = "aies_grupo_envio_criar_cli/exclusao.rs"]
mod exclusao;
