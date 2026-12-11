//! Prévia, criação e consulta de um grupo de blocos com CLI, TLS e SQLite.
use super::*;
use iesei::grupos_bloco::{self, Escopo, Grupo};
use serde_json::json as valor;

const NOME: &str = "  Revisão & Jurídico  ";
const UNIDADE: &str = "TESTE";

fn escopo<'a>(instalacao: &'a Instalacao, unidade: &'a str) -> Escopo<'a> {
    Escopo {
        instalacao,
        cenario: CENARIO,
        unidade,
    }
}

fn grupo(id: &str, nome: &str) -> Grupo {
    Grupo {
        id: id.into(),
        nome: nome.into(),
    }
}

fn estado(da_unidade: &[Grupo], de_outra: &[Grupo]) -> (Connection, Instalacao) {
    let mut banco = Connection::open_in_memory().unwrap();
    banco.execute_batch("PRAGMA foreign_keys=ON").unwrap();
    banco_cassettes::iniciar(&banco).unwrap();
    let origem = Instalacao::interpretar(ORIGEM).unwrap();
    banco_cassettes::guardar(
        &mut banco,
        CENARIO,
        &ControleResumido {
            instalacao: origem.clone(),
            unidade: UnidadeExibida::nova(UNIDADE).unwrap(),
            recebidos: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
            gerados: TabelaObservada::nova(Some(0), None, vec![]).unwrap(),
        },
    )
    .unwrap();
    blocos::guardar(
        &mut banco,
        &origem,
        CENARIO,
        &Pagina {
            tipo: Tipo::Assinatura,
            total: 0,
            faixa: None,
            linhas: vec![],
        },
    )
    .unwrap();
    grupos_bloco::semear(&mut banco, escopo(&origem, UNIDADE), da_unidade).unwrap();
    grupos_bloco::semear(&mut banco, escopo(&origem, "OUTRA"), de_outra).unwrap();
    (banco, origem)
}

#[test]
fn cli_cria_grupo_de_blocos_e_rele_apenas_o_catalogo_da_unidade() {
    conferir_criacao(true);
}

#[test]
fn cli_cria_primeiro_grupo_de_blocos_em_catalogo_vazio() {
    conferir_criacao(false);
}

#[test]
fn cli_reusa_oferta_publicada_do_catalogo_na_mesma_sessao_e_unidade() {
    let pedidos = conferir_bancada_com_indice(
        10,
        7,
        vec![grupo("007", "Grupo inicial")],
        vec![],
        true,
        |executar| {
            let lista = executar(&["unidade", "listar-grupos-bloco"]);
            assert_eq!(lista["requisicoes"], 3);
            let previa = executar(&["grupo-bloco", "criar", "--nome", NOME]);
            assert_eq!(previa["requisicoes"], 2);
            let criado = executar(&["grupo-bloco", "criar", "--nome", NOME, "--confirmar"]);
            assert_eq!(criado["requisicoes"], 4);
            assert_eq!(criado["confirmado"], true);
            conferir_itens(
                executar,
                &[
                    valor!({"id":"8","nome":"Revisão & Jurídico"}),
                    valor!({"id":"007","nome":"Grupo inicial"}),
                ],
            );
        },
        |observado| {
            assert_eq!(observado.len(), 2);
            assert!(observado.contains(&grupo("007", "Grupo inicial")));
            assert!(observado.contains(&grupo("8", NOME)));
        },
    );
    conferir_post_unico(&pedidos, 7, "grupo_bloco_cadastrar");
}

#[test]
fn cli_altera_grupo_com_oferta_publicada_na_mesma_sessao_e_unidade() {
    let pedidos = conferir_bancada_com_indice(
        10,
        7,
        vec![grupo("007", "Grupo inicial"), grupo("090", "Outro grupo")],
        vec![],
        true,
        |executar| {
            assert_eq!(
                executar(&["unidade", "listar-grupos-bloco"])["requisicoes"],
                3
            );
            let previa = executar(&["grupo-bloco", "alterar", "007", "--nome", NOME]);
            assert_eq!(previa["requisicoes"], 2);
            let alterado = executar(&[
                "grupo-bloco",
                "alterar",
                "007",
                "--nome",
                NOME,
                "--confirmar",
            ]);
            assert_eq!(alterado["requisicoes"], 4);
            conferir_itens(
                executar,
                &[
                    valor!({"id":"007","nome":"Revisão & Jurídico"}),
                    valor!({"id":"090","nome":"Outro grupo"}),
                ],
            );
        },
        |observado| {
            assert_eq!(observado.len(), 2);
            assert!(observado.contains(&grupo("007", NOME)));
            assert!(observado.contains(&grupo("090", "Outro grupo")));
        },
    );
    conferir_post_unico(&pedidos, 7, "grupo_bloco_alterar");
}

#[test]
fn cli_exclui_grupo_com_oferta_publicada_na_mesma_sessao_e_unidade() {
    let pedidos = conferir_bancada_com_indice(
        8,
        5,
        vec![grupo("007", "Grupo removido"), grupo("090", "Outro grupo")],
        vec![],
        true,
        |executar| {
            assert_eq!(
                executar(&["unidade", "listar-grupos-bloco"])["requisicoes"],
                3
            );
            let previa = executar(&["grupo-bloco", "excluir", "007"]);
            assert_eq!(previa["requisicoes"], 1);
            let excluido = executar(&["grupo-bloco", "excluir", "007", "--confirmar"]);
            assert_eq!(excluido["requisicoes"], 3);
            conferir_itens(executar, &[valor!({"id":"090","nome":"Outro grupo"})]);
        },
        |observado| assert_eq!(observado, [grupo("090", "Outro grupo")].as_slice()),
    );
    conferir_post_unico(&pedidos, 5, "grupo_bloco_excluir");
}

#[path = "grupo_escrita_incerta.rs"]
mod escrita_incerta;

fn conferir_criacao(grupo_inicial: bool) {
    let iniciais = grupo_inicial.then(|| grupo("007", "Grupo inicial"));
    let pedidos = conferir_bancada(
        13,
        8,
        iniciais.into_iter().collect(),
        vec![grupo("41", "Grupo de outra unidade")],
        |executar| {
            let previa = executar(&["grupo-bloco", "criar", "--nome", NOME]);
            assert_eq!(
                previa,
                valor!({"unidade": UNIDADE, "nome": NOME, "id_grupo": null, "confirmado": false, "requisicoes": 4})
            );
            let criado = executar(&["grupo-bloco", "criar", "--nome", NOME, "--confirmar"]);
            assert_eq!(
                criado,
                valor!({"unidade": UNIDADE, "nome": NOME, "id_grupo": "42", "confirmado": true, "requisicoes": 6})
            );
            let mut previstos = vec![valor!({"id":"42","nome":"Revisão & Jurídico"})];
            if grupo_inicial {
                previstos.push(valor!({"id":"007","nome":"Grupo inicial"}));
            }
            conferir_itens(executar, &previstos);
        },
        move |observado| {
            assert_eq!(observado.len(), usize::from(grupo_inicial) + 1);
            assert_eq!(
                observado.contains(&grupo("007", "Grupo inicial")),
                grupo_inicial
            );
            assert!(observado.contains(&grupo("42", NOME)));
        },
    );
    conferir_post_unico(&pedidos, 8, "grupo_bloco_cadastrar");
    assert!(pedidos[9].starts_with("GET ") && pedidos[9].contains("acao=grupo_bloco_listar"));
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("id_grupo_bloco=42"))
    );
}

#[test]
fn cli_altera_nome_preservando_id_e_os_demais_grupos() {
    let pedidos = conferir_bancada(
        13,
        8,
        vec![grupo("007", "Grupo inicial"), grupo("090", "Outro grupo")],
        vec![grupo("007", "Grupo de outra unidade")],
        |executar| {
            let previa = executar(&["grupo-bloco", "alterar", "007", "--nome", NOME]);
            assert_eq!(
                previa,
                valor!({"unidade": UNIDADE, "nome_anterior": "Grupo inicial", "nome": NOME, "id_grupo": "007", "confirmado": false, "requisicoes": 4})
            );
            let alterado = executar(&[
                "grupo-bloco",
                "alterar",
                "007",
                "--nome",
                NOME,
                "--confirmar",
            ]);
            assert_eq!(
                alterado,
                valor!({"unidade": UNIDADE, "nome_anterior": "Grupo inicial", "nome": NOME, "id_grupo": "007", "confirmado": true, "requisicoes": 6})
            );
            conferir_itens(
                executar,
                &[
                    valor!({"id":"007","nome":"Revisão & Jurídico"}),
                    valor!({"id":"090","nome":"Outro grupo"}),
                ],
            );
        },
        |observado| {
            assert_eq!(observado.len(), 2);
            assert!(observado.contains(&grupo("007", NOME)));
            assert!(observado.contains(&grupo("090", "Outro grupo")));
        },
    );
    conferir_post_unico(&pedidos, 8, "grupo_bloco_alterar");
    assert!(pedidos[9].starts_with("GET ") && pedidos[9].contains("acao=grupo_bloco_listar"));
    assert_eq!(
        pedidos
            .iter()
            .filter(|pedido| pedido.starts_with("GET ")
                && pedido.contains("acao=grupo_bloco_alterar")
                && pedido.contains("id_grupo_bloco=007"))
            .count(),
        2
    );
    assert!(!pedidos[8].contains("id_grupo_bloco="));
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("acao_origem=grupo_bloco_alterar")
                || pedido.starts_with("POST "))
    );
}

#[test]
fn cli_exclui_apenas_o_grupo_lexical_da_unidade_ativa() {
    conferir_exclusao(true);
}

#[test]
fn cli_exclui_o_ultimo_grupo_e_rele_o_catalogo_vazio() {
    conferir_exclusao(false);
}

fn conferir_exclusao(outro_grupo: bool) {
    let mut iniciais = vec![grupo("007", "Grupo removido")];
    if outro_grupo {
        iniciais.push(grupo("07", "Outro grupo lexical"));
    }
    let pedidos = conferir_bancada(
        11,
        6,
        iniciais,
        vec![grupo("007", "Grupo de outra unidade")],
        |executar| {
            let previa = executar(&["grupo-bloco", "excluir", "007"]);
            assert_eq!(
                previa,
                valor!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo removido", "confirmado":false, "requisicoes":3})
            );
            let excluido = executar(&["grupo-bloco", "excluir", "007", "--confirmar"]);
            assert_eq!(
                excluido,
                valor!({"unidade":UNIDADE, "id_grupo":"007", "nome":"Grupo removido", "confirmado":true, "requisicoes":5})
            );
            let previstos = outro_grupo.then(|| valor!({"id":"07", "nome":"Outro grupo lexical"}));
            conferir_itens(executar, previstos.as_slice());
        },
        move |observado| {
            let esperado = outro_grupo.then(|| grupo("07", "Outro grupo lexical"));
            assert_eq!(observado, esperado.as_slice());
        },
    );
    conferir_post_unico(&pedidos, 6, "grupo_bloco_excluir");
    assert!(pedidos[7].starts_with("GET ") && pedidos[7].contains("acao=grupo_bloco_listar"));
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("acao_origem=grupo_bloco_excluir"))
    );
}

fn conferir_bancada(
    pedidos: usize,
    antes_do_post: usize,
    da_unidade: Vec<Grupo>,
    de_outra: Vec<Grupo>,
    cli: impl FnOnce(&dyn Fn(&[&str]) -> Value),
    efeito: impl FnOnce(Vec<Grupo>) + Send + 'static,
) -> Vec<String> {
    conferir_bancada_com_indice(
        pedidos,
        antes_do_post,
        da_unidade,
        de_outra,
        false,
        cli,
        efeito,
    )
}

fn conferir_bancada_com_indice(
    pedidos: usize,
    antes_do_post: usize,
    da_unidade: Vec<Grupo>,
    de_outra: Vec<Grupo>,
    com_indice: bool,
    cli: impl FnOnce(&dyn Fn(&[&str]) -> Value),
    efeito: impl FnOnce(Vec<Grupo>) + Send + 'static,
) -> Vec<String> {
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let url = format!(
        "{ORIGEM}/controlador.php?acao=procedimento_controlar&{nome_hash}={}",
        "a".repeat(64)
    );
    let url = if com_indice {
        format!("{url}&infra_sistema=100000100&infra_unidade_atual=110000001")
    } else {
        url
    };
    let controle = pasta.privado("url", &url);
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let (banco, origem) = estado(&da_unidade, &de_outra);
        let mudancas = banco.total_changes();
        for i in 0..pedidos {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &origem, CENARIO))).unwrap();
            if i < antes_do_post {
                assert_eq!(banco.total_changes(), mudancas);
            }
        }
        let listar = |unidade| {
            grupos_bloco::listar(&banco, escopo(&origem, unidade))
                .unwrap()
                .unwrap()
        };
        efeito(listar(UNIDADE));
        assert_eq!(listar("OUTRA"), de_outra);
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, pedidos);
    let executar = |args: &[&str]| {
        let mut comando = Command::new(env!("CARGO_BIN_EXE_ies"));
        comando
            .args(["--json", "--unidade", UNIDADE])
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("IES_SEM_INDICE")
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE");
        if com_indice {
            comando.env("IES_INDICE_FILE", pasta.0.join("indice.sqlite3"));
        } else {
            comando.env_remove("IES_INDICE_FILE");
        }
        let resultado = comando.output().unwrap();
        assert!(
            resultado.status.success(),
            "{}",
            String::from_utf8_lossy(&resultado.stderr)
        );
        json(&resultado)
    };
    cli(&executar);
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    pedidos
}

fn conferir_itens(executar: &dyn Fn(&[&str]) -> Value, previstos: &[Value]) {
    let lista = executar(&["unidade", "listar-grupos-bloco"]);
    let itens = lista["itens"].as_array().unwrap();
    assert_eq!(itens.len(), previstos.len());
    assert_eq!(lista["total_declarado"], itens.len());
    assert!(previstos.iter().all(|item| itens.contains(item)));
}

fn conferir_post_unico(pedidos: &[String], indice: usize, acao: &str) {
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, pedido)| pedido.starts_with("POST "))
        .collect();
    assert!(
        matches!(posts.as_slice(), [(posicao, pedido)] if *posicao == indice && pedido.contains(&format!("acao={acao}")))
    );
}
