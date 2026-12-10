//! CLI real, proxy TLS loopback, anti-IES e SQLite sintéticos: criação de grupo.
//! Não constitui replay de instalação externa.
#![cfg(unix)]

use serde_json::Value;
use std::process::Output;

#[path = "aies_grupo_envio_criar_cli/bancada.rs"]
mod bancada;
use bancada::{EstadoSql, conferir_persistencia, executar_com};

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
fn criar_grupo_com_membro_repetido_preserva_resultado() {
    let (unico, pedidos_unicos, estado_unico) = executar(true, None);
    let mut args = args_criar(true);
    args.extend(["--membro", "X"]);
    let (repetido, pedidos_repetidos, estado_repetido) =
        executar_com(None, None, |cli, _| cli.executar(&args));
    assert!(unico.status.success(), "{unico:?}; {pedidos_unicos:?}");
    assert!(
        repetido.status.success(),
        "{repetido:?}; {pedidos_repetidos:?}"
    );
    assert_eq!(json(&unico), json(&repetido));
    assert_eq!(estado_unico, estado_repetido.catalogo);
    conferir_persistencia(&estado_unico);
    assert_eq!(post_mutador(&pedidos_unicos), 1);
    assert_eq!(post_mutador(&pedidos_repetidos), 1);
    eprintln!("membros distintos={pedidos_unicos:?}; membro repetido={pedidos_repetidos:?}");
    assert_eq!(pedidos_unicos, pedidos_repetidos);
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

#[path = "aies_grupo_envio_criar_cli/reuso.rs"]
mod reuso;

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
        ["GET grupo_unidade_listar", "GET grupo_unidade_consultar"],
        "{pedidos:?}"
    );
    assert_eq!(pedidos.len(), 8, "{pedidos:?}");
    conferir_persistencia(&estado);
}

#[test]
fn falha_de_releitura_nao_repete_post() {
    let releitura = ["GET grupo_unidade_listar", "GET grupo_unidade_consultar"];
    for (i, alvo) in ["grupo_unidade_listar", "grupo_unidade_consultar"]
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

#[path = "aies_grupo_envio_criar_cli/criar_envio.rs"]
mod criar_envio;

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
    let eventos_http: Vec<_> = pedidos
        .iter()
        .map(String::as_str)
        .filter(|evento| evento.starts_with("GET ") || evento.starts_with("POST "))
        .collect();
    let post = eventos_http
        .iter()
        .position(|evento| *evento == "POST grupo_unidade_alterar")
        .unwrap();
    assert_eq!(
        &eventos_http[post - 3..post + 3],
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_alterar",
            "POST grupo_unidade_alterar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_alterar",
        ],
        "{pedidos:?}"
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
    let post = pedidos
        .iter()
        .position(|p| p == "POST grupo_unidade_excluir")
        .unwrap();
    assert_eq!(
        &pedidos[corte..=post + 1],
        [
            "GET procedimento_controlar",
            "GET grupo_unidade_listar",
            "GET grupo_unidade_excluir",
            "POST grupo_unidade_excluir",
            "GET grupo_unidade_listar",
        ],
        "{pedidos:?}"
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

#[path = "aies_grupo_envio_criar_cli/obter.rs"]
mod obter;

#[path = "aies_grupo_envio_criar_cli/alterar_obter.rs"]
mod alterar_obter;

#[path = "aies_grupo_envio_criar_cli/membro_repetido.rs"]
mod membro_repetido;
