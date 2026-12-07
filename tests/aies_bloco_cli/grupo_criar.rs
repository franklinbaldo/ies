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

fn estado(grupo_inicial: bool) -> (Connection, Instalacao) {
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
    let iniciais = grupo_inicial.then(|| grupo("007", "Grupo inicial"));
    grupos_bloco::semear(&mut banco, escopo(&origem, UNIDADE), iniciais.as_slice()).unwrap();
    grupos_bloco::semear(
        &mut banco,
        escopo(&origem, "OUTRA"),
        &[grupo("41", "Grupo de outra unidade")],
    )
    .unwrap();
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

fn conferir_criacao(grupo_inicial: bool) {
    const PEDIDOS: usize = 4 + 8 + 3;
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let (banco, origem) = estado(grupo_inicial);
        let mudancas = banco.total_changes();
        for i in 0..PEDIDOS {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &origem, CENARIO))).unwrap();
            if i < 8 {
                assert_eq!(banco.total_changes(), mudancas);
            }
        }
        let listar = |unidade| {
            grupos_bloco::listar(&banco, escopo(&origem, unidade))
                .unwrap()
                .unwrap()
        };
        let observado = listar(UNIDADE);
        assert_eq!(observado.len(), usize::from(grupo_inicial) + 1);
        assert_eq!(
            observado.contains(&grupo("007", "Grupo inicial")),
            grupo_inicial
        );
        assert!(observado.contains(&grupo("42", NOME)));
        assert_eq!(listar("OUTRA"), vec![grupo("41", "Grupo de outra unidade")]);
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, PEDIDOS);
    let executar = |args: &[&str]| {
        let resultado = Command::new(env!("CARGO_BIN_EXE_ies"))
            .args(["--json", "--unidade", UNIDADE])
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("ALL_PROXY")
            .env_remove("all_proxy")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .output()
            .unwrap();
        assert!(
            resultado.status.success(),
            "{}",
            String::from_utf8_lossy(&resultado.stderr)
        );
        json(&resultado)
    };
    let previa = executar(&["grupo-bloco", "criar", "--nome", NOME]);
    assert_eq!(
        previa,
        valor!({"unidade": UNIDADE, "nome": NOME, "id_grupo": null, "confirmado": false, "requisicoes": 4})
    );
    let criado = executar(&["grupo-bloco", "criar", "--nome", NOME, "--confirmar"]);
    assert_eq!(
        criado,
        valor!({"unidade": UNIDADE, "nome": NOME, "id_grupo": "42", "confirmado": true, "requisicoes": 8})
    );
    let lista = executar(&["unidade", "listar-grupos-bloco"]);
    let itens = lista["itens"].as_array().unwrap();
    assert_eq!(itens.len(), usize::from(grupo_inicial) + 1);
    assert_eq!(lista["total_declarado"], itens.len());
    if grupo_inicial {
        assert!(itens.contains(&valor!({"id":"007","nome":"Grupo inicial"})));
    }
    assert!(itens.contains(&valor!({"id":"42","nome":"Revisão & Jurídico"})));
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, pedido)| pedido.starts_with("POST "))
        .collect();
    assert!(
        matches!(posts.as_slice(), [(8, pedido)] if pedido.contains("acao=grupo_bloco_cadastrar"))
    );
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("id_grupo_bloco=42"))
    );
}
