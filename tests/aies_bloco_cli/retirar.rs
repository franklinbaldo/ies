//! Retirada de uma associação pela CLI real, com TLS local e SQLite.
use super::*;
use iesei::documento_versoes::{self, DocumentoSimulado, Revisao};
use std::num::NonZeroU32;

const BLOCO: &str = "007";
const ALVO: &str = "009";
const VIZINHO: &str = "9";

fn estado() -> (Connection, Instalacao) {
    let (mut banco, instalacao) = super::anotar::estado();
    let mut detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
        .unwrap()
        .unwrap();
    let processo = detalhe.itens[0].processo.clone();
    detalhe.itens.push(Item {
        processo: processo.clone(),
        documento: Some(VIZINHO.into()),
        tipo: Some("Ofício".into()),
        anotacoes: "Preservar".into(),
    });
    detalhe.total = 2;
    detalhe.faixa = Some((1, 2));
    bloco_detalhe::guardar(&mut banco, &instalacao, CENARIO, &detalhe).unwrap();
    documento_versoes::guardar(
        &mut banco,
        CENARIO,
        &DocumentoSimulado {
            instalacao: instalacao.clone(),
            id_documento: "900".into(),
            id_procedimento: "123".into(),
            numero_processo: processo,
            numero: VIZINHO.into(),
            tipo: "Ofício".into(),
            revisoes: vec![Revisao {
                versao: NonZeroU32::MIN,
                usuario: "teste".into(),
                unidade: "GERA".into(),
                modificacao: "01/12/2026".into(),
                html_corpo: "<p>Vizinho sintético.</p>".into(),
            }],
        },
    )
    .unwrap();
    (banco, instalacao)
}

#[test]
fn cli_retira_uma_associacao_e_rele_bloco_preservando_documentos() {
    conferir_associacao(false, false);
}

#[test]
fn cli_reaproveita_a_oferta_para_anotar_e_retirar() {
    conferir_associacao(true, true);
}

#[test]
fn cli_rele_lista_ja_aberta_ao_anotar_e_retirar_sem_indice() {
    conferir_associacao(false, true);
}

fn conferir_associacao(reusar: bool, com_escopo: bool) {
    // Anotação, inspeção do homônimo, prévia e retirada, inspeção, segunda retirada e recusa.
    let (anotar, inspecionar, previa, retirar, listar) = if reusar {
        (6, 3, 2, 5, 2)
    } else if com_escopo {
        (7, 4, 3, 6, 0)
    } else {
        (8, 4, 3, 7, 0)
    };
    let pedidos_totais = listar + anotar + inspecionar * 2 + previa * 2 + retirar * 2;
    let pasta = Pasta::nova();
    let (cert, identidade) = certificado(&pasta.0);
    let origem = pasta.privado("origem", ORIGEM);
    let nome_hash = ["infra", "hash"].join("_");
    let escopo = if com_escopo {
        "&infra_sistema=100000100&infra_unidade_atual=110000001"
    } else {
        ""
    };
    let controle = pasta.privado(
        "url",
        &format!(
            "{ORIGEM}/controlador.php?acao=procedimento_controlar{escopo}&{nome_hash}={}",
            "a".repeat(64)
        ),
    );
    let cookie = pasta.privado("cookie", "PHPSESSID=FICTICIO");
    let servidor = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let endereco = servidor.local_addr().unwrap();
    let simulador = thread::spawn(move || {
        let (banco, instalacao) = estado();
        for _ in 0..pedidos_totais {
            let mut cliente = aceitar(&servidor);
            atender_http(&mut cliente, Some((&banco, &instalacao, CENARIO))).unwrap();
        }
        let detalhe = bloco_detalhe::ler(&banco, &instalacao, CENARIO, Tipo::Assinatura, BLOCO)
            .unwrap()
            .unwrap();
        assert_eq!((detalhe.total, detalhe.faixa), (0, None));
        assert!(detalhe.itens.is_empty());
        for (id, numero) in [("0900", ALVO), ("900", VIZINHO)] {
            let doc = documento_versoes::ler(&banco, &instalacao, CENARIO, id)
                .unwrap()
                .unwrap();
            assert_eq!(doc.numero, numero);
            assert_eq!(doc.revisoes.len(), 1);
            let html = if id == "0900" {
                "<p>Documento sintético.</p>"
            } else {
                "<p>Vizinho sintético.</p>"
            };
            assert_eq!(doc.revisoes[0].html_corpo, html);
        }
    });
    let proxy = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = proxy.local_addr().unwrap().port();
    let tunel = iniciar_tunel(proxy, identidade, endereco, pedidos_totais);
    let executar_cli = |args: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ies"));
        cmd.args(["--json", "--unidade", "GERA", "bloco"])
            .args(args)
            .env("IES_URL_CONTROLE_FILE", &controle)
            .env("IES_COOKIE_FILE", &cookie)
            .env("IES_ORIGEM_FILE", &origem)
            .env("SSL_CERT_FILE", &cert)
            .env("https_proxy", format!("http://127.0.0.1:{porta}"))
            .env("HOME", &pasta.0)
            .env_remove("HTTPS_PROXY")
            .env_remove("all_proxy")
            .env_remove("ALL_PROXY")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .env_remove("IES_CONFIG_FILE")
            .env_remove("IES_CREDENCIAIS_FILE")
            .env_remove("IES_SEM_INDICE")
            .env_remove("IES_INDICE_FILE");
        if reusar {
            cmd.env(
                "IES_INDICE_FILE",
                pasta.0.join("indice").join("ies.sqlite3"),
            );
        } else {
            cmd.env("IES_SEM_INDICE", "1");
        }
        cmd.output().unwrap()
    };
    if reusar {
        let resultado = executar_cli(&["listar", "--tipo", "assinatura"]);
        assert!(
            resultado.status.success(),
            "{}",
            String::from_utf8_lossy(&resultado.stderr)
        );
        assert_eq!(json(&resultado)["requisicoes"], listar);
    }
    let executar = |documento, confirmar| {
        let mut args = vec!["retirar", BLOCO, "--documento", documento];
        if confirmar {
            args.push("--confirmar");
        }
        executar_cli(&args)
    };
    let texto = "  Revisão & preservação  ";
    let resultado = executar_cli(&[
        "anotar",
        BLOCO,
        "--documento",
        VIZINHO,
        "--texto",
        texto,
        "--confirmar",
    ]);
    assert!(
        resultado.status.success(),
        "{}",
        String::from_utf8_lossy(&resultado.stderr)
    );
    let anotacao = json(&resultado);
    assert_eq!(anotacao["documento"], VIZINHO);
    assert_eq!(anotacao["anotacao_anterior"], "Preservar");
    assert_eq!(anotacao["anotacao"], texto);
    assert_eq!(anotacao["alterado"], true);
    assert_eq!(anotacao["requisicoes"], anotar);

    // A retirada posterior apagaria a evidência de uma anotação cruzada.
    // Inspecionar 009 enquanto ambos os documentos ainda pertencem ao bloco.
    let resultado = executar_cli(&[
        "anotar",
        BLOCO,
        "--documento",
        ALVO,
        "--texto",
        "Não gravar no homônimo",
    ]);
    assert!(
        resultado.status.success(),
        "{}",
        String::from_utf8_lossy(&resultado.stderr)
    );
    let homonimo = json(&resultado);
    assert_eq!(homonimo["bloco"], BLOCO);
    assert_eq!(homonimo["documento"], ALVO);
    assert_eq!(homonimo["anotacao_anterior"], "Original");
    assert_eq!(homonimo["anotacao"], "Não gravar no homônimo");
    assert_eq!(homonimo["confirmado"], false);
    assert_eq!(homonimo["alterado"], false);
    assert_eq!(homonimo["requisicoes"], inspecionar);

    for (documento, confirmar, total, requisicoes) in [
        (ALVO, false, 2, previa),
        (ALVO, true, 2, retirar),
        (VIZINHO, true, 1, retirar),
    ] {
        let resultado = executar(documento, confirmar);
        assert!(
            resultado.status.success(),
            "{}",
            String::from_utf8_lossy(&resultado.stderr)
        );
        let saida = json(&resultado);
        assert_eq!(saida["bloco"], BLOCO);
        assert_eq!(saida["documento"], documento);
        assert_eq!(saida["total_anterior"], total);
        assert_eq!(saida["confirmado"], confirmar);
        assert_eq!(saida["retirado"], confirmar);
        assert_eq!(saida["requisicoes"], requisicoes);
        if documento == ALVO && confirmar {
            let resultado = executar_cli(&[
                "anotar",
                BLOCO,
                "--documento",
                VIZINHO,
                "--texto",
                "Não gravar",
            ]);
            assert!(
                resultado.status.success(),
                "{}",
                String::from_utf8_lossy(&resultado.stderr)
            );
            let releitura = json(&resultado);
            assert_eq!(releitura["bloco"], BLOCO);
            assert_eq!(releitura["documento"], VIZINHO);
            assert_eq!(releitura["anotacao_anterior"], texto);
            assert_eq!(releitura["anotacao"], "Não gravar");
            assert_eq!(releitura["confirmado"], false);
            assert_eq!(releitura["alterado"], false);
            assert_eq!(releitura["requisicoes"], inspecionar);
        }
    }
    falha(&executar(ALVO, true), "DocumentoAusenteNoBloco");
    let pedidos = tunel.join().unwrap();
    simulador.join().unwrap();
    let posts: Vec<_> = pedidos
        .iter()
        .enumerate()
        .filter(|(_, p)| p.starts_with("POST "))
        .collect();
    let [anotacao, primeira_retirada, segunda_retirada] = posts.as_slice() else {
        panic!("Esperados três POSTs");
    };
    assert_eq!(anotacao.0, listar + inspecionar);
    assert_eq!(
        primeira_retirada.0,
        listar + anotar + inspecionar + previa * 2
    );
    assert_eq!(
        segunda_retirada.0,
        primeira_retirada.0 + retirar + inspecionar
    );
    assert!(anotacao.1.contains("acao=rel_bloco_protocolo_alterar"));
    assert!(
        primeira_retirada
            .1
            .contains("acao=rel_bloco_protocolo_excluir")
    );
    assert!(
        segunda_retirada
            .1
            .contains("acao=rel_bloco_protocolo_excluir")
    );
    for (posicao, _) in [anotacao, primeira_retirada, segunda_retirada] {
        let leitura = &pedidos[posicao + 1];
        assert!(leitura.starts_with("GET "));
        let acao = if com_escopo {
            "acao=bloco_assinatura_listar"
        } else {
            "acao=procedimento_controlar"
        };
        assert!(leitura.contains(acao), "{leitura}");
    }
    assert_eq!(
        pedidos
            .iter()
            .filter(|p| p.contains("acao=procedimento_controlar"))
            .count(),
        if reusar {
            1
        } else if com_escopo {
            7
        } else {
            10
        },
    );
    assert!(
        pedidos
            .iter()
            .all(|pedido| !pedido.contains("acao_origem=rel_bloco_protocolo_excluir"))
    );
}
