//! Releitura após resposta de erro para uma escrita aplicada.
use super::*;

#[test]
fn cli_criacao_aplicada_com_503_informa_so_o_candidato() {
    let pedidos = conferir_falha_pos_post(
        "grupo_bloco_cadastrar",
        &["grupo-bloco", "criar", "--nome", NOME, "--confirmar"],
        503,
        6,
        vec![grupo("007", "Grupo inicial"), grupo("42", NOME)],
    );
    conferir_post_unico(&pedidos, 4, "grupo_bloco_cadastrar");
}

#[test]
fn cli_alteracao_aplicada_com_503_na_resposta_nao_e_confirmada() {
    let pedidos = conferir_falha_pos_post(
        "grupo_bloco_alterar",
        &[
            "grupo-bloco",
            "alterar",
            "007",
            "--nome",
            NOME,
            "--confirmar",
        ],
        503,
        6,
        vec![grupo("007", NOME), grupo("090", "Outro grupo")],
    );
    conferir_post_unico(&pedidos, 4, "grupo_bloco_alterar");
}

#[test]
fn cli_exclusao_aplicada_com_403_na_resposta_nao_e_confirmada() {
    let pedidos = conferir_falha_pos_post(
        "grupo_bloco_excluir",
        &["grupo-bloco", "excluir", "007", "--confirmar"],
        403,
        5,
        vec![grupo("090", "Outro grupo")],
    );
    conferir_post_unico(&pedidos, 3, "grupo_bloco_excluir");
}

fn conferir_falha_pos_post(
    operacao: &'static str,
    argumentos: &[&str],
    status_http: u16,
    total_pedidos: usize,
    estado_esperado: Vec<Grupo>,
) -> Vec<String> {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let url = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&infra_hash={}",
        "a".repeat(64)
    );
    let controle = pasta.privado("url", &url);
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let mut da_unidade = vec![grupo("007", "Grupo inicial")];
        let id_sentinela = if operacao == "grupo_bloco_cadastrar" {
            "41"
        } else {
            da_unidade.push(grupo("090", "Outro grupo"));
            "007"
        };
        let de_outra = vec![grupo(id_sentinela, "Grupo de outra unidade")];
        let (banco, instalacao) = estado(&da_unidade, &de_outra);
        let mudancas = banco.total_changes();
        for indice in 0..total_pedidos {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
            if indice < total_pedidos - 2 {
                assert_eq!(banco.total_changes(), mudancas);
            }
        }
        let relido = grupos_bloco::listar(&banco, escopo(&instalacao, UNIDADE))
            .unwrap()
            .unwrap();
        assert_eq!(relido.len(), estado_esperado.len());
        assert!(
            estado_esperado.iter().all(|g| relido.contains(g)),
            "Esperado {estado_esperado:?}, encontrado {relido:?}"
        );
        assert_eq!(
            grupos_bloco::listar(&banco, escopo(&instalacao, "OUTRA"))
                .unwrap()
                .unwrap(),
            de_outra
        );
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel_com_falha_post(
        proxy,
        identidade,
        endereco,
        total_pedidos,
        Some(status_http),
    );
    let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
    comando
        .args(["--json", "--unidade", UNIDADE])
        .args(argumentos)
        .env("IES_URL_CONTROLE_FILE", &controle)
        .env("IES_COOKIE_FILE", &cookie)
        .env("IES_ORIGEM_FILE", &origem)
        .env("SSL_CERT_FILE", &cert)
        .env("https_proxy", format!("http://127.0.0.1:{porta}"))
        .env("HOME", &pasta.0)
        .env("IES_SEM_INDICE", "1")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy")
        .env_remove("IES_CONFIG_FILE")
        .env_remove("IES_CREDENCIAIS_FILE")
        .env_remove("IES_INDICE_FILE");
    let resultado = comando.output().unwrap();
    assert!(!resultado.status.success());
    assert!(resultado.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&resultado.stderr);
    assert!(stderr.contains(&status_http.to_string()), "{stderr}");
    assert!(stderr.contains("não confirmada"), "{stderr}");
    let observacao = if operacao == "grupo_bloco_cadastrar" {
        "Releitura: candidato 42"
    } else {
        "Releitura: estado solicitado observado"
    };
    assert!(stderr.contains(observacao), "{stderr}");
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    assert_eq!(pedidos.len(), total_pedidos);
    assert_eq!(
        pedidos
            .iter()
            .filter(|pedido| pedido.starts_with("GET "))
            .count(),
        total_pedidos - 1
    );
    assert_eq!(
        pedidos
            .iter()
            .filter(|pedido| pedido.starts_with("POST "))
            .count(),
        1
    );
    assert!(pedidos.last().is_some_and(|pedido| {
        pedido.starts_with("GET ") && pedido.contains("acao=grupo_bloco_listar")
    }));
    pedidos
}
